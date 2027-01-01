//! Comment-aware HTML scanner and shared web data types.

use crate::scan::css::{CssDeclaration, CssDocument, parse_css_at_line, parse_inline_declarations};

pub use crate::scan::script::{ButtonCreateSite, ScriptScan, scan_script};

/// One HTML or JSX/template tag extracted by the web scanner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HtmlTag {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub inner_text: String,
    pub in_head: bool,
    pub line: usize,
    pub col: usize,
}

impl HtmlTag {
    /// Returns the attribute value matching `key` case-insensitively.
    #[must_use]
    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }
}

/// One text or string literal segment with 1-based position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebTextSpan {
    pub text: String,
    pub line: usize,
    pub col: usize,
}

/// Result of scanning an `.html` / `.htm` file.
#[derive(Debug, Clone, Default)]
pub struct HtmlScan {
    pub tags: Vec<HtmlTag>,
    pub inline_styles: Vec<CssDeclaration>,
    pub style_blocks: Vec<CssDocument>,
    pub texts: Vec<WebTextSpan>,
}

/// Scans an HTML document while ignoring `<!-- ... -->` comments.
#[must_use]
pub fn scan_html(source: &str) -> HtmlScan {
    let mut out = HtmlScan::default();
    let stripped = strip_html_comments(source);
    let bytes = stripped.as_bytes();
    let (mut i, mut line, mut col) = (0usize, 1usize, 1usize);
    let mut in_head = false;
    let mut in_raw_tag: Option<&'static str> = None;
    let mut raw_start_line = 1usize;
    let mut raw_buf = String::new();
    let mut text_buf = String::new();
    let mut text_start = (1usize, 1usize);
    let mut open_button_idx: Option<usize> = None;

    while i < bytes.len() {
        if let Some(end_tag) = in_raw_tag {
            if stripped[i..].to_ascii_lowercase().starts_with(end_tag) {
                if end_tag == "</style>" {
                    out.style_blocks
                        .push(parse_css_at_line(&raw_buf, raw_start_line));
                }
                raw_buf.clear();
                in_raw_tag = None;
                advance_str(&stripped[i..i + end_tag.len()], &mut line, &mut col);
                i += end_tag.len();
                continue;
            }
            let ch = stripped[i..].chars().next().unwrap_or(' ');
            raw_buf.push(ch);
            advance_char(ch, &mut line, &mut col);
            i += ch.len_utf8();
            continue;
        }

        if bytes[i] == b'<' {
            let flushed = flush_text(&mut text_buf, text_start, &mut out.texts);
            if let (Some(btn_idx), Some(seg)) = (open_button_idx, flushed) {
                let target = &mut out.tags[btn_idx].inner_text;
                if !target.is_empty() {
                    target.push(' ');
                }
                target.push_str(&seg);
            }
            if let Some((tag, consumed)) = parse_html_tag(&stripped[i..], line, col, in_head) {
                let is_self_close = stripped[i..i + consumed].trim_end().ends_with("/>");
                if tag.name == "head" {
                    in_head = true;
                } else if tag.name == "/head" {
                    in_head = false;
                } else if tag.name == "/button" {
                    open_button_idx = None;
                } else {
                    if let Some(style_val) = tag.attr("style") {
                        out.inline_styles
                            .extend(parse_inline_declarations(style_val, tag.line, tag.col));
                    }
                    if tag.name == "style" {
                        in_raw_tag = Some("</style>");
                        raw_start_line = line
                            + stripped[i..i + consumed]
                                .bytes()
                                .filter(|b| *b == b'\n')
                                .count();
                    } else if tag.name == "script" {
                        in_raw_tag = Some("</script>");
                    }
                    let is_open_button = tag.name == "button" && !is_self_close;
                    out.tags.push(tag);
                    if is_open_button {
                        open_button_idx = Some(out.tags.len() - 1);
                    }
                }
                advance_str(&stripped[i..i + consumed], &mut line, &mut col);
                i += consumed;
                continue;
            }
        }

        let ch = stripped[i..].chars().next().unwrap_or(' ');
        if text_buf.is_empty() && !ch.is_whitespace() {
            text_start = (line, col);
        }
        if !text_buf.is_empty() || !ch.is_whitespace() {
            text_buf.push(ch);
        }
        advance_char(ch, &mut line, &mut col);
        i += ch.len_utf8();
    }
    flush_text(&mut text_buf, text_start, &mut out.texts);
    out
}

fn strip_html_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 4..];
        let Some(end) = after.find("-->") else {
            after
                .chars()
                .filter(|c| *c == '\n')
                .for_each(|c| out.push(c));
            return out;
        };
        after[..end]
            .chars()
            .filter(|c| *c == '\n')
            .for_each(|c| out.push(c));
        rest = &after[end + 3..];
    }
    out.push_str(rest);
    out
}

fn parse_html_tag(slice: &str, line: usize, col: usize, in_head: bool) -> Option<(HtmlTag, usize)> {
    let close = slice.find('>')?;
    let body = slice[1..close].trim().trim_end_matches('/').trim();
    if body.is_empty() || body.starts_with('!') || body.starts_with('?') {
        return Some((
            HtmlTag {
                name: String::new(),
                attrs: Vec::new(),
                inner_text: String::new(),
                in_head,
                line,
                col,
            },
            close + 1,
        ));
    }
    let search_from = usize::from(body.starts_with('/'));
    let name_end = search_from
        + body[search_from..]
            .find(|c: char| c.is_whitespace() || c == '/')
            .unwrap_or(body.len() - search_from);
    let name = body[..name_end].to_ascii_lowercase();
    let attrs = parse_html_attrs(&body[name_end..]);
    Some((
        HtmlTag {
            name,
            attrs,
            inner_text: String::new(),
            in_head,
            line,
            col,
        },
        close + 1,
    ))
}

fn parse_html_attrs(input: &str) -> Vec<(String, String)> {
    let mut attrs = Vec::new();
    let mut rest = input.trim();
    while !rest.is_empty() {
        let end = rest
            .find(|c: char| c.is_whitespace() || c == '=')
            .unwrap_or(rest.len());
        let key = rest[..end].trim().to_ascii_lowercase();
        if key.is_empty() {
            break;
        }
        rest = rest[end..].trim_start();
        if let Some(after_eq) = rest.strip_prefix('=') {
            let after_eq = after_eq.trim_start();
            if let Some((val, tail)) = first_quoted_with_rest(after_eq) {
                attrs.push((key, val));
                rest = tail.trim_start();
            } else {
                let vend = after_eq.find(char::is_whitespace).unwrap_or(after_eq.len());
                attrs.push((key, after_eq[..vend].to_string()));
                rest = after_eq[vend..].trim_start();
            }
        } else {
            attrs.push((key, String::new()));
        }
    }
    attrs
}

pub(crate) fn first_quoted_string(s: &str) -> Option<String> {
    first_quoted_with_rest(s).map(|(val, _)| val)
}

pub(crate) fn first_quoted_with_rest(s: &str) -> Option<(String, &str)> {
    let mut chars = s.char_indices();
    let (_, q) = chars.next()?;
    if q != '"' && q != '\'' && q != '`' {
        return None;
    }
    let mut val = String::new();
    let mut escaped = false;
    for (idx, ch) in chars {
        if escaped {
            val.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == q {
            return Some((val, &s[idx + ch.len_utf8()..]));
        } else {
            val.push(ch);
        }
    }
    None
}

fn flush_text(
    buf: &mut String,
    start: (usize, usize),
    out: &mut Vec<WebTextSpan>,
) -> Option<String> {
    let trimmed = buf.trim();
    let res = if !trimmed.is_empty() {
        let text = trimmed.to_string();
        out.push(WebTextSpan {
            text: text.clone(),
            line: start.0,
            col: start.1,
        });
        Some(text)
    } else {
        None
    };
    buf.clear();
    res
}

pub(crate) fn advance_str(text: &str, line: &mut usize, col: &mut usize) {
    text.chars().for_each(|ch| advance_char(ch, line, col));
}

pub(crate) fn advance_char(ch: char, line: &mut usize, col: &mut usize) {
    if ch == '\n' {
        *line += 1;
        *col = 1;
    } else {
        *col += 1;
    }
}
