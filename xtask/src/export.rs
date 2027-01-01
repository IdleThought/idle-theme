//! In-process wrappers around `idle-theme-check` lint, export, determinism, and WCAG APIs.

use std::path::{Path, PathBuf};

use idle_theme_check::{
    DeterminismStatus, FixOptions, LintConfig, export_contract, export_ts_bridge,
    run_lint_with_fixes, verify_all_builtin_wcag, verify_determinism,
};

use crate::TaskResult;

fn resolve_path(ws_root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        ws_root.join(path)
    }
}

/// Runs `idle-theme-check` lint rules (`IT001`-`IT021`) and optional auto-repairs against `target`.
pub fn run_lint_cmd(
    ws_root: &Path,
    target: &Path,
    config: Option<&Path>,
    json: bool,
    fix_options: FixOptions,
) -> TaskResult<bool> {
    let target_dir = resolve_path(ws_root, target);
    let cfg =
        LintConfig::load_for_root(&target_dir, config).map_err(|e| format!("lint config: {e}"))?;
    let report = run_lint_with_fixes(&target_dir, &cfg, fix_options)
        .map_err(|e| format!("lint scan: {e}"))?;
    if json {
        let out = report
            .to_json_pretty()
            .map_err(|e| format!("lint json: {e}"))?;
        print!("{out}");
    } else {
        print!("{}", report.format_text());
    }
    Ok(!report.has_errors())
}

/// Regenerates or verifies `ai/AI_UI_CONTRACT.md` and `ai/manifest.json`.
pub fn run_export_contract(ws_root: &Path, out_dir: &Path, check: bool) -> TaskResult<bool> {
    let target = resolve_path(ws_root, out_dir);
    let entries =
        export_contract(&target, check).map_err(|e| format!("export-contract failed: {e}"))?;
    for entry in &entries {
        println!("{:?} {}  {}", entry.status, entry.sha256, entry.path);
    }
    Ok(entries.iter().all(|e| e.status == DeterminismStatus::Match))
}

/// Regenerates or verifies the 9-file TypeScript/CSS bridge under `out_dir`.
pub fn run_export_ts(
    ws_root: &Path,
    out_dir: &Path,
    check: bool,
    legacy_aliases: bool,
) -> TaskResult<bool> {
    let target = resolve_path(ws_root, out_dir);
    let entries = export_ts_bridge(&target, legacy_aliases, check)
        .map_err(|e| format!("export-ts failed: {e}"))?;
    for entry in &entries {
        println!("{:?} {}  {}", entry.status, entry.sha256, entry.path);
    }
    Ok(entries.iter().all(|e| e.status == DeterminismStatus::Match))
}

/// Verifies byte-for-byte SHA-256 parity across all 11 generated `ai/` and `ts/` artifacts.
pub fn run_verify_determinism(ws_root: &Path, ai_dir: &Path, ts_dir: &Path) -> TaskResult<bool> {
    let ai = resolve_path(ws_root, ai_dir);
    let ts = resolve_path(ws_root, ts_dir);
    let report = verify_determinism(&ai, &ts).map_err(|e| format!("verify-determinism: {e}"))?;
    for entry in &report.entries {
        println!("{:?} {}  {}", entry.status, entry.sha256, entry.path);
    }
    let all_match = report
        .entries
        .iter()
        .all(|e| e.status == DeterminismStatus::Match);
    let ok = report.ok && all_match && report.entries.len() == 11;
    if ok {
        println!(
            "[PASS] Determinism verified: {}/11 files match byte-for-byte.",
            report.entries.len()
        );
    } else {
        eprintln!(
            "[FAIL] Determinism check failed ({} entries checked, expected 11 matches).",
            report.entries.len()
        );
    }
    Ok(ok)
}

/// Verifies WCAG 2.1 contrast compliance across all 16 built-in themes and 11 swatches.
pub fn run_verify_wcag() -> TaskResult<bool> {
    let summary = verify_all_builtin_wcag();
    println!(
        "WCAG matrix ({} themes x {} swatches): theme min={:.2}:1 max={:.2}:1, swatch min={:.2}:1 max={:.2}:1",
        summary.themes_checked,
        summary.swatches_checked,
        summary.min_theme_ratio,
        summary.max_theme_ratio,
        summary.min_swatch_ratio,
        summary.max_swatch_ratio
    );
    for failure in &summary.failures {
        eprintln!("[FAIL] {failure}");
    }
    if summary.failures.is_empty() {
        println!(
            "[PASS] WCAG 2.1 matrix passed ({}x{}, 0 failures).",
            summary.themes_checked, summary.swatches_checked
        );
        Ok(true)
    } else {
        Ok(false)
    }
}
