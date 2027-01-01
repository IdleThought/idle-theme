//! Byte-span CSS scanner dispatching auto-repair edits for `IT009`, `IT016`, `IT018`, `IT019`, `IT002`, and `IT021`.

use std::collections::{BTreeMap, BTreeSet};

use crate::config::LintConfig;
use crate::fix::css_fix_rules::{
    SelSpan, TextEdit, collect_it002_edits, collect_it021_edits, collect_selector_it016,
    collect_var_edits, find_decl_colon, skip_comment, skip_quoted, split_selector_spans,
};
use crate::fix::mappings::{logical_property_name, logical_text_align};
use crate::fix::types::{FixChange, FixSafety};
use crate::model::LintRuleId;

enum Frame {
    Style { selectors: Vec<SelSpan> },
    AtRule { name: String },
}

/// Collects deterministic CSS edits starting at `(base_offset, base_line)` inside a source file.
#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_css_edits(
    rel: &str,
    css_text: &str,
    base_offset: usize,
    base_line: usize,
    config: &LintConfig,
    detected: &BTreeMap<LintRuleId, BTreeSet<usize>>,
    legacy_map: &BTreeMap<String, String>,
    allow_unsafe: bool,
) -> Vec<TextEdit> {
    let mut edits = Vec::new();
    let mut patched_it021: BTreeSet<usize> = BTreeSet::new();
    let mut stack: Vec<Frame> = Vec::new();
    let bytes = css_text.as_bytes();
    let (mut i, mut line, mut seg_start, mut seg_line, mut saw_non_ws) =
        (0usize, base_line, 0usize, base_line, false);

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            i = skip_comment(bytes, i + 2, &mut line);
            continue;
        }
        if b == b'"' || b == b'\'' {
            if !saw_non_ws {
                seg_start = i;
                seg_line = line;
                saw_non_ws = true;
            }
            i = skip_quoted(bytes, i, b, &mut line);
            continue;
        }
        if b == b'{' {
            push_open_block(
                rel,
                css_text,
                seg_start,
                i,
                seg_line,
                detected,
                base_offset,
                &mut stack,
                &mut edits,
            );
            i += 1;
            seg_start = i;
            seg_line = line;
            saw_non_ws = false;
            continue;
        }
        if b == b'}' || b == b';' {
            if saw_non_ws {
                handle_decl(
                    rel,
                    css_text,
                    seg_start,
                    i,
                    seg_line,
                    &stack,
                    base_offset,
                    config,
                    detected,
                    legacy_map,
                    allow_unsafe,
                    &mut patched_it021,
                    &mut edits,
                );
            }
            if b == b'}' {
                stack.pop();
            }
            i += 1;
            seg_start = i;
            seg_line = line;
            saw_non_ws = false;
            continue;
        }
        if !b.is_ascii_whitespace() && !saw_non_ws {
            seg_start = i;
            seg_line = line;
            saw_non_ws = true;
        }
        if b == b'\n' {
            line += 1;
        }
        i += 1;
    }
    if saw_non_ws {
        handle_decl(
            rel,
            css_text,
            seg_start,
            bytes.len(),
            seg_line,
            &stack,
            base_offset,
            config,
            detected,
            legacy_map,
            allow_unsafe,
            &mut patched_it021,
            &mut edits,
        );
    }
    edits
}

#[allow(clippy::too_many_arguments)]
fn push_open_block(
    rel: &str,
    css_text: &str,
    seg_start: usize,
    brace_idx: usize,
    seg_line: usize,
    detected: &BTreeMap<LintRuleId, BTreeSet<usize>>,
    base_offset: usize,
    stack: &mut Vec<Frame>,
    edits: &mut Vec<TextEdit>,
) {
    let header = &css_text[seg_start..brace_idx];
    let h_trim = header.trim();
    let h_lead = header.len() - header.trim_start().len();
    let h_start = seg_start + h_lead;
    if let Some(rest) = h_trim.strip_prefix('@') {
        let name = rest
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        stack.push(Frame::AtRule { name });
        return;
    }
    let sels = split_selector_spans(css_text, h_start, h_start + h_trim.len(), seg_line);
    collect_selector_it016(rel, &sels, detected, base_offset, edits);
    stack.push(Frame::Style { selectors: sels });
}

#[allow(clippy::too_many_arguments)]
fn handle_decl(
    rel: &str,
    css: &str,
    seg_start: usize,
    seg_end: usize,
    decl_line: usize,
    stack: &[Frame],
    base_offset: usize,
    config: &LintConfig,
    detected: &BTreeMap<LintRuleId, BTreeSet<usize>>,
    legacy_map: &BTreeMap<String, String>,
    allow_unsafe: bool,
    patched_it021: &mut BTreeSet<usize>,
    edits: &mut Vec<TextEdit>,
) {
    let mut selectors: &[SelSpan] = &[];
    for frame in stack {
        match frame {
            Frame::AtRule { name } if name == "keyframes" => return,
            Frame::Style { selectors: sels } => selectors = sels,
            Frame::AtRule { .. } => {}
        }
    }
    let raw = &css[seg_start..seg_end];
    if raw.trim_start().starts_with('@') {
        return;
    }
    let Some(colon_rel) = find_decl_colon(raw) else {
        return;
    };
    let prop_slice = &raw[..colon_rel];
    let prop_lead = prop_slice.len() - prop_slice.trim_start().len();
    let prop_trim = prop_slice.trim();
    if prop_trim.is_empty() {
        return;
    }
    let prop_start = seg_start + prop_lead;
    let prop_end = prop_start + prop_trim.len();
    let prop_lower = prop_trim.to_ascii_lowercase();
    let val_slice = &raw[colon_rel + 1..];
    let val_lead = val_slice.len() - val_slice.trim_start().len();
    let val_trim = val_slice.trim();
    let val_start = seg_start + colon_rel + 1 + val_lead;
    let val_end = val_start + val_trim.len();
    let has_line = |rule: LintRuleId| {
        detected
            .get(&rule)
            .is_some_and(|lines| lines.contains(&decl_line))
    };

    if has_line(LintRuleId::It009) {
        collect_var_edits(
            rel,
            css,
            val_start,
            val_end,
            decl_line,
            base_offset,
            config,
            legacy_map,
            edits,
        );
    }
    if has_line(LintRuleId::It018) && is_focus_outline_strip(selectors, &prop_lower, val_trim) {
        let after = "outline: 2px solid transparent".to_string();
        edits.push(TextEdit {
            start: base_offset + prop_start,
            end: base_offset + val_end,
            replacement: after.clone(),
            change: FixChange {
                file: rel.to_string(),
                line: decl_line,
                rule: LintRuleId::It018,
                fix_safety: FixSafety::Safe,
                before: css[prop_start..val_end].to_string(),
                after,
                rationale: "Preserve forced-colors focus outlines.".to_string(),
            },
        });
    }
    if has_line(LintRuleId::It019) {
        collect_it019_edit(
            rel,
            &prop_lower,
            prop_trim,
            val_trim,
            prop_start,
            prop_end,
            val_start,
            val_end,
            decl_line,
            base_offset,
            edits,
        );
    }
    if allow_unsafe && has_line(LintRuleId::It002) && !config.is_layout_allowed(rel) {
        collect_it002_edits(
            rel,
            &prop_lower,
            css,
            val_start,
            val_end,
            decl_line,
            base_offset,
            edits,
        );
    }
    if allow_unsafe && has_line(LintRuleId::It021) && prop_lower == "box-shadow" {
        collect_it021_edits(rel, selectors, decl_line, base_offset, patched_it021, edits);
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_it019_edit(
    rel: &str,
    prop_lower: &str,
    prop_trim: &str,
    val_trim: &str,
    prop_start: usize,
    prop_end: usize,
    val_start: usize,
    val_end: usize,
    line: usize,
    base_offset: usize,
    edits: &mut Vec<TextEdit>,
) {
    if let Some(logical) = logical_property_name(prop_lower) {
        edits.push(TextEdit {
            start: base_offset + prop_start,
            end: base_offset + prop_end,
            replacement: logical.to_string(),
            change: FixChange {
                file: rel.to_string(),
                line,
                rule: LintRuleId::It019,
                fix_safety: FixSafety::Safe,
                before: prop_trim.to_string(),
                after: logical.to_string(),
                rationale: "Use CSS logical property for RTL compliance.".to_string(),
            },
        });
    } else if prop_lower == "text-align"
        && let Some(logical_val) = logical_text_align(val_trim)
    {
        edits.push(TextEdit {
            start: base_offset + val_start,
            end: base_offset + val_end,
            replacement: logical_val.to_string(),
            change: FixChange {
                file: rel.to_string(),
                line,
                rule: LintRuleId::It019,
                fix_safety: FixSafety::Safe,
                before: val_trim.to_string(),
                after: logical_val.to_string(),
                rationale: "Use logical text alignment for RTL compliance.".to_string(),
            },
        });
    }
}

fn is_focus_outline_strip(selectors: &[SelSpan], prop: &str, val: &str) -> bool {
    let focus = selectors
        .iter()
        .any(|s| s.text.contains(":focus-visible") || s.text.contains(":focus"));
    if !focus {
        return false;
    }
    let lower = val.trim().to_ascii_lowercase();
    (prop == "outline" && matches!(lower.as_str(), "none" | "0" | "0px"))
        || (prop == "outline-width" && matches!(lower.as_str(), "0" | "0px"))
}
