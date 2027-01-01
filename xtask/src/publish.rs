//! End-to-end `cargo xtask publish` release orchestrator and consumer upgrade driver.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::ValueEnum;

use crate::publish_consumers::{
    self, ConsumerConfig, ConsumerResult, git_current_branch, git_diff_cached_has_changes,
    run_git_capture,
};
use crate::{TaskResult, check, release};

/// Explicit allowlist of releasable paths staged during `cargo xtask publish`.
pub const RELEASABLE_PATHS: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "crates",
    "xtask",
    "ai",
    "ts",
    ".run",
    "docs",
    "scripts",
    "README.md",
    "AGENT.md",
    ".idle-theme-check.toml",
    ".gitignore",
    ".editorconfig",
    "rustfmt.toml",
    "clippy.toml",
    ".cargo/config.toml",
];

/// SemVer increment level supported by `cargo xtask publish --bump`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum BumpKind {
    /// Increment patch segment (`X.Y.Z -> X.Y.(Z+1)`).
    Patch,
    /// Increment minor segment (`X.Y.Z -> X.(Y+1).0`).
    Minor,
    /// Increment major segment (`X.Y.Z -> (X+1).0.0`).
    Major,
}

/// Options controlling `cargo xtask publish`.
#[derive(Debug, Clone)]
pub struct PublishOptions {
    /// Optional bump kind (defaults to `Patch` when `version` is `None`).
    pub bump: Option<BumpKind>,
    /// Optional explicit target SemVer version.
    pub version: Option<String>,
    /// Optional custom git commit message (defaults to `release: v<target>`).
    pub message: Option<String>,
    /// Upgrade configured local consumer repositories after pushing `idle-theme`.
    pub upgrade_consumers: bool,
    /// Path to local consumers TOML manifest (relative to workspace root if not absolute).
    pub consumers_file: PathBuf,
    /// Inspect and print plan without mutating files or running mutating git commands.
    pub dry_run: bool,
    /// Commit and tag locally without pushing or upgrading consumers.
    pub no_push: bool,
}

struct Preflight {
    current: String,
    target: String,
    tag: String,
    commit_msg: String,
    consumers_path: PathBuf,
    consumers_base_dir: PathBuf,
    consumers: Vec<ConsumerConfig>,
}

/// Increments a valid SemVer core version according to `kind` (drops prerelease/build tags).
pub fn bump_semver(current: &str, kind: BumpKind) -> TaskResult<String> {
    if !release::is_valid_semver(current) {
        return Err(format!("current version '{current}' is not valid SemVer"));
    }
    let no_build = current.split_once('+').map_or(current, |(a, _)| a);
    let core = no_build.split_once('-').map_or(no_build, |(a, _)| a);
    let mut parts = core.split('.');
    let (Some(maj_s), Some(min_s), Some(pat_s), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(format!(
            "could not parse major.minor.patch from '{current}'"
        ));
    };
    let parse = |s: &str, lbl: &str| {
        s.parse::<u64>()
            .map_err(|_| format!("invalid {lbl} version in '{current}'"))
    };
    let (major, minor, patch) = (
        parse(maj_s, "major")?,
        parse(min_s, "minor")?,
        parse(pat_s, "patch")?,
    );
    Ok(match kind {
        BumpKind::Patch => format!("{major}.{minor}.{}", patch + 1),
        BumpKind::Minor => format!("{major}.{}.0", minor + 1),
        BumpKind::Major => format!("{}.0.0", major + 1),
    })
}

/// Resolves target version from an explicit `--version` or `--bump` (defaulting to `Patch`).
pub fn resolve_target_version(
    current: &str,
    bump: Option<BumpKind>,
    explicit: Option<&str>,
) -> TaskResult<String> {
    if let Some(ver) = explicit {
        if !release::is_valid_semver(ver) {
            return Err(format!("invalid explicit SemVer version '{ver}'"));
        }
        return Ok(ver.to_string());
    }
    bump_semver(current, bump.unwrap_or(BumpKind::Patch))
}

/// Returns `true` when `.cargo/config.toml` contains a top-level `[patch]` table.
pub fn cargo_config_has_patch(text: &str) -> TaskResult<bool> {
    let table: toml::Table = text
        .parse()
        .map_err(|e| format!("parse .cargo/config.toml: {e}"))?;
    Ok(table.contains_key("patch"))
}

/// Filters `RELEASABLE_PATHS` to entries that currently exist under `ws_root`.
#[must_use]
pub fn existing_releasable_paths(ws_root: &Path) -> Vec<&'static str> {
    RELEASABLE_PATHS
        .iter()
        .copied()
        .filter(|rel| ws_root.join(rel).exists())
        .collect()
}

/// Executes `cargo xtask publish` against `ws_root`.
pub fn run_publish(ws_root: &Path, opts: &PublishOptions) -> TaskResult<bool> {
    run_publish_with_hooks(ws_root, opts, prepare_and_verify_workspace)
}

/// Executes publish with an injectable build/export/verify hook (used by isolated unit tests).
pub(crate) fn run_publish_with_hooks<F>(
    ws_root: &Path,
    opts: &PublishOptions,
    prepare_and_verify: F,
) -> TaskResult<bool>
where
    F: FnOnce(&Path) -> TaskResult<bool>,
{
    let pre = run_preflight(ws_root, opts)?;
    let stage_paths = existing_releasable_paths(ws_root);
    if opts.dry_run {
        print_dry_run_plan(&pre, &stage_paths, opts);
        return Ok(true);
    }

    let cargo_path = ws_root.join("Cargo.toml");
    let cargo_raw = fs::read_to_string(&cargo_path).map_err(|e| format!("read Cargo.toml: {e}"))?;
    let bumped = release::update_workspace_version(&cargo_raw, &pre.target)?;
    fs::write(&cargo_path, bumped.as_bytes()).map_err(|e| format!("write Cargo.toml: {e}"))?;
    println!(
        "[STEP 1/5] Bumped workspace.package.version: {} -> {}",
        pre.current, pre.target
    );

    println!("[STEP 2/5] Regenerating ai/ + ts/, refreshing Cargo.lock, and running checks...");
    if !prepare_and_verify(ws_root)? {
        eprintln!(
            "[ABORT] Verification failed; NO git add, commit, tag, or push commands were executed."
        );
        return Ok(false);
    }

    println!("[STEP 3/5] Staging explicit releasable paths...");
    if stage_paths.is_empty() {
        return Err("no releasable paths found to stage".to_string());
    }
    let mut add_args = vec!["add", "--"];
    add_args.extend(stage_paths.iter().copied());
    run_git_capture(ws_root, &add_args)?;
    if !git_diff_cached_has_changes(ws_root)? {
        return Err("staged diff is empty; aborting release commit".to_string());
    }

    println!("[STEP 4/5] Committing and tagging {}...", pre.tag);
    run_git_capture(ws_root, &["commit", "-m", &pre.commit_msg])?;
    let tag_msg = format!("idle-theme {}", pre.tag);
    run_git_capture(ws_root, &["tag", "-a", &pre.tag, "-m", &tag_msg])?;

    let theme_status = if opts.no_push {
        println!("[STEP 5/5] Skipping push (--no-push set).");
        format!("COMMITTED & TAGGED {} (--no-push)", pre.tag)
    } else {
        println!("[STEP 5/5] Pushing origin main --tags...");
        run_git_capture(ws_root, &["push", "origin", "main", "--tags"])?;
        format!("PUBLISHED & PUSHED {}", pre.tag)
    };

    let consumer_results = if opts.upgrade_consumers && !opts.no_push && !pre.consumers.is_empty() {
        publish_consumers::upgrade_all_consumers(
            ws_root,
            &pre.consumers_base_dir,
            &pre.consumers,
            &pre.target,
        )
    } else {
        Vec::new()
    };
    print_summary_table(&theme_status, &consumer_results);
    Ok(consumer_results.iter().all(ConsumerResult::is_ok))
}

fn run_preflight(ws_root: &Path, opts: &PublishOptions) -> TaskResult<Preflight> {
    let branch = git_current_branch(ws_root)?;
    if branch != "main" {
        return Err(format!(
            "idle-theme must be on branch 'main' to publish (currently '{branch}')"
        ));
    }
    let cargo_raw = fs::read_to_string(ws_root.join("Cargo.toml"))
        .map_err(|e| format!("read Cargo.toml: {e}"))?;
    let current = release::read_workspace_version(&cargo_raw)?;
    let target = resolve_target_version(&current, opts.bump, opts.version.as_deref())?;
    let tag = format!("v{target}");
    if !release::check_tag_available(ws_root, &tag) {
        return Err(format!("git tag '{tag}' already exists locally"));
    }
    let tracked_local = run_git_capture(ws_root, &["ls-files", ".cargo/config.local.toml"])?;
    if !tracked_local.trim().is_empty() {
        return Err(".cargo/config.local.toml is tracked in git; untrack it first".to_string());
    }
    let config_toml_path = ws_root.join(".cargo/config.toml");
    if config_toml_path.is_file() {
        let cfg_text = fs::read_to_string(&config_toml_path)
            .map_err(|e| format!("read .cargo/config.toml: {e}"))?;
        if cargo_config_has_patch(&cfg_text)? {
            return Err(".cargo/config.toml contains a [patch] section".to_string());
        }
    }
    let commit_msg = opts
        .message
        .clone()
        .unwrap_or_else(|| format!("release: {tag}"));
    let consumers_path = if opts.consumers_file.is_absolute() {
        opts.consumers_file.clone()
    } else {
        ws_root.join(&opts.consumers_file)
    };
    let consumers_base_dir = consumers_path
        .parent()
        .map_or_else(|| ws_root.to_path_buf(), Path::to_path_buf);
    let consumers = load_preflight_consumers(&consumers_path, opts)?;
    Ok(Preflight {
        current,
        target,
        tag,
        commit_msg,
        consumers_path,
        consumers_base_dir,
        consumers,
    })
}

fn load_preflight_consumers(path: &Path, opts: &PublishOptions) -> TaskResult<Vec<ConsumerConfig>> {
    if !opts.upgrade_consumers {
        return Ok(Vec::new());
    }
    if !path.is_file() {
        println!(
            "[INFO] Consumers file '{}' not found; skipping consumer upgrades.",
            opts.consumers_file.display()
        );
        return Ok(Vec::new());
    }
    let loaded = publish_consumers::load_consumers(path)?;
    let names: Vec<&str> = loaded.iter().map(|c| c.name.as_str()).collect();
    println!(
        "[PREFLIGHT] Discovered {} consumer(s): {}",
        loaded.len(),
        names.join(", ")
    );
    Ok(loaded)
}

fn print_dry_run_plan(pre: &Preflight, stage_paths: &[&str], opts: &PublishOptions) {
    println!("=== idle-theme publish dry-run (read-only) ===");
    println!("Mode: ZERO file edits, ZERO git mutations.");
    println!("Branch: main (verified)");
    println!("Version: {} -> {}", pre.current, pre.target);
    println!("Tag: {}", pre.tag);
    println!("Commit message: {}", pre.commit_msg);
    println!("Staged paths: {}", stage_paths.join(", "));
    println!("\nPlanned commands:");
    println!(
        "  1. Update [workspace.package].version in Cargo.toml -> \"{}\"",
        pre.target
    );
    println!("  2. cargo update --workspace --offline (fallback: cargo update --workspace)");
    println!("  3. cargo run -p idle-theme-check -- export-contract --out-dir ai");
    println!("  4. cargo run -p idle-theme-check -- export-ts --out-dir ts");
    println!("  5. cargo xtask check (10/10 gate; aborts before git mutation on failure)");
    println!("  6. git add -- {}", stage_paths.join(" "));
    println!("  7. git commit -m \"{}\"", pre.commit_msg);
    println!("  8. git tag -a {} -m \"idle-theme {}\"", pre.tag, pre.tag);
    if opts.no_push {
        println!("  9. [SKIPPED] git push origin main --tags (--no-push)");
    } else {
        println!("  9. git push origin main --tags");
    }
    if opts.upgrade_consumers {
        if opts.no_push {
            println!("\n[INFO] --no-push disables consumer upgrade execution in live mode.");
        }
        if pre.consumers.is_empty() {
            println!(
                "\nConsumer upgrade preview: none loaded from '{}'.",
                pre.consumers_path.display()
            );
        } else {
            publish_consumers::print_dry_run_consumers(
                &pre.consumers_base_dir,
                &pre.consumers,
                &pre.tag,
            );
        }
    }
}

fn prepare_and_verify_workspace(ws_root: &Path) -> TaskResult<bool> {
    if !run_cargo_ok(ws_root, &["update", "--workspace", "--offline"]) {
        println!("[INFO] Offline cargo update failed; retrying with network...");
        if !run_cargo_ok(ws_root, &["update", "--workspace"]) {
            return Ok(false);
        }
    }
    let exp_ai = [
        "run",
        "-p",
        "idle-theme-check",
        "--",
        "export-contract",
        "--out-dir",
        "ai",
    ];
    let exp_ts = [
        "run",
        "-p",
        "idle-theme-check",
        "--",
        "export-ts",
        "--out-dir",
        "ts",
    ];
    if !run_cargo_ok(ws_root, &exp_ai) || !run_cargo_ok(ws_root, &exp_ts) {
        return Ok(false);
    }
    check::run_check(ws_root, false)
}

fn run_cargo_ok(root: &Path, args: &[&str]) -> bool {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = match Command::new(cargo).current_dir(root).args(args).output() {
        Ok(o) => o,
        Err(err) => {
            eprintln!("[FAIL] cargo {} spawn error: {err}", args.join(" "));
            return false;
        }
    };
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !stdout.trim().is_empty() {
            eprintln!("{}", stdout.trim());
        }
        if !stderr.trim().is_empty() {
            eprintln!("{}", stderr.trim());
        }
        return false;
    }
    true
}

fn print_summary_table(theme_status: &str, results: &[ConsumerResult]) {
    println!("\n=== publish summary ===");
    println!("  {:<18} {theme_status}", "idle-theme");
    for r in results {
        println!("  {:<18} {}", r.name, r.status_label());
    }
}
