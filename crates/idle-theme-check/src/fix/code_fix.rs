//! Rust/RSX and JS/TS auto-repair edit collectors for `IT009` and `IT016`.

use std::collections::{BTreeMap, BTreeSet};

use crate::config::LintConfig;
use crate::fix::css_fix_rules::{TextEdit, collect_var_edits};
use crate::fix::mappings::legacy_data_attr_target;
use crate::fix::text_fix::{LEGACY_KEBAB, collect_tag_attr_edits, find_tag_end, make_it016_edit};
use crate::model::LintRuleId;

const LEGACY_SNAKE: &[&str] = &["data_glass", "data_glow", "data_corners", "data_density"];
const LEGACY_KEYS: &[&str] = &["glass", "glow", "corners", "density"];
const ATTR_METHODS: &[&str] = &[
    "setAttribute",
    "removeAttribute",
    "getAttribute",
    "hasAttribute",
];

pub(crate) fn collect_rust_edits(
    rel: &str,
    text: &str,
    config: &LintConfig,
    detected: &BTreeMap<LintRuleId, BTreeSet<usize>>,
    legacy_map: &BTreeMap<String, String>,
) -> Vec<TextEdit> {
    let mut edits = Vec::new();
    let it016 = detected.get(&LintRuleId::It016);
    let it009 = detected.get(&LintRuleId::It009);
    if it016.is_none() && it009.is_none() {
        return edits;
    }
    let bytes = text.as_bytes();
    let (mut i, mut line) = (0usize, 1usize);
    while i < bytes.len() {
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/') {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
            i = skip_block_comment(bytes, i + 2, &mut line);
            continue;
        }
        if let Some((start, content_end, end, start_line)) = match_rust_raw_str(bytes, i, &mut line)
        {
            if it009.is_some_and(|l| l.contains(&start_line)) {
                collect_var_edits(
                    rel,
                    text,
                    start,
                    content_end,
                    start_line,
                    0,
                    config,
                    legacy_map,
                    &mut edits,
                );
            }
            i = end;
            continue;
        }
        if bytes[i] == b'"' {
            let start = i + 1;
            let start_line = line;
            let end = skip_str_lit(bytes, i, b'"', &mut line);
            let content_end = end.saturating_sub(1).max(start);
            let inner = &text[start..content_end];
            if it016.is_some_and(|l| l.contains(&start_line))
                && LEGACY_KEBAB.contains(&inner)
                && text[end..].trim_start().starts_with(':')
                && let Some((target, _, _)) = legacy_data_attr_target(inner)
            {
                edits.push(make_it016_edit(rel, start_line, start, inner, target));
            } else if it009.is_some_and(|l| l.contains(&start_line)) {
                collect_var_edits(
                    rel,
                    text,
                    start,
                    content_end,
                    start_line,
                    0,
                    config,
                    legacy_map,
                    &mut edits,
                );
            }
            i = end;
            continue;
        }
        if it016.is_some_and(|l| l.contains(&line))
            && bytes[i] == b'd'
            && (i == 0 || !is_ident_byte(bytes[i - 1]))
            && let Some(matched) = LEGACY_SNAKE.iter().find(|k| text[i..].starts_with(**k))
            && text[i + matched.len()..].trim_start().starts_with(':')
            && let Some((_, snake, _)) = legacy_data_attr_target(matched)
        {
            edits.push(make_it016_edit(rel, line, i, matched, snake));
            i += matched.len();
            continue;
        }
        if bytes[i] == b'\n' {
            line += 1;
        }
        i += 1;
    }
    edits
}

pub(crate) fn collect_script_edits(
    rel: &str,
    text: &str,
    config: &LintConfig,
    detected: &BTreeMap<LintRuleId, BTreeSet<usize>>,
    legacy_map: &BTreeMap<String, String>,
) -> Vec<TextEdit> {
    let mut edits = Vec::new();
    let it016 = detected.get(&LintRuleId::It016);
    let it009 = detected.get(&LintRuleId::It009);
    if it016.is_none() && it009.is_none() {
        return edits;
    }
    let bytes = text.as_bytes();
    let (mut i, mut line) = (0usize, 1usize);
    while i < bytes.len() {
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/') {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
            i = skip_block_comment(bytes, i + 2, &mut line);
            continue;
        }
        if it016.is_some_and(|l| l.contains(&line)) {
            if let Some(m) = match_attr_method_call(text, i) {
                edits.push(make_it016_edit(rel, line, m.0, m.1, m.2));
                i = m.0 + m.1.len() + 1;
                continue;
            }
            if let Some(m) = match_dataset_prop(text, i) {
                edits.push(make_it016_edit(rel, line, m.0, m.1, m.2));
                i = m.0 + m.1.len();
                continue;
            }
        }
        if matches!(bytes[i], b'"' | b'\'' | b'`') {
            let quote = bytes[i];
            let start = i + 1;
            let start_line = line;
            let end = skip_str_lit(bytes, i, quote, &mut line);
            let content_end = end.saturating_sub(1).max(start);
            if it009.is_some_and(|l| l.contains(&start_line)) {
                collect_var_edits(
                    rel,
                    text,
                    start,
                    content_end,
                    start_line,
                    0,
                    config,
                    legacy_map,
                    &mut edits,
                );
            }
            if quote == b'`' && it016.is_some() {
                collect_template_tag_it016(
                    rel,
                    text,
                    start,
                    content_end,
                    start_line,
                    config,
                    detected,
                    legacy_map,
                    &mut edits,
                );
            }
            i = end;
            continue;
        }
        if bytes[i] == b'\n' {
            line += 1;
        }
        i += 1;
    }
    edits
}

#[allow(clippy::too_many_arguments)]
fn collect_template_tag_it016(
    rel: &str,
    text: &str,
    start: usize,
    end: usize,
    start_line: usize,
    config: &LintConfig,
    detected: &BTreeMap<LintRuleId, BTreeSet<usize>>,
    legacy_map: &BTreeMap<String, String>,
    edits: &mut Vec<TextEdit>,
) {
    let mut i = start;
    let mut line = start_line;
    let bytes = text.as_bytes();
    while i < end {
        if bytes[i] == b'<'
            && bytes.get(i + 1).is_some_and(|c| c.is_ascii_alphabetic())
            && let Some(gt_rel) = find_tag_end(&text[i..end])
        {
            let tag_end = i + gt_rel + 1;
            collect_tag_attr_edits(
                rel, text, i, tag_end, line, config, detected, legacy_map, edits,
            );
            line += text[i..tag_end].bytes().filter(|b| *b == b'\n').count();
            i = tag_end;
            continue;
        }
        if bytes[i] == b'\n' {
            line += 1;
        }
        i += 1;
    }
}

fn match_rust_raw_str(
    bytes: &[u8],
    i: usize,
    line: &mut usize,
) -> Option<(usize, usize, usize, usize)> {
    if bytes[i] != b'r' || (i > 0 && is_ident_byte(bytes[i - 1])) {
        return None;
    }
    let mut j = i + 1;
    while j < bytes.len() && bytes[j] == b'#' {
        j += 1;
    }
    if bytes.get(j) != Some(&b'"') {
        return None;
    }
    let hashes = j - (i + 1);
    let content_start = j + 1;
    let start_line = *line;
    let mut k = content_start;
    while k < bytes.len() {
        if bytes[k] == b'\n' {
            *line += 1;
        }
        if bytes[k] == b'"'
            && k + hashes < bytes.len()
            && bytes[k + 1..k + 1 + hashes].iter().all(|b| *b == b'#')
        {
            return Some((content_start, k, k + 1 + hashes, start_line));
        }
        k += 1;
    }
    Some((content_start, bytes.len(), bytes.len(), start_line))
}

fn match_attr_method_call(text: &str, i: usize) -> Option<(usize, &'static str, &'static str)> {
    let method = ATTR_METHODS.iter().find(|m| text[i..].starts_with(**m))?;
    let trimmed = text[i + method.len()..].trim_start();
    let open = trimmed.strip_prefix('(')?.trim_start();
    let quote = open.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    let rest = &open[1..];
    let attr = LEGACY_KEBAB
        .iter()
        .find(|a| rest.starts_with(**a) && rest.as_bytes().get(a.len()) == Some(&(quote as u8)))?;
    let (target, _, _) = legacy_data_attr_target(attr)?;
    Some((text.len() - rest.len(), attr, target))
}

fn match_dataset_prop(text: &str, i: usize) -> Option<(usize, &'static str, &'static str)> {
    let rest = text[i..].strip_prefix(".dataset.")?;
    let key = LEGACY_KEYS.iter().find(|k| {
        rest.starts_with(**k)
            && !rest
                .as_bytes()
                .get(k.len())
                .is_some_and(|b| is_ident_byte(*b))
    })?;
    let (_, _, dataset_target) = legacy_data_attr_target(key)?;
    Some((i + ".dataset.".len(), key, dataset_target))
}

fn skip_block_comment(bytes: &[u8], mut i: usize, line: &mut usize) -> usize {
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

fn skip_str_lit(bytes: &[u8], start: usize, quote: u8, line: &mut usize) -> usize {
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

const fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
