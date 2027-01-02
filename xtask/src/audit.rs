//! Reusable consumer repository theme-audit runner backing `cargo xtask audit-consumers`.

use core::fmt::Write as _;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use idle_theme_check::{
    FixOptions, LintConfig, LintReport, render_contract_files, run_lint_with_fixes,
    verify_contract_files,
};

use crate::TaskResult;
use crate::publish_manifest::{load_consumers, resolve_consumer_path};

/// Options controlling `cargo xtask audit-consumers` (`consumer-check`).
#[derive(Debug, Clone)]
pub struct AuditOptions {
    /// Explicit repository directories to audit (bypasses `consumers_file` when non-empty).
    pub repos: Vec<PathBuf>,
    /// Consumer TOML manifest used when `repos` is empty.
    pub consumers_file: PathBuf,
    /// Optional subset of consumer names to include.
    pub only: Vec<String>,
    /// Emit structured JSON summary instead of text.
    pub json: bool,
    /// Auto-repair mode (`check_only`, `safe_only`, or `safe_and_unsafe`) and `dry_run`.
    pub fix_options: FixOptions,
    /// Verify `ai/` contract parity alongside linting.
    pub check_ai_contract: bool,
}

/// Per-repository audit result without leaking local absolute filesystem paths.
#[derive(Debug, Clone)]
pub struct ConsumerAuditEntry {
    /// Consumer name or directory basename.
    pub name: String,
    /// Status code (`ok`, `violations`, `ai_drift`, `skipped_missing`, `skipped_unreadable`, `error`).
    pub status: String,
    /// Optional concise non-path detail string.
    pub detail: Option<String>,
    /// Optional full lint report (schema v2) when the repo was scanned.
    pub report: Option<LintReport>,
}

/// Aggregate fleet audit report emitted by `audit-consumers --format json`.
#[derive(Debug, Clone)]
pub struct ConsumerAuditSummary {
    /// Schema version for audit JSON output.
    pub schema_version: u32,
    /// Number of repositories actually scanned.
    pub repos_checked: usize,
    /// Number of scanned repositories with errors or contract drift.
    pub repos_with_errors: usize,
    /// Number of repositories skipped (missing or unreadable).
    pub repos_skipped: usize,
    /// Ordered per-repository entries.
    pub entries: Vec<ConsumerAuditEntry>,
}

/// Runs in-process theme guardrail audits across target repositories without invoking Cargo builds.
pub fn run_audit_consumers(ws_root: &Path, opts: &AuditOptions) -> TaskResult<bool> {
    let targets = resolve_targets(ws_root, opts)?;
    let expected_contract = if opts.check_ai_contract {
        Some(render_contract_files().map_err(|e| format!("render contract: {e}"))?)
    } else {
        None
    };
    let mut entries = Vec::with_capacity(targets.len());
    let mut repos_checked = 0usize;
    let mut repos_with_errors = 0usize;
    let mut repos_skipped = 0usize;

    for (name, path) in targets {
        let entry = audit_one_repo(&name, &path, opts, expected_contract.as_ref());
        match entry.status.as_str() {
            "skipped_missing" | "skipped_unreadable" => repos_skipped += 1,
            "ok" => repos_checked += 1,
            _ => {
                repos_checked += 1;
                repos_with_errors += 1;
            }
        }
        entries.push(entry);
    }

    let summary = ConsumerAuditSummary {
        schema_version: 1,
        repos_checked,
        repos_with_errors,
        repos_skipped,
        entries,
    };

    if opts.json {
        print!("{}", format_audit_json(&summary)?);
    } else {
        print_audit_text(&summary);
    }

    Ok(repos_with_errors == 0)
}

fn resolve_targets(ws_root: &Path, opts: &AuditOptions) -> TaskResult<Vec<(String, PathBuf)>> {
    let mut targets = Vec::new();
    if !opts.repos.is_empty() {
        for raw in &opts.repos {
            let abs = if raw.is_absolute() {
                raw.clone()
            } else {
                ws_root.join(raw)
            };
            let name = derive_repo_label(raw, ws_root);
            if opts.only.is_empty() || opts.only.iter().any(|f| f == &name) {
                targets.push((name, abs));
            }
        }
        return Ok(targets);
    }
    let manifest_path = if opts.consumers_file.is_absolute() {
        opts.consumers_file.clone()
    } else {
        ws_root.join(&opts.consumers_file)
    };
    let consumers = load_consumers(&manifest_path)?;
    let base_dir = manifest_path.parent().unwrap_or(ws_root);
    for c in consumers {
        if opts.only.is_empty() || opts.only.iter().any(|f| f == &c.name) {
            let abs = resolve_consumer_path(base_dir, &c.path);
            targets.push((c.name, abs));
        }
    }
    Ok(targets)
}

fn derive_repo_label(raw: &Path, ws_root: &Path) -> String {
    if raw == Path::new(".") {
        return ws_root
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("workspace")
            .to_string();
    }
    raw.file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty() && *s != ".")
        .unwrap_or("repo")
        .to_string()
}

fn audit_one_repo(
    name: &str,
    repo_path: &Path,
    opts: &AuditOptions,
    expected_contract: Option<&BTreeMap<String, String>>,
) -> ConsumerAuditEntry {
    match repo_path.try_exists() {
        Ok(true) if repo_path.is_dir() => {}
        Ok(true) => {
            return ConsumerAuditEntry {
                name: name.to_string(),
                status: "skipped_missing".to_string(),
                detail: Some("target is not a directory".to_string()),
                report: None,
            };
        }
        Ok(false) => {
            return ConsumerAuditEntry {
                name: name.to_string(),
                status: "skipped_missing".to_string(),
                detail: Some("directory not found".to_string()),
                report: None,
            };
        }
        Err(_) => {
            return ConsumerAuditEntry {
                name: name.to_string(),
                status: "skipped_unreadable".to_string(),
                detail: Some("permission or sandbox restriction".to_string()),
                report: None,
            };
        }
    }
    if fs::read_dir(repo_path).is_err() {
        return ConsumerAuditEntry {
            name: name.to_string(),
            status: "skipped_unreadable".to_string(),
            detail: Some("cannot read directory entries".to_string()),
            report: None,
        };
    }

    let cfg = match LintConfig::load_for_root(repo_path, None) {
        Ok(c) => c,
        Err(err) => {
            return ConsumerAuditEntry {
                name: name.to_string(),
                status: "error".to_string(),
                detail: Some(sanitize_error(&err.to_string(), repo_path)),
                report: None,
            };
        }
    };
    let report = match run_lint_with_fixes(repo_path, &cfg, opts.fix_options) {
        Ok(r) => r,
        Err(err) => {
            return ConsumerAuditEntry {
                name: name.to_string(),
                status: "error".to_string(),
                detail: Some(sanitize_error(&err.to_string(), repo_path)),
                report: None,
            };
        }
    };

    let mut detail_parts = Vec::new();
    let mut ai_drift = false;
    if let Some(expected) = expected_contract
        && verify_contract_files(&repo_path.join("ai"), expected).is_err()
    {
        ai_drift = true;
        detail_parts.push("ai/ contract drift or missing".to_string());
    }
    let status = if report.has_errors() {
        "violations"
    } else if ai_drift {
        "ai_drift"
    } else {
        "ok"
    };
    let detail = (!detail_parts.is_empty()).then(|| detail_parts.join("; "));
    ConsumerAuditEntry {
        name: name.to_string(),
        status: status.to_string(),
        detail,
        report: Some(report),
    }
}

fn sanitize_error(msg: &str, repo_path: &Path) -> String {
    let raw = repo_path.to_string_lossy();
    let scrubbed = msg.replace(raw.as_ref(), "<repo>");
    scrubbed.replace('\\', "/")
}

fn format_audit_json(summary: &ConsumerAuditSummary) -> TaskResult<String> {
    let mut out = String::with_capacity(summary.entries.len().saturating_mul(256) + 128);
    out.push_str("{\n");
    let _ = writeln!(out, "  \"schema_version\": {},", summary.schema_version);
    let _ = writeln!(out, "  \"repos_checked\": {},", summary.repos_checked);
    let _ = writeln!(
        out,
        "  \"repos_with_errors\": {},",
        summary.repos_with_errors
    );
    let _ = writeln!(out, "  \"repos_skipped\": {},", summary.repos_skipped);
    out.push_str("  \"entries\": [");
    if !summary.entries.is_empty() {
        out.push('\n');
    }
    for (idx, entry) in summary.entries.iter().enumerate() {
        out.push_str("    {\n      \"name\": ");
        write_json_str(&mut out, &entry.name);
        out.push_str(",\n      \"status\": ");
        write_json_str(&mut out, &entry.status);
        if let Some(detail) = &entry.detail {
            out.push_str(",\n      \"detail\": ");
            write_json_str(&mut out, detail);
        }
        if let Some(report) = &entry.report {
            out.push_str(",\n      \"report\": ");
            let r_json = report
                .to_json_pretty()
                .map_err(|e| format!("audit report json failed: {e}"))?;
            for (li, line) in r_json.trim_end().lines().enumerate() {
                if li > 0 {
                    out.push_str("      ");
                }
                out.push_str(line);
                out.push('\n');
            }
            out.push_str("    }");
        } else {
            out.push_str("\n    }");
        }
        if idx + 1 < summary.entries.len() {
            out.push(',');
        }
        out.push('\n');
    }
    if !summary.entries.is_empty() {
        out.push_str("  ]\n");
    } else {
        out.push_str("]\n");
    }
    out.push_str("}\n");
    Ok(out)
}

fn write_json_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn print_audit_text(summary: &ConsumerAuditSummary) {
    println!(
        "Consumer audit summary: {} checked, {} with errors, {} skipped.",
        summary.repos_checked, summary.repos_with_errors, summary.repos_skipped
    );
    for entry in &summary.entries {
        match &entry.report {
            Some(r) => {
                let extra = entry
                    .detail
                    .as_deref()
                    .map(|d| format!(" ({d})"))
                    .unwrap_or_default();
                println!(
                    "  [{}] {}: {} files, {} errors, {} warnings{extra}",
                    entry.status.to_ascii_uppercase(),
                    entry.name,
                    r.scanned_files,
                    r.error_count,
                    r.warning_count
                );
                if let Some(fx) = &r.fix_summary {
                    let verb = if fx.dry_run { "would apply" } else { "applied" };
                    println!(
                        "      {verb} {} fixes (safe={}, unsafe={}) across {} files",
                        fx.fixes_count,
                        fx.safe_fixes_count,
                        fx.unsafe_fixes_count,
                        fx.files_changed
                    );
                }
            }
            None => {
                let detail = entry.detail.as_deref().unwrap_or("-");
                println!(
                    "  [{}] {}: {detail}",
                    entry.status.to_ascii_uppercase(),
                    entry.name
                );
            }
        }
    }
}
