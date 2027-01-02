//! Deterministic AI contract exporter (`ai/AI_UI_CONTRACT.md` and `ai/manifest.json`).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use idle_theme_core::{
    BUILTIN_SWATCHES, BUILTIN_THEMES, HexColor, WcagReport, evaluate_accent_meter,
    evaluate_theme_wcag, find_builtin_theme,
};
use idle_theme_css::{DEFINED_IT_CLASSES, DEFINED_IT_VARS, PLANE2_LEAF_SELECTORS};
use idle_theme_icons::{ALL_ICONS, IconGroup};
use serde_json::{Value, json};

use crate::component_meta::{ComponentSpec, canonical_components};
use crate::contract_md::build_contract_markdown;
use crate::hash::sha256_hex;
use crate::model::{CheckError, DeterminismStatus, FileHashEntry, LintRuleId};

/// Exports deterministic `AI_UI_CONTRACT.md` and `manifest.json` bytes keyed by filename.
pub fn render_contract_files() -> Result<BTreeMap<String, String>, CheckError> {
    let components = canonical_components();
    let wcag_reports: Vec<WcagReport> = BUILTIN_THEMES.iter().map(evaluate_theme_wcag).collect();
    let manifest = canonicalize_json_value(build_manifest_value(&components, &wcag_reports)?);
    let mut manifest_json = serde_json::to_string_pretty(&manifest)?;
    manifest_json.push('\n');
    let contract_md = build_contract_markdown(&components, &wcag_reports);

    let mut files = BTreeMap::new();
    files.insert("AI_UI_CONTRACT.md".to_string(), contract_md);
    files.insert("manifest.json".to_string(), manifest_json);
    Ok(files)
}

/// Verifies existing `ai/` files against pre-rendered contract outputs without regenerating them.
pub fn verify_contract_files(
    out_dir: &Path,
    expected: &BTreeMap<String, String>,
) -> Result<Vec<FileHashEntry>, CheckError> {
    write_or_check_files(out_dir, expected, true)
}

/// Recursively sorts JSON object keys lexicographically so output stays deterministic even when
/// `serde_json/preserve_order` is enabled through Cargo feature unification.
#[must_use]
pub fn canonicalize_json_value(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<String, Value> = map
                .into_iter()
                .map(|(k, v)| (k, canonicalize_json_value(v)))
                .collect();
            let mut out = serde_json::Map::with_capacity(sorted.len());
            for (k, v) in sorted {
                out.insert(k, v);
            }
            Value::Object(out)
        }
        Value::Array(items) => {
            Value::Array(items.into_iter().map(canonicalize_json_value).collect())
        }
        scalar => scalar,
    }
}

/// Writes or verifies `ai/AI_UI_CONTRACT.md` and `ai/manifest.json` under `out_dir`.
pub fn export_contract(out_dir: &Path, check_only: bool) -> Result<Vec<FileHashEntry>, CheckError> {
    let files = render_contract_files()?;
    write_or_check_files(out_dir, &files, check_only)
}

/// Shared deterministic write-or-verify helper used by both exporters.
pub(crate) fn write_or_check_files(
    out_dir: &Path,
    files: &BTreeMap<String, String>,
    check_only: bool,
) -> Result<Vec<FileHashEntry>, CheckError> {
    if !check_only {
        fs::create_dir_all(out_dir).map_err(|source| CheckError::Io {
            path: out_dir.display().to_string(),
            source,
        })?;
    }
    let mut entries = Vec::with_capacity(files.len());
    for (name, content) in files {
        let target = out_dir.join(name);
        let expected_hash = sha256_hex(content.as_bytes());
        if check_only {
            let status = match fs::read(&target) {
                Ok(existing) if existing == content.as_bytes() => DeterminismStatus::Match,
                Ok(_) => DeterminismStatus::Drift,
                Err(_) => DeterminismStatus::Missing,
            };
            entries.push(FileHashEntry {
                path: name.clone(),
                sha256: expected_hash.clone(),
                status,
            });
            if status != DeterminismStatus::Match {
                return Err(CheckError::DeterminismDrift(format!(
                    "{} is {:?} (expected sha256 {expected_hash})",
                    target.display(),
                    status
                )));
            }
        } else {
            fs::write(&target, content.as_bytes()).map_err(|source| CheckError::Io {
                path: target.display().to_string(),
                source,
            })?;
            entries.push(FileHashEntry {
                path: name.clone(),
                sha256: expected_hash,
                status: DeterminismStatus::Match,
            });
        }
    }
    Ok(entries)
}

fn build_manifest_value(
    component_specs: &[ComponentSpec],
    wcag_reports: &[WcagReport],
) -> Result<Value, CheckError> {
    let themes: Vec<Value> = BUILTIN_THEMES
        .iter()
        .zip(wcag_reports.iter())
        .map(|(theme, report)| theme_to_json(theme, report))
        .collect();
    let components = serde_json::to_value(component_specs)?;
    let lint_rules: Vec<&str> = LintRuleId::ALL
        .into_iter()
        .map(LintRuleId::as_str)
        .collect();
    let lint_rule_catalog: Vec<Value> = LintRuleId::ALL
        .into_iter()
        .map(|rule| {
            let meta = crate::advice::rule_metadata(rule);
            json!({
                "id": meta.id.as_str(),
                "slug": meta.slug,
                "default_severity": meta.default_severity,
                "fix_safety": meta.fix_safety.as_str(),
                "summary": meta.summary
            })
        })
        .collect();
    Ok(json!({
        "$schema": "urn:idle-theme:schema:manifest-v1",
        "schema_version": "1.0.0",
        "idle_theme_version": env!("CARGO_PKG_VERSION"),
        "msrv": "1.95",
        "css_prefix": "--it-",
        "class_prefix": "it-",
        "tokens": build_tokens_json(),
        "themes": themes,
        "accent_swatches": build_swatches_json(),
        "densities": {
            "comfortable": {
                "control_h_px": 34,
                "control_h_sm_px": 28,
                "topbar_h_px": 52,
                "sidebar_w_px": 256,
                "card_pad_px": 16,
                "page_gap_px": 16,
                "table_row_h_px": 38
            },
            "compact": {
                "control_h_px": 28,
                "control_h_sm_px": 24,
                "topbar_h_px": 44,
                "sidebar_w_px": 224,
                "card_pad_px": 12,
                "page_gap_px": 12,
                "table_row_h_px": 30
            }
        },
        "glass_modes": ["liquid", "subtle", "crisp"],
        "icon_groups": build_icon_groups_json(),
        "icons": build_icons_json(),
        "components": components,
        "allowlisted_domain_namespaces": allowlisted_namespaces_json(),
        "lint_rules": lint_rules,
        "lint_rule_catalog": lint_rule_catalog,
        "cli_contract": {
            "report_schema_version": 2,
            "formats": ["text", "json"],
            "flags": ["--root", "--config", "--format", "--fix", "--dry-run", "--unsafe-fixes"],
            "safe_fix_rules": ["IT009", "IT011", "IT016", "IT018", "IT019"],
            "unsafe_fix_rules": ["IT002", "IT021"]
        }
    }))
}

fn theme_to_json(theme: &idle_theme_core::ThemeDefinition, report: &WcagReport) -> Value {
    let aliases: Vec<&str> = match theme.id.as_str() {
        "idle-midnight" => vec!["dark"],
        "idle-daylight" => vec!["light"],
        _ => Vec::new(),
    };
    let mut wcag = BTreeMap::new();
    for pair in report.pairs() {
        wcag.insert(
            pair.label.as_ref().to_string(),
            json!({ "ratio": pair.rounded_ratio(), "grade": pair.grade.as_str() }),
        );
    }
    let p = theme.palette;
    let palette = json!({
        "bg_canvas": p.bg_canvas,
        "bg_surface": p.bg_surface,
        "bg_elevated": p.bg_elevated,
        "border_default": p.border_default,
        "text_primary": p.text_primary,
        "text_secondary": p.text_secondary,
        "text_muted": p.text_muted,
        "accent_primary": p.accent_primary,
        "accent_secondary": p.accent_secondary,
        "status_safe": p.status_safe,
        "status_warn": p.status_warn,
        "status_danger": p.status_danger,
        "series_1": p.series_1,
        "series_2": p.series_2,
        "series_3": p.series_3,
        "series_4": p.series_4,
        "series_5": p.series_5,
        "series_6": p.series_6,
        "series_7": p.series_7,
        "series_8": p.series_8
    });
    json!({
        "id": theme.id.as_str(),
        "name": theme.name.as_ref(),
        "kind": theme.kind.as_str(),
        "aliases": aliases,
        "wcag_text_primary_on_surface": report.text_primary_on_surface.rounded_ratio(),
        "wcag_text_muted_on_surface": report.text_muted_on_surface.rounded_ratio(),
        "wcag": wcag,
        "palette": palette
    })
}

fn build_swatches_json() -> Vec<Value> {
    let dark_bg = find_builtin_theme("idle-midnight")
        .map(|t| t.palette.bg_surface)
        .unwrap_or(HexColor::from_hex_u32(0x141a24));
    let light_bg = find_builtin_theme("idle-daylight")
        .map(|t| t.palette.bg_surface)
        .unwrap_or(HexColor::WHITE);
    BUILTIN_SWATCHES
        .iter()
        .map(|sw| {
            let dm = evaluate_accent_meter(sw.dark_hex.as_rgb(), dark_bg.as_rgb());
            let lm = evaluate_accent_meter(sw.light_hex.as_rgb(), light_bg.as_rgb());
            json!({
                "id": sw.id.as_str(),
                "name": sw.name,
                "dark_hex": sw.dark_hex,
                "light_hex": sw.light_hex,
                "wcag_dark_on_idle_midnight": dm.on_surface.rounded_ratio(),
                "wcag_dark_ink_on_accent": dm.ink_on_accent.rounded_ratio(),
                "wcag_light_on_idle_daylight": lm.on_surface.rounded_ratio(),
                "wcag_light_ink_on_accent": lm.ink_on_accent.rounded_ratio()
            })
        })
        .collect()
}

fn build_tokens_json() -> Value {
    let pick = |prefixes: &[&str]| -> Vec<&str> {
        DEFINED_IT_VARS
            .iter()
            .copied()
            .filter(|v| prefixes.iter().any(|p| v.starts_with(p)))
            .collect()
    };
    let density_prefixes = [
        "--it-control-",
        "--it-btn-",
        "--it-icon-btn-",
        "--it-input-",
        "--it-topbar-",
        "--it-sidebar-",
        "--it-nav-",
        "--it-footer-",
        "--it-strip-",
        "--it-card-",
        "--it-kpi-",
        "--it-page-",
        "--it-table-",
        "--it-modal-",
        "--it-drawer-",
    ];
    let color_prefixes = [
        "--it-bg-",
        "--it-border-",
        "--it-text-",
        "--it-accent-",
        "--it-status-",
        "--it-series-",
    ];
    let type_prefixes = ["--it-font-", "--it-text-", "--it-leading-", "--it-weight-"];
    json!({
        "all_defined_vars": DEFINED_IT_VARS,
        "colors": pick(&color_prefixes),
        "defined_classes": DEFINED_IT_CLASSES,
        "density_vars": pick(&density_prefixes),
        "glass_plane2_leaf_selectors": PLANE2_LEAF_SELECTORS,
        "motion": pick(&["--it-ease-"]),
        "radii": pick(&["--it-radius-"]),
        "shadows": pick(&["--it-shadow-"]),
        "spacing": pick(&["--it-space-"]),
        "typography": pick(&type_prefixes),
        "z_index": pick(&["--it-z-"])
    })
}

fn build_icons_json() -> Vec<Value> {
    ALL_ICONS
        .iter()
        .map(|s| {
            json!({
                "id": format!("{:?}", s.id),
                "slug": s.slug,
                "category": s.category.as_str(),
                "group": s.group.as_str(),
                "default_size_px": s.default_size.px(),
                "aria_hint": s.aria_hint
            })
        })
        .collect()
}

fn build_icon_groups_json() -> Vec<Value> {
    IconGroup::ALL
        .into_iter()
        .map(|group| {
            let icons: Vec<&str> = group.icons().iter().map(|id| id.as_str()).collect();
            json!({
                "id": group.as_str(),
                "disposition": format!("{:?}", group.disposition()),
                "icons": icons
            })
        })
        .collect()
}

fn allowlisted_namespaces_json() -> Value {
    json!({
        "market": ["--series-price", "--series-vwap", "--series-bull", "--series-spy", "--series-shadow", "--series-volume", "--series-bear", "--series-signal"],
        "telemetry": ["--series-cpu", "--series-ram", "--series-gpu", "--series-net-down", "--series-net-up", "--series-disk", "--series-temp", "--series-pinned"]
    })
}
