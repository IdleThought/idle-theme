//! Shared CSS auto-repair edit types and rule-specific span collectors.

use std::collections::{BTreeMap, BTreeSet};

use crate::config::LintConfig;
use crate::fix::mappings::{legacy_data_attr_target, suggest_dimension_token};
use crate::fix::types::{FixChange, FixSafety};
use crate::model::LintRuleId;
use crate::rules::ui_standards::{INTERACTIVE_STATES, SHADOW_EXEMPT_SUBSTRINGS};

/// One byte-range replacement edit within a UTF-8 file buffer.
#[derive(Debug, Clone)]
pub(crate) struct TextEdit {
    pub start: usize,
    pub end: usize,
    pub replacement: String,
    pub change: FixChange,
}

#[derive(Debug, Clone)]
pub(crate) struct SelSpan {
    pub start: usize,
    pub end: usize,
    pub text: String,
    pub line: usize,
}

pub(crate) fn collect_selector_it016(
    rel: &str,
    selectors: &[SelSpan],
    detected: &BTreeMap<LintRuleId, BTreeSet<usize>>,
    base_offset: usize,
    edits: &mut Vec<TextEdit>,
) {
    let Some(lines) = detected.get(&LintRuleId::It016) else {
        return;
    };
    for sel in selectors {
        if !lines.contains(&sel.line) {
            continue;
        }
        let s = sel.text.as_str();
        let mut pos = 0usize;
        while let Some(open_rel) = s[pos..].find('[') {
            let open = pos + open_rel;
            let after_open = &s[open + 1..];
            let ws = after_open.len() - after_open.trim_start().len();
            let attr_pos = open + 1 + ws;
            let tail = &s[attr_pos..];
            if let Some(matched) = ["data-glass", "data-glow", "data-corners", "data-density"]
                .iter()
                .find(|attr| {
                    tail.strip_prefix(**attr).is_some_and(|rest| {
                        rest.chars().next().is_some_and(|c| {
                            matches!(c, ']' | '=' | '~' | '|' | '^' | '$' | '*')
                                || c.is_whitespace()
                        })
                    })
                })
                && let Some((target, _, _)) = legacy_data_attr_target(matched)
            {
                let abs_start = base_offset + sel.start + attr_pos;
                edits.push(TextEdit {
                    start: abs_start,
                    end: abs_start + matched.len(),
                    replacement: target.to_string(),
                    change: FixChange {
                        file: rel.to_string(),
                        line: sel.line,
                        rule: LintRuleId::It016,
                        fix_safety: FixSafety::Safe,
                        before: (*matched).to_string(),
                        after: target.to_string(),
                        rationale: "Rename legacy data-* attribute selector to data-it-*."
                            .to_string(),
                    },
                });
                pos = attr_pos + matched.len();
                continue;
            }
            pos = open + 1;
        }
    }
}

pub(crate) fn collect_it021_edits(
    rel: &str,
    selectors: &[SelSpan],
    decl_line: usize,
    base_offset: usize,
    patched: &mut BTreeSet<usize>,
    edits: &mut Vec<TextEdit>,
) {
    for sel in selectors {
        let s = sel.text.as_str();
        if s.contains(":focus-visible")
            || s.contains(":not(:focus-visible)")
            || s.contains("::")
            || !INTERACTIVE_STATES.iter().any(|st| s.contains(st))
            || SHADOW_EXEMPT_SUBSTRINGS.iter().any(|ex| s.contains(ex))
        {
            continue;
        }
        let ins = base_offset + sel.end;
        if !patched.insert(ins) {
            continue;
        }
        let after = format!("{s}:not(:focus-visible)");
        edits.push(TextEdit {
            start: ins,
            end: ins,
            replacement: ":not(:focus-visible)".to_string(),
            change: FixChange {
                file: rel.to_string(),
                line: decl_line,
                rule: LintRuleId::It021,
                fix_safety: FixSafety::Unsafe,
                before: s.to_string(),
                after,
                rationale: "Guard interactive box-shadow selector with :not(:focus-visible)."
                    .to_string(),
            },
        });
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_var_edits(
    rel: &str,
    text: &str,
    start: usize,
    end: usize,
    line: usize,
    base_offset: usize,
    config: &LintConfig,
    legacy_map: &BTreeMap<String, String>,
    edits: &mut Vec<TextEdit>,
) {
    let slice = &text[start..end];
    let mut pos = 0usize;
    while let Some(rel_idx) = slice[pos..].find("var(") {
        let idx = pos + rel_idx;
        let prev_ok = idx == 0
            || !slice[..idx]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        let after_paren = idx + 4;
        if prev_ok {
            let trimmed = slice[after_paren..].trim_start();
            let ws = slice[after_paren..].len() - trimmed.len();
            let name_start = after_paren + ws;
            let name_len = trimmed
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_')
                .count();
            let name = &slice[name_start..name_start + name_len];
            if !config.is_var_allowed(name)
                && let Some(target) = legacy_map.get(name)
            {
                let abs = base_offset + start + name_start;
                edits.push(TextEdit {
                    start: abs,
                    end: abs + name_len,
                    replacement: target.clone(),
                    change: FixChange {
                        file: rel.to_string(),
                        line,
                        rule: LintRuleId::It009,
                        fix_safety: FixSafety::Safe,
                        before: format!("var({name})"),
                        after: format!("var({target})"),
                        rationale: "Replace legacy alias with canonical --it-* variable."
                            .to_string(),
                    },
                });
            }
        }
        pos = after_paren;
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_it002_edits(
    rel: &str,
    prop: &str,
    css: &str,
    val_start: usize,
    val_end: usize,
    line: usize,
    base_offset: usize,
    edits: &mut Vec<TextEdit>,
) {
    let val = &css[val_start..val_end];
    let bytes = val.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if val[i..].starts_with("var(") || val[i..].starts_with("calc(") {
            let is_var = val[i..].starts_with("var(");
            let inner_start = i + if is_var { 4 } else { 5 };
            let end_fn = skip_parens(bytes, inner_start);
            let inner = &val[inner_start..end_fn.saturating_sub(1)];
            if is_var || inner.contains("var(--") {
                i = end_fn;
                continue;
            }
        }
        let tok_start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'!' {
            i += 1;
        }
        let tok = &val[tok_start..i];
        let lower = tok.to_ascii_lowercase();
        let allowed = matches!(
            lower.as_str(),
            "0" | "0px" | "0rem" | "1px" | "999px" | "50%" | "100%"
        );
        if !allowed && let Some(repl) = suggest_dimension_token(prop, tok) {
            let abs = base_offset + val_start + tok_start;
            edits.push(TextEdit {
                start: abs,
                end: abs + tok.len(),
                replacement: repl.clone(),
                change: FixChange {
                    file: rel.to_string(),
                    line,
                    rule: LintRuleId::It002,
                    fix_safety: FixSafety::Unsafe,
                    before: tok.to_string(),
                    after: repl,
                    rationale: "Map raw dimension literal to nearest canonical --it-* token."
                        .to_string(),
                },
            });
        }
        if i < bytes.len() && bytes[i] == b'!' {
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
        }
    }
}

fn skip_parens(bytes: &[u8], mut i: usize) -> usize {
    let mut depth = 1usize;
    while i < bytes.len() && depth > 0 {
        if bytes[i] == b'(' {
            depth += 1;
        } else if bytes[i] == b')' {
            depth -= 1;
        }
        i += 1;
    }
    i
}

pub(crate) fn split_selector_spans(
    css: &str,
    start: usize,
    end: usize,
    line: usize,
) -> Vec<SelSpan> {
    let mut out = Vec::new();
    let (mut paren, mut bracket) = (0usize, 0usize);
    let mut quote: Option<u8> = None;
    let mut escaped = false;
    let (mut cur_start, mut cur_line, mut item_line, mut seen_char) = (start, line, line, false);
    for (idx, &b) in css.as_bytes().iter().enumerate().take(end).skip(start) {
        if b == b'\n' {
            cur_line += 1;
        }
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == q {
                quote = None;
            }
            continue;
        }
        if !seen_char && !b.is_ascii_whitespace() {
            item_line = cur_line;
            seen_char = true;
        }
        match b {
            b'"' | b'\'' => quote = Some(b),
            b'(' => paren += 1,
            b')' => paren = paren.saturating_sub(1),
            b'[' => bracket += 1,
            b']' => bracket = bracket.saturating_sub(1),
            b',' if paren == 0 && bracket == 0 => {
                push_sel_span(css, cur_start, idx, item_line, &mut out);
                cur_start = idx + 1;
                seen_char = false;
            }
            _ => {}
        }
    }
    push_sel_span(css, cur_start, end, item_line, &mut out);
    out
}

fn push_sel_span(css: &str, start: usize, end: usize, line: usize, out: &mut Vec<SelSpan>) {
    let raw = &css[start..end];
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return;
    }
    let lead = raw.len() - raw.trim_start().len();
    out.push(SelSpan {
        start: start + lead,
        end: start + lead + trimmed.len(),
        text: trimmed.to_string(),
        line,
    });
}

pub(crate) fn find_decl_colon(raw: &str) -> Option<usize> {
    let mut paren = 0usize;
    let mut quote: Option<u8> = None;
    let mut escaped = false;
    for (idx, b) in raw.bytes().enumerate() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == q {
                quote = None;
            }
            continue;
        }
        match b {
            b'"' | b'\'' => quote = Some(b),
            b'(' => paren += 1,
            b')' => paren = paren.saturating_sub(1),
            b':' if paren == 0 => return Some(idx),
            _ => {}
        }
    }
    None
}

pub(crate) fn skip_comment(bytes: &[u8], mut i: usize, line: &mut usize) -> usize {
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            *line += 1;
        }
        if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
            return i + 2;
        }
        i += 1;
    }
    bytes.len()
}

pub(crate) fn skip_quoted(bytes: &[u8], start: usize, quote: u8, line: &mut usize) -> usize {
    let mut i = start + 1;
    let mut escaped = false;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            *line += 1;
        }
        if escaped {
            escaped = false;
        } else if bytes[i] == b'\\' {
            escaped = true;
        } else if bytes[i] == quote {
            return i + 1;
        }
        i += 1;
    }
    bytes.len()
}
