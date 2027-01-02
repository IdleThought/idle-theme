//! Byte-for-byte SHA-256 determinism verification and WCAG 2.1 matrix verification.

use std::fs;
use std::path::Path;

use idle_theme_core::{
    BUILTIN_SWATCHES, BUILTIN_THEMES, evaluate_accent_meter, evaluate_theme_wcag, round2,
};

use crate::contract::render_contract_files;
use crate::export_ts::render_ts_files;
use crate::hash::sha256_hex;
use crate::model::{
    CheckError, DeterminismReport, DeterminismStatus, FileHashEntry, WcagMatrixSummary,
};

/// Regenerates `ai/` and `ts/` twice in memory and compares SHA-256 hashes against disk.
pub fn verify_determinism(ai_dir: &Path, ts_dir: &Path) -> Result<DeterminismReport, CheckError> {
    let mut entries = Vec::with_capacity(11);
    let mut ok = true;

    {
        let ai_run1 = render_contract_files()?;
        let ai_run2 = render_contract_files()?;
        for (name, bytes1) in &ai_run1 {
            let bytes2 = ai_run2.get(name);
            let entry = compare_entry(
                "ai",
                ai_dir,
                name,
                bytes1.as_bytes(),
                bytes2.map(String::as_bytes),
            );
            if entry.status != DeterminismStatus::Match {
                ok = false;
            }
            entries.push(entry);
        }
    }

    {
        let ts_run1 = render_ts_files(false);
        let ts_run2 = render_ts_files(false);
        for (name, bytes1) in &ts_run1 {
            let bytes2 = ts_run2.get(name);
            let entry = compare_entry(
                "ts",
                ts_dir,
                name,
                bytes1.as_bytes(),
                bytes2.map(String::as_bytes),
            );
            if entry.status != DeterminismStatus::Match {
                ok = false;
            }
            entries.push(entry);
        }
    }

    Ok(DeterminismReport { ok, entries })
}

fn compare_entry(
    label: &str,
    dir: &Path,
    name: &str,
    run1: &[u8],
    run2: Option<&[u8]>,
) -> FileHashEntry {
    let rel = format!("{label}/{name}");
    let h1 = sha256_hex(run1);
    if run2 != Some(run1) {
        return FileHashEntry {
            path: rel,
            sha256: h1,
            status: DeterminismStatus::GeneratorMismatch,
        };
    }
    let disk_path = dir.join(name);
    let status = match fs::read(&disk_path) {
        Ok(existing) if existing == run1 => DeterminismStatus::Match,
        Ok(_) => DeterminismStatus::Drift,
        Err(_) => DeterminismStatus::Missing,
    };
    FileHashEntry {
        path: rel,
        sha256: h1,
        status,
    }
}

/// Programmatically verifies WCAG 2.1 AA/AAA compliance across all 16 themes x 11 swatches.
#[must_use]
pub fn verify_all_builtin_wcag() -> WcagMatrixSummary {
    let mut min_theme_ratio = f64::INFINITY;
    let mut max_theme_ratio = 0.0_f64;
    let mut min_swatch_ratio = f64::INFINITY;
    let mut max_swatch_ratio = 0.0_f64;
    let mut failures = Vec::new();

    for theme in &BUILTIN_THEMES {
        let report = evaluate_theme_wcag(theme);
        min_theme_ratio = min_theme_ratio.min(report.min_ratio());
        max_theme_ratio = max_theme_ratio.max(report.max_ratio());
        if !report.text_primary_passes_aaa() {
            failures.push(format!("{} text_primary failed AAA", theme.id.as_str()));
        }
        for pair in report.failing_aa_pairs() {
            failures.push(format!(
                "{} {} failed AA ({:.2}:1)",
                theme.id.as_str(),
                pair.label,
                pair.rounded_ratio()
            ));
        }
        for swatch in &BUILTIN_SWATCHES {
            let fg = swatch.color_for_kind(theme.kind).as_rgb();
            let meter = evaluate_accent_meter(fg, theme.palette.bg_surface.as_rgb());
            let pair_min = meter.min_ratio();
            min_swatch_ratio = min_swatch_ratio.min(pair_min);
            max_swatch_ratio =
                max_swatch_ratio.max(meter.on_surface.ratio.max(meter.ink_on_accent.ratio));
            if !meter.passes_aa() {
                failures.push(format!(
                    "swatch {} on {} failed AA ({:.2}:1)",
                    swatch.id.as_str(),
                    theme.id.as_str(),
                    round2(pair_min)
                ));
            }
        }
    }

    WcagMatrixSummary {
        themes_checked: BUILTIN_THEMES.len(),
        swatches_checked: BUILTIN_SWATCHES.len(),
        min_theme_ratio: round2(min_theme_ratio),
        max_theme_ratio: round2(max_theme_ratio),
        min_swatch_ratio: round2(min_swatch_ratio),
        max_swatch_ratio: round2(max_swatch_ratio),
        failures,
    }
}
