//! Fleet-wide Cargo manifest and lockfile drift audit backing `cargo xtask audit-deps`.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use clap::Args;
use idle_theme_check::cargo_deps::{
    FleetRepoAnalysis, analyze_fleet, evaluate_cargo_deps_policy, inspect_workspace_with_options,
};
use idle_theme_check::{CargoLockCheckMode, LintConfig, LintRuleId, Severity};

use crate::TaskResult;
use crate::cli::ReportFormat;
use crate::publish_consumers::DEFAULT_CONSUMERS_FILE;
use crate::publish_manifest::{load_consumers, resolve_consumer_path};

/// CLI arguments for `cargo xtask audit-deps` (`deps-audit`).
#[derive(Debug, Clone, Args)]
pub struct AuditDepsArgs {
    /// Explicit repository path(s) to audit (overrides --consumers-file when set).
    #[arg(long)]
    pub repo: Vec<PathBuf>,
    /// Path to the local consumers TOML manifest.
    #[arg(long, default_value = DEFAULT_CONSUMERS_FILE)]
    pub consumers_file: PathBuf,
    /// Include the current `idle-theme` workspace alongside consumer repos.
    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    pub include_self: bool,
    /// Filter audited repositories by name (repeatable).
    #[arg(long)]
    pub only: Vec<String>,
    /// Output format (`text` or `json`).
    #[arg(long, value_enum, default_value_t = ReportFormat::Text)]
    pub format: ReportFormat,
    /// Emit structured JSON report instead of text (shorthand for `--format json`).
    #[arg(long)]
    pub json: bool,
    /// Inspect `Cargo.lock` for multi-major duplicates and cross-repo skew.
    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    pub check_lockfile: bool,
    /// Also include same-track patch/minor skew in `Cargo.lock` output.
    #[arg(long)]
    pub lock_patch_skew: bool,
    /// Exit non-zero if any cross-repo manifest drift is detected.
    #[arg(long)]
    pub strict: bool,
    /// Exit non-zero if any `Cargo.lock` multi-major duplicate is detected.
    #[arg(long)]
    pub fail_on_lock: bool,
}

/// Runs cross-repository Cargo manifest and lockfile drift auditing without invoking Cargo.
pub fn run_audit_deps(ws_root: &Path, args: &AuditDepsArgs) -> TaskResult<bool> {
    let targets = resolve_targets(ws_root, args)?;
    let mut analyses = Vec::with_capacity(targets.len());
    let mut had_parse_error = false;

    for (name, path) in targets {
        let entry = inspect_one_repo(&name, &path, args.check_lockfile);
        if entry.status == "error" {
            had_parse_error = true;
        }
        analyses.push(entry);
    }

    let report = analyze_fleet(analyses, args.lock_patch_skew && args.check_lockfile);
    let as_json = args.json || matches!(args.format, ReportFormat::Json);
    if as_json {
        let out = report
            .to_json_pretty()
            .map_err(|e| format!("audit-deps json: {e}"))?;
        print!("{out}");
    } else {
        print!("{}", report.format_text());
    }

    let ok = !had_parse_error
        && report.it022_error_count == 0
        && (!args.strict || report.manifest_drift_count == 0)
        && (!args.fail_on_lock || report.lockfile_multi_major_count == 0);
    Ok(ok)
}

fn resolve_targets(ws_root: &Path, args: &AuditDepsArgs) -> TaskResult<Vec<(String, PathBuf)>> {
    let mut targets = Vec::new();
    let mut seen = BTreeSet::new();

    let push_if_allowed = |name: String,
                           abs: PathBuf,
                           only: &[String],
                           seen: &mut BTreeSet<String>,
                           out: &mut Vec<(String, PathBuf)>| {
        if !only.is_empty() && !only.iter().any(|f| f == &name) {
            return;
        }
        let key = abs.to_string_lossy().to_ascii_lowercase();
        if seen.insert(key) {
            out.push((name, abs));
        }
    };

    if !args.repo.is_empty() {
        for raw in &args.repo {
            let abs = if raw.is_absolute() {
                raw.clone()
            } else {
                ws_root.join(raw)
            };
            let name = derive_repo_label(raw, ws_root);
            push_if_allowed(name, abs, &args.only, &mut seen, &mut targets);
        }
        return Ok(targets);
    }

    if args.include_self {
        let self_name = derive_repo_label(Path::new("."), ws_root);
        push_if_allowed(
            self_name,
            ws_root.to_path_buf(),
            &args.only,
            &mut seen,
            &mut targets,
        );
    }

    let manifest_path = if args.consumers_file.is_absolute() {
        args.consumers_file.clone()
    } else {
        ws_root.join(&args.consumers_file)
    };
    let consumers = load_consumers(&manifest_path)?;
    let base_dir = manifest_path.parent().unwrap_or(ws_root);
    for c in consumers {
        let abs = resolve_consumer_path(base_dir, &c.path);
        push_if_allowed(c.name, abs, &args.only, &mut seen, &mut targets);
    }
    Ok(targets)
}

fn derive_repo_label(raw: &Path, ws_root: &Path) -> String {
    if raw == Path::new(".") {
        return ws_root
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("idle-theme")
            .to_string();
    }
    raw.file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty() && *s != ".")
        .unwrap_or("repo")
        .to_string()
}

fn inspect_one_repo(name: &str, repo_path: &Path, check_lockfile: bool) -> FleetRepoAnalysis {
    match repo_path.try_exists() {
        Ok(true) if repo_path.is_dir() => {}
        Ok(true) => return skipped(name, "skipped_missing", "target is not a directory"),
        Ok(false) => return skipped(name, "skipped_missing", "directory not found"),
        Err(_) => {
            return skipped(
                name,
                "skipped_unreadable",
                "permission or sandbox restriction",
            );
        }
    }
    if fs::read_dir(repo_path).is_err() {
        return skipped(name, "skipped_unreadable", "cannot read directory entries");
    }

    let cfg_res = LintConfig::load_for_root(repo_path, None);
    let need_lockfile = check_lockfile
        || matches!(
            &cfg_res,
            Ok(c) if c.cargo_deps.is_active()
                && c.cargo_deps.check_lockfile != CargoLockCheckMode::Off
        );

    let mut snapshot = match inspect_workspace_with_options(repo_path, name, need_lockfile) {
        Ok(Some(s)) => s,
        Ok(None) => return skipped(name, "skipped_missing", "Cargo.toml not found"),
        Err(err) => {
            return FleetRepoAnalysis {
                name: name.to_string(),
                status: "error".to_string(),
                detail: Some(sanitize_error(&err.to_string(), repo_path)),
                snapshot: None,
                it022_errors: 0,
                it022_warnings: 0,
            };
        }
    };

    let (it022_errors, it022_warnings, cfg_err) = match cfg_res {
        Ok(cfg) if cfg.cargo_deps.is_active() => {
            let violations = evaluate_cargo_deps_policy(repo_path, &cfg, &snapshot);
            let mut errs = 0usize;
            let mut warns = 0usize;
            for v in &violations {
                if v.rule == LintRuleId::It022 {
                    match v.severity {
                        Severity::Error => errs += 1,
                        Severity::Warning => warns += 1,
                    }
                }
            }
            (errs, warns, None)
        }
        Ok(_) => (0, 0, None),
        Err(err) => (0, 0, Some(sanitize_error(&err.to_string(), repo_path))),
    };
    if !check_lockfile {
        snapshot.lockfile = None;
    }

    let status = if cfg_err.is_some() {
        "error"
    } else if it022_errors > 0 {
        "violations"
    } else {
        "ok"
    };
    FleetRepoAnalysis {
        name: name.to_string(),
        status: status.to_string(),
        detail: cfg_err,
        snapshot: Some(snapshot),
        it022_errors,
        it022_warnings,
    }
}

fn skipped(name: &str, status: &str, detail: &str) -> FleetRepoAnalysis {
    FleetRepoAnalysis {
        name: name.to_string(),
        status: status.to_string(),
        detail: Some(detail.to_string()),
        snapshot: None,
        it022_errors: 0,
        it022_warnings: 0,
    }
}

fn sanitize_error(msg: &str, repo_path: &Path) -> String {
    let raw = repo_path.to_string_lossy();
    msg.replace(raw.as_ref(), "<repo>").replace('\\', "/")
}
