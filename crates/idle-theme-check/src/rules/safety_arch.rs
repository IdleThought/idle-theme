//! Rules `IT008` (no nested `backdrop-filter`), `IT011` (safety & encoding hygiene),
//! and `IT012` (file line caps).

use crate::glob::matches_any_glob;
use crate::model::{LintRuleId, Severity, Violation};
use crate::rules::RuleContext;
use crate::scan::css::CssDocument;
use crate::scan::rust::{RustScan, is_test_path};
use crate::scan::{FileKind, ScannedFile};

/// Validates UTF-8, absence of BOM, and LF-only line endings (`IT011`).
pub(crate) fn check_encoding<'a>(
    ctx: &RuleContext<'_>,
    file: &'a ScannedFile,
    out: &mut Vec<Violation>,
) -> Option<&'a str> {
    let rel = file.rel_path.as_str();
    let bytes = &file.raw_bytes;
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        ctx.emit(
            out,
            LintRuleId::It011,
            Severity::Error,
            rel,
            1,
            1,
            "file contains a UTF-8 BOM (must be UTF-8 without BOM)".to_string(),
            None,
        );
    }
    let Ok(text) = core::str::from_utf8(bytes) else {
        ctx.emit(
            out,
            LintRuleId::It011,
            Severity::Error,
            rel,
            1,
            1,
            "file is not valid UTF-8".to_string(),
            None,
        );
        return None;
    };
    if let Some((idx, _)) = text.lines().enumerate().find(|(_, l)| l.contains('\r')) {
        ctx.emit(
            out,
            LintRuleId::It011,
            Severity::Error,
            rel,
            idx + 1,
            1,
            "file uses CRLF line endings (must be LF-only)".to_string(),
            None,
        );
    } else if text.contains('\r') {
        ctx.emit(
            out,
            LintRuleId::It011,
            Severity::Error,
            rel,
            1,
            1,
            "file contains CR (\\r) line endings (must be LF-only)".to_string(),
            None,
        );
    }
    Some(text)
}

/// Checks file line counts against `[max_lines]` (`IT012`).
pub(crate) fn check_line_caps(
    ctx: &RuleContext<'_>,
    rel: &str,
    kind: FileKind,
    text: &str,
    out: &mut Vec<Violation>,
) {
    if ctx.config.is_long_file_allowed(rel) {
        return;
    }
    let caps = ctx.config.max_lines;
    let limit = match kind {
        FileKind::Css => caps.css,
        FileKind::Rust => {
            let file_name = rel.rsplit('/').next().unwrap_or(rel);
            if file_name == "main.rs" {
                caps.rs_main
            } else if file_name == "lib.rs" || file_name == "mod.rs" {
                caps.rs_mod
            } else if is_test_path(rel) {
                caps.rs_test
            } else {
                caps.rs
            }
        }
        _ => return,
    };
    let count = text.lines().count();
    if count > limit {
        ctx.emit(
            out,
            LintRuleId::It012,
            Severity::Error,
            rel,
            count,
            1,
            format!("file has {count} lines (exceeds cap of {limit})"),
            None,
        );
    }
}

/// Flags committed `.cargo/config.toml` local `[patch]` pointing at `idle-theme.git` (`IT011`).
pub(crate) fn check_cargo_config(
    ctx: &RuleContext<'_>,
    rel: &str,
    text: &str,
    out: &mut Vec<Violation>,
) {
    let mut in_idle_patch = false;
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_idle_patch = trimmed.contains("patch.")
                && trimmed.to_ascii_lowercase().contains("idle-theme.git");
            continue;
        }
        if in_idle_patch && trimmed.contains("path") && trimmed.contains('=') {
            ctx.emit(
                out,
                LintRuleId::It011,
                Severity::Error,
                rel,
                idx + 1,
                1,
                "committed local [patch] override for idle-theme.git breaks clean builds"
                    .to_string(),
                Some(trimmed.to_string()),
            );
        }
    }
}

/// Enforces the 3-plane no-nested-blur leaf rule (`IT008`).
pub(crate) fn check_css_backdrop(
    ctx: &RuleContext<'_>,
    rel: &str,
    doc: &CssDocument,
    out: &mut Vec<Violation>,
) {
    for decl in &doc.declarations {
        if decl.property != "backdrop-filter" && decl.property != "-webkit-backdrop-filter" {
            continue;
        }
        if decl.value.trim().eq_ignore_ascii_case("none") {
            continue;
        }
        if decl.inside_nested_rule || decl.selectors.is_empty() {
            ctx.emit(
                out,
                LintRuleId::It008,
                Severity::Error,
                rel,
                decl.line,
                decl.col,
                format!(
                    "nested or inline '{}' is forbidden (3-plane blur budget)",
                    decl.property
                ),
                Some(format!("{}: {};", decl.property, decl.value)),
            );
            continue;
        }
        for sel in &decl.selectors {
            if !ctx.plane2_selectors.contains(sel.as_str()) {
                ctx.emit(
                    out,
                    LintRuleId::It008,
                    Severity::Error,
                    rel,
                    decl.line,
                    decl.col,
                    format!("selector '{sel}' is not an approved Plane 2 blur leaf selector"),
                    Some(format!("{sel} {{ {}: {}; }}", decl.property, decl.value)),
                );
            }
        }
    }
}

/// Reports non-test Rust `unsafe`, `.unwrap()`, `.expect()`, and `panic!()` (`IT011`).
pub(crate) fn check_rust_safety(
    ctx: &RuleContext<'_>,
    rel: &str,
    scan: &RustScan,
    out: &mut Vec<Violation>,
) {
    let allow_unsafe = matches_any_glob(&ctx.config.allow_unsafe_files, rel);
    for hit in &scan.safety_hits {
        if hit.kind == "unsafe" && allow_unsafe {
            continue;
        }
        ctx.emit(
            out,
            LintRuleId::It011,
            Severity::Error,
            rel,
            hit.line,
            hit.col,
            format!("forbidden production {} usage", hit.detail),
            None,
        );
    }
}
