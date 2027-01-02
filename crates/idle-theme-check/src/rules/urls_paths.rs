//! Rule `IT010`: COEP external asset URLs and local absolute filesystem path leaks.

use crate::glob::matches_any_glob;
use crate::model::{LintRuleId, Severity, Violation};
use crate::rules::RuleContext;
use crate::scan::css::CssDocument;
use crate::scan::rust::RustScan;
use crate::scan::web::{HtmlScan, HtmlTag, ScriptScan};

const ALLOWED_URL_PREFIXES: &[&str] = &[
    "http://www.w3.org/2000/svg",
    "https://www.w3.org/2000/svg",
    "http://localhost",
    "https://localhost",
    "http://127.0.0.1",
    "https://127.0.0.1",
];

const WIN_PATH_SEGMENTS: &[&str] = &["users/", "devl/", "program", "windows/", "temp/"];

/// Scans text for leaked absolute Windows or Unix home directory paths (`IT010`).
pub(crate) fn check_local_paths(
    ctx: &RuleContext<'_>,
    rel: &str,
    text: &str,
    out: &mut Vec<Violation>,
) {
    if matches_any_glob(&ctx.config.allow_local_path_files, rel) {
        return;
    }
    for (idx, line) in text.lines().enumerate() {
        if let Some(col) = find_local_path_leak(line) {
            ctx.emit(
                out,
                LintRuleId::It010,
                Severity::Error,
                rel,
                idx + 1,
                col,
                "local absolute filesystem path leak detected".to_string(),
                Some(line.trim().to_string()),
            );
        }
    }
}

/// Flags external `http://`/`https://` URLs in CSS `@import` and `url(...)` (`IT010`).
pub(crate) fn check_css_urls(
    ctx: &RuleContext<'_>,
    rel: &str,
    doc: &CssDocument,
    out: &mut Vec<Violation>,
) {
    if matches_any_glob(&ctx.config.allow_external_url_files, rel) {
        return;
    }
    for rule in &doc.at_rules {
        if rule.name == "import" && contains_external_url(&rule.prelude) {
            ctx.emit(
                out,
                LintRuleId::It010,
                Severity::Error,
                rel,
                rule.line,
                rule.col,
                "external URL in @import violates COEP: require-corp".to_string(),
                Some(rule.prelude.clone()),
            );
        }
    }
    for decl in &doc.declarations {
        if contains_css_url_external(&decl.value) {
            ctx.emit(
                out,
                LintRuleId::It010,
                Severity::Error,
                rel,
                decl.line,
                decl.col,
                "external URL in CSS url(...) violates COEP: require-corp".to_string(),
                Some(format!("{}: {};", decl.property, decl.value)),
            );
        }
    }
}

/// Flags embedded external stylesheet/font URLs inside non-test Rust strings (`IT010`).
pub(crate) fn check_rust_urls(
    ctx: &RuleContext<'_>,
    rel: &str,
    scan: &RustScan,
    out: &mut Vec<Violation>,
) {
    if matches_any_glob(&ctx.config.allow_external_url_files, rel) {
        return;
    }
    for s in &scan.strings {
        if !s.value.contains("://") {
            continue;
        }
        let lower = s.value.to_ascii_lowercase();
        let has_asset_ctx = lower.contains("@import")
            || lower.contains("url(")
            || lower.contains("<link")
            || lower.contains("<script");
        if has_asset_ctx && contains_external_url(&s.value) {
            ctx.emit(
                out,
                LintRuleId::It010,
                Severity::Error,
                rel,
                s.line,
                s.col,
                "external asset URL violates COEP: require-corp".to_string(),
                None,
            );
        }
    }
}

/// Flags external `<link rel="stylesheet">` and `<script src>` URLs in HTML (`IT010`).
pub(crate) fn check_html_urls(
    ctx: &RuleContext<'_>,
    rel: &str,
    scan: &HtmlScan,
    out: &mut Vec<Violation>,
) {
    if matches_any_glob(&ctx.config.allow_external_url_files, rel) {
        return;
    }
    for doc in &scan.style_blocks {
        check_css_urls(ctx, rel, doc, out);
    }
    for tag in &scan.tags {
        check_asset_tag_url(ctx, rel, tag, out);
    }
}

/// Flags external asset URLs in JS/TS markup strings and inline styles (`IT010`).
pub(crate) fn check_script_urls(
    ctx: &RuleContext<'_>,
    rel: &str,
    scan: &ScriptScan,
    out: &mut Vec<Violation>,
) {
    if matches_any_glob(&ctx.config.allow_external_url_files, rel) {
        return;
    }
    for tag in &scan.tags {
        check_asset_tag_url(ctx, rel, tag, out);
    }
    for decl in &scan.style_decls {
        if contains_css_url_external(&decl.value) {
            ctx.emit(
                out,
                LintRuleId::It010,
                Severity::Error,
                rel,
                decl.line,
                decl.col,
                "external URL in script style violates COEP: require-corp".to_string(),
                None,
            );
        }
    }
}

fn check_asset_tag_url(ctx: &RuleContext<'_>, rel: &str, tag: &HtmlTag, out: &mut Vec<Violation>) {
    let attr_val = if tag.name == "link" {
        tag.attr("href")
    } else if tag.name == "script" {
        tag.attr("src")
    } else {
        None
    };
    if let Some(url) = attr_val
        && contains_external_url(url)
    {
        ctx.emit(
            out,
            LintRuleId::It010,
            Severity::Error,
            rel,
            tag.line,
            tag.col,
            format!(
                "external <{}> asset URL violates COEP: require-corp",
                tag.name
            ),
            Some(url.to_string()),
        );
    }
}

fn contains_css_url_external(value: &str) -> bool {
    if !value.contains('(') || !value.contains("://") {
        return false;
    }
    let lower = value.to_ascii_lowercase();
    let mut rest = lower.as_str();
    while let Some(pos) = rest.find("url(") {
        let after = &rest[pos + 4..];
        let end = after.find(')').unwrap_or(after.len());
        if contains_external_url(&after[..end]) {
            return true;
        }
        rest = after;
    }
    false
}

fn contains_external_url(text: &str) -> bool {
    if !text.contains("://") {
        return false;
    }
    let lower = text.to_ascii_lowercase();
    for scheme in ["http://", "https://"] {
        let mut rest = lower.as_str();
        while let Some(pos) = rest.find(scheme) {
            let candidate = &rest[pos..];
            if !ALLOWED_URL_PREFIXES
                .iter()
                .any(|ok| candidate.starts_with(ok))
            {
                return true;
            }
            rest = &rest[pos + scheme.len()..];
        }
    }
    false
}

/// Detects Windows drive paths or Unix `/Users/<name>/` / `/home/<name>/` segments.
fn find_local_path_leak(line: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    if !bytes.contains(&b'/') && !bytes.contains(&b':') {
        return None;
    }
    let lower = line.to_ascii_lowercase();
    for prefix in ["/users/", "/home/"] {
        let mut rest = lower.as_str();
        let mut offset = 0usize;
        while let Some(pos) = rest.find(prefix) {
            let abs = offset + pos;
            let after = &rest[pos + prefix.len()..];
            let seg_len = after
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-' || *b == b'.')
                .count();
            if seg_len > 0 && after.as_bytes().get(seg_len) == Some(&b'/') {
                return Some(abs + 1);
            }
            offset = abs + prefix.len();
            rest = after;
        }
    }
    for i in 0..bytes.len().saturating_sub(3) {
        if !bytes[i].is_ascii_alphabetic() || bytes[i + 1] != b':' {
            continue;
        }
        let prev_ok = i == 0 || (!bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_');
        if !prev_ok {
            continue;
        }
        if bytes[i + 2] == b'\\' && (bytes[i + 3].is_ascii_alphanumeric() || bytes[i + 3] == b'\\')
        {
            return Some(i + 1);
        }
        if bytes[i + 2] == b'/' {
            let tail = &lower[i + 3..];
            if WIN_PATH_SEGMENTS.iter().any(|seg| tail.starts_with(seg)) {
                return Some(i + 1);
            }
        }
    }
    None
}
