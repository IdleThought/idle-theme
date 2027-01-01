//! Encoding normalization (`IT011`) and HTML auto-repair edits for `IT009` and `IT016`.

use std::collections::{BTreeMap, BTreeSet};

use crate::config::LintConfig;
use crate::fix::code_fix::{collect_rust_edits, collect_script_edits};
use crate::fix::css_fix::collect_css_edits;
use crate::fix::css_fix_rules::{TextEdit, collect_var_edits};
use crate::fix::mappings::legacy_data_attr_target;
use crate::fix::types::{FixChange, FixSafety};
use crate::model::LintRuleId;
use crate::scan::FileKind;

pub(crate) const LEGACY_KEBAB: &[&str] =
    &["data-glass", "data-glow", "data-corners", "data-density"];

/// Strips leading UTF-8 BOM and normalizes CRLF/CR to LF when `IT011` is flagged.
#[must_use]
pub(crate) fn fix_encoding_bytes(
    rel: &str,
    raw: &[u8],
    it011_flagged: bool,
) -> (Vec<u8>, Vec<FixChange>, bool) {
    if !it011_flagged {
        return (raw.to_vec(), Vec::new(), false);
    }
    let mut changes = Vec::new();
    let mut slice = raw;
    if slice.starts_with(&[0xEF, 0xBB, 0xBF]) {
        slice = &slice[3..];
        changes.push(FixChange {
            file: rel.to_string(),
            line: 1,
            rule: LintRuleId::It011,
            fix_safety: FixSafety::Safe,
            before: "UTF-8 BOM (EF BB BF)".to_string(),
            after: "(removed)".to_string(),
            rationale: "Strip leading UTF-8 BOM losslessly.".to_string(),
        });
    }
    let Ok(text) = core::str::from_utf8(slice) else {
        return (slice.to_vec(), changes, false);
    };
    if !text.contains('\r') {
        return (slice.to_vec(), changes, false);
    }
    let first_line = text
        .bytes()
        .take_while(|b| *b != b'\r')
        .filter(|b| *b == b'\n')
        .count()
        + 1;
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let had_bare_cr = text.replace("\r\n", "").contains('\r');
    changes.push(FixChange {
        file: rel.to_string(),
        line: first_line,
        rule: LintRuleId::It011,
        fix_safety: FixSafety::Safe,
        before: "CRLF/CR line endings".to_string(),
        after: "LF (\\n) line endings".to_string(),
        rationale: "Normalize line endings to LF-only losslessly.".to_string(),
    });
    (normalized.into_bytes(), changes, had_bare_cr)
}

/// Dispatches non-CSS auto-repair edits for HTML, Rust, and JS/TS files.
#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_non_css_edits(
    kind: FileKind,
    rel: &str,
    text: &str,
    config: &LintConfig,
    detected: &BTreeMap<LintRuleId, BTreeSet<usize>>,
    legacy_map: &BTreeMap<String, String>,
    allow_unsafe: bool,
) -> Vec<TextEdit> {
    match kind {
        FileKind::Html => collect_html_edits(rel, text, config, detected, legacy_map, allow_unsafe),
        FileKind::Rust => collect_rust_edits(rel, text, config, detected, legacy_map),
        FileKind::Script => collect_script_edits(rel, text, config, detected, legacy_map),
        FileKind::Css | FileKind::CargoConfig | FileKind::Other => Vec::new(),
    }
}

fn collect_html_edits(
    rel: &str,
    text: &str,
    config: &LintConfig,
    detected: &BTreeMap<LintRuleId, BTreeSet<usize>>,
    legacy_map: &BTreeMap<String, String>,
    allow_unsafe: bool,
) -> Vec<TextEdit> {
    let mut edits = Vec::new();
    let lower = text.to_ascii_lowercase();
    let bytes = text.as_bytes();
    let (mut i, mut line) = (0usize, 1usize);
    while i < bytes.len() {
        if lower[i..].starts_with("<!--") {
            let end = lower[i + 4..]
                .find("-->")
                .map_or(bytes.len(), |p| i + 4 + p + 3);
            line += text[i..end].bytes().filter(|b| *b == b'\n').count();
            i = end;
            continue;
        }
        if bytes[i] == b'<' {
            let Some(gt_rel) = find_tag_end(&text[i..]) else {
                break;
            };
            let tag_end = i + gt_rel + 1;
            let tag_str = &text[i..tag_end];
            let tag_lower = &lower[i..tag_end];
            if tag_lower.starts_with("<style")
                && tag_lower
                    .as_bytes()
                    .get(6)
                    .is_some_and(|c| *c == b'>' || c.is_ascii_whitespace())
                && !tag_str.trim_end().ends_with("/>")
            {
                let body_line = line + tag_str.bytes().filter(|b| *b == b'\n').count();
                let body_end = lower[tag_end..]
                    .find("</style")
                    .map_or(bytes.len(), |p| tag_end + p);
                edits.extend(collect_css_edits(
                    rel,
                    &text[tag_end..body_end],
                    tag_end,
                    body_line,
                    config,
                    detected,
                    legacy_map,
                    allow_unsafe,
                ));
                line = body_line
                    + text[tag_end..body_end]
                        .bytes()
                        .filter(|b| *b == b'\n')
                        .count();
                i = body_end;
                continue;
            }
            if !tag_str.starts_with("</") {
                collect_tag_attr_edits(
                    rel, text, i, tag_end, line, config, detected, legacy_map, &mut edits,
                );
            }
            line += tag_str.bytes().filter(|b| *b == b'\n').count();
            i = tag_end;
            continue;
        }
        if bytes[i] == b'\n' {
            line += 1;
        }
        i += 1;
    }
    edits
}

/// Scans an HTML opening tag slice for legacy `IT016` attributes and `IT009` inline styles.
#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_tag_attr_edits(
    rel: &str,
    text: &str,
    tag_start: usize,
    tag_end: usize,
    tag_line: usize,
    config: &LintConfig,
    detected: &BTreeMap<LintRuleId, BTreeSet<usize>>,
    legacy_map: &BTreeMap<String, String>,
    edits: &mut Vec<TextEdit>,
) {
    let slice = &text[tag_start..tag_end];
    let mut line = tag_line;
    let bytes = slice.as_bytes();
    let mut i = 1usize;
    while i < bytes.len()
        && (bytes[i].is_ascii_alphanumeric() || matches!(bytes[i], b'-' | b'_' | b':'))
    {
        i += 1;
    }
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            if bytes[i] == b'\n' {
                line += 1;
            }
            i += 1;
        }
        if i >= bytes.len() || matches!(bytes[i], b'>' | b'/') {
            break;
        }
        let attr_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && !matches!(bytes[i], b'=' | b'>' | b'/')
        {
            i += 1;
        }
        let attr_name = &slice[attr_start..i];
        if detected
            .get(&LintRuleId::It016)
            .is_some_and(|l| l.contains(&line))
            && LEGACY_KEBAB.contains(&attr_name)
            && let Some((target, _, _)) = legacy_data_attr_target(attr_name)
        {
            edits.push(make_it016_edit(
                rel,
                line,
                tag_start + attr_start,
                attr_name,
                target,
            ));
        }
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            if bytes[i] == b'\n' {
                line += 1;
            }
            i += 1;
        }
        if bytes.get(i) != Some(&b'=') {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            if bytes[i] == b'\n' {
                line += 1;
            }
            i += 1;
        }
        if matches!(bytes.get(i), Some(b'"' | b'\'')) {
            let q = bytes[i];
            let vs = i + 1;
            let mut j = vs;
            while j < bytes.len() && bytes[j] != q {
                j += 1;
            }
            if attr_name.eq_ignore_ascii_case("style")
                && detected
                    .get(&LintRuleId::It009)
                    .is_some_and(|l| l.contains(&line))
            {
                collect_var_edits(
                    rel,
                    text,
                    tag_start + vs,
                    tag_start + j,
                    line,
                    0,
                    config,
                    legacy_map,
                    edits,
                );
            }
            line += slice[vs..j].bytes().filter(|b| *b == b'\n').count();
            i = (j + 1).min(bytes.len());
        }
    }
}

pub(crate) fn make_it016_edit(
    rel: &str,
    line: usize,
    start: usize,
    before: &str,
    after: &str,
) -> TextEdit {
    TextEdit {
        start,
        end: start + before.len(),
        replacement: after.to_string(),
        change: FixChange {
            file: rel.to_string(),
            line,
            rule: LintRuleId::It016,
            fix_safety: FixSafety::Safe,
            before: before.to_string(),
            after: after.to_string(),
            rationale: "Rename legacy theme attribute to canonical data-it-* equivalent."
                .to_string(),
        },
    }
}

pub(crate) fn find_tag_end(slice: &str) -> Option<usize> {
    let mut quote: Option<u8> = None;
    for (idx, b) in slice.bytes().enumerate() {
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
        } else if matches!(b, b'"' | b'\'') {
            quote = Some(b);
        } else if b == b'>' {
            return Some(idx);
        }
    }
    None
}
