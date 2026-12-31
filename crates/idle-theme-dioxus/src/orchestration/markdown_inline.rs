//! Inline Markdown span parser and XSS-safe link sanitizer for [`super::ItMarkdownView`].

use crate::orchestration::markdown_parse::MdInline;

/// Sanitizes a Markdown link destination, rejecting scriptable or data URI schemes.
#[must_use]
pub fn sanitize_markdown_href(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
        return None;
    }
    if trimmed.starts_with('#') || trimmed.starts_with('/') || trimmed.starts_with('?') {
        return Some(trimmed.to_string());
    }
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    let lower = compact.to_ascii_lowercase();
    if lower.starts_with("javascript:")
        || lower.starts_with("vbscript:")
        || lower.starts_with("data:")
    {
        return None;
    }
    if let Some((scheme, _)) = lower.split_once(':') {
        let has_path_before_colon =
            scheme.contains('/') || scheme.contains('.') || scheme.contains('\\');
        if !has_path_before_colon {
            return matches!(scheme, "http" | "https" | "mailto").then(|| trimmed.to_string());
        }
    }
    Some(trimmed.to_string())
}

/// Parses inline Markdown spans (bold, italic, strikethrough, inline code, links, escapes).
#[must_use]
pub fn parse_markdown_inlines(input: &str) -> Vec<MdInline> {
    let mut out = Vec::new();
    let mut text = String::new();
    let mut i = 0usize;
    let bytes = input.as_bytes();

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_punctuation() {
            text.push(bytes[i + 1] as char);
            i += 2;
            continue;
        }
        if b == b'`'
            && let Some((code, next)) = try_parse_code_span(input, i)
        {
            flush_text(&mut text, &mut out);
            out.push(MdInline::Code(code));
            i = next;
            continue;
        }
        if b == b'['
            && let Some((node, next)) = try_parse_link(input, i)
        {
            flush_text(&mut text, &mut out);
            out.extend(node);
            i = next;
            continue;
        }
        if let Some((node, next)) = try_parse_delimited(input, i) {
            flush_text(&mut text, &mut out);
            out.push(node);
            i = next;
            continue;
        }
        if let Some(ch) = input[i..].chars().next() {
            text.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    flush_text(&mut text, &mut out);
    out
}

fn flush_text(buf: &mut String, out: &mut Vec<MdInline>) {
    if !buf.is_empty() {
        out.push(MdInline::Text(std::mem::take(buf)));
    }
}

fn try_parse_code_span(input: &str, start: usize) -> Option<(String, usize)> {
    let tick_len = input[start..].bytes().take_while(|&b| b == b'`').count();
    let content_start = start + tick_len;
    let mut i = content_start;
    let bytes = input.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'`' {
            let run = input[i..].bytes().take_while(|&b| b == b'`').count();
            if run == tick_len {
                let raw = &input[content_start..i];
                let cleaned = if raw.len() >= 2
                    && raw.starts_with(' ')
                    && raw.ends_with(' ')
                    && !raw.trim().is_empty()
                {
                    &raw[1..raw.len() - 1]
                } else {
                    raw
                };
                return Some((cleaned.to_string(), i + tick_len));
            }
            i += run;
        } else {
            i += 1;
        }
    }
    None
}

fn try_parse_link(input: &str, start: usize) -> Option<(Vec<MdInline>, usize)> {
    let label_end = find_matching_bracket(input, start)?;
    if input.as_bytes().get(label_end + 1) != Some(&b'(') {
        return None;
    }
    let href_end = find_matching_paren(input, label_end + 1)?;
    let label_inlines = parse_markdown_inlines(&input[start + 1..label_end]);
    let raw_href = &input[label_end + 2..href_end];
    if let Some(href) = sanitize_markdown_href(raw_href) {
        Some((
            vec![MdInline::Link {
                href,
                children: label_inlines,
            }],
            href_end + 1,
        ))
    } else {
        Some((label_inlines, href_end + 1))
    }
}

fn find_matching_bracket(input: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut escaped = false;
    for (offset, ch) in input[open..].char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + offset);
                }
            }
            _ => {}
        }
    }
    None
}

fn find_matching_paren(input: &str, open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (offset, ch) in input[open..].char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(open + offset);
                }
            }
            _ => {}
        }
    }
    None
}

fn try_parse_delimited(input: &str, start: usize) -> Option<(MdInline, usize)> {
    let rest = &input[start..];
    for delim in ["**", "__", "~~", "*", "_"] {
        if !rest.starts_with(delim) {
            continue;
        }
        if delim.starts_with('_')
            && start > 0
            && input[..start]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric)
        {
            continue;
        }
        let body_start = start + delim.len();
        let search = &input[body_start..];
        let Some(rel_end) = find_closing_delim(search, delim, body_start, input) else {
            continue;
        };
        if rel_end == 0 {
            continue;
        }
        let inner = parse_markdown_inlines(&input[body_start..body_start + rel_end]);
        let node = match delim {
            "**" | "__" => MdInline::Strong(inner),
            "~~" => MdInline::Strike(inner),
            _ => MdInline::Em(inner),
        };
        return Some((node, body_start + rel_end + delim.len()));
    }
    None
}

fn find_closing_delim(search: &str, delim: &str, body_start: usize, full: &str) -> Option<usize> {
    let mut offset = 0usize;
    while let Some(pos) = search[offset..].find(delim) {
        let abs = offset + pos;
        let full_end = body_start + abs + delim.len();
        let is_underscore_word = delim.starts_with('_')
            && full[full_end..]
                .chars()
                .next()
                .is_some_and(char::is_alphanumeric);
        let single_match_is_double =
            delim.len() == 1 && full[body_start + abs..].starts_with(&format!("{delim}{delim}"));
        if !is_underscore_word && !single_match_is_double {
            return Some(abs);
        }
        offset = abs + delim.len();
    }
    None
}
