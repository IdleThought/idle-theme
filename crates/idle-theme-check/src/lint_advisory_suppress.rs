//! Inline `idle-theme-allow: IT01X` suppression and comment-stripping helpers.

use std::path::Path;

use crate::model::{LintRuleId, Severity, Violation};
use crate::rules::RuleContext;

#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_adv(
    ctx: &RuleContext<'_>,
    out: &mut Vec<Violation>,
    lines: &[&str],
    rule: LintRuleId,
    rel: &str,
    line: usize,
    col: usize,
    message: &str,
    snippet: Option<String>,
) {
    if !is_suppressed(lines, line, rule, false) {
        ctx.emit(
            out,
            rule,
            Severity::Warning,
            rel,
            line,
            col,
            message.to_string(),
            snippet,
        );
    }
}

/// Checks targeted `idle-theme-allow: IT01X` comments on `line`, `line - 1`, or file header.
pub(crate) fn is_suppressed(
    lines: &[&str],
    line: usize,
    rule: LintRuleId,
    allow_header: bool,
) -> bool {
    let check = |ln: usize| ln >= 1 && lines.get(ln - 1).is_some_and(|l| line_allows_rule(l, rule));
    if check(line) || (line > 1 && check(line - 1)) {
        return true;
    }
    allow_header && (1..=3).any(check)
}

fn line_allows_rule(line: &str, rule: LintRuleId) -> bool {
    extract_line_comments(line)
        .into_iter()
        .any(|comment| comment_allows_rule(comment, rule))
}

fn comment_allows_rule(comment: &str, rule: LintRuleId) -> bool {
    let lower = comment.to_ascii_lowercase();
    let Some(pos) = lower.find("idle-theme-allow:") else {
        return false;
    };
    let mut rest = comment[pos + "idle-theme-allow:".len()..].trim_start();
    while !rest.is_empty() {
        let end = rest
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(rest.len());
        let tok = &rest[..end];
        let b = tok.as_bytes();
        let is_rule_code = b.len() == 5
            && b[0].eq_ignore_ascii_case(&b'I')
            && b[1].eq_ignore_ascii_case(&b'T')
            && b[2..].iter().all(u8::is_ascii_digit);
        if is_rule_code {
            if tok.eq_ignore_ascii_case(rule.as_str()) {
                return true;
            }
            rest = rest[end..].trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        } else {
            break;
        }
    }
    false
}

fn extract_line_comments(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0usize;
    let mut quote: Option<u8> = None;
    let mut escaped = false;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        if matches!(b, b'"' | b'\'' | b'`') {
            quote = Some(b);
            i += 1;
            continue;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            out.push(&line[i + 2..]);
            break;
        }
        if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
            let end = line[i + 2..].find("*/").map_or(line.len(), |p| i + 2 + p);
            out.push(&line[i + 2..end]);
            i = (end + 2).min(line.len());
            continue;
        }
        if bytes[i..].starts_with(b"<!--") {
            let end = line[i + 4..].find("-->").map_or(line.len(), |p| i + 4 + p);
            out.push(&line[i + 4..end]);
            i = (end + 3).min(line.len());
            continue;
        }
        i += 1;
    }
    out
}

pub(crate) fn extract_quoted_tokens(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = line.chars();
    while let Some(ch) = chars.next() {
        if matches!(ch, '"' | '\'' | '`') {
            let mut val = String::new();
            for inner in chars.by_ref() {
                if inner == ch {
                    break;
                }
                val.push(inner);
            }
            out.extend(val.split_whitespace().map(str::to_string));
        }
    }
    out
}

pub(crate) fn is_topbar_stem(rel: &str) -> bool {
    Path::new(rel)
        .file_stem()
        .and_then(|s| s.to_str())
        .is_some_and(|s| matches!(s.to_ascii_lowercase().as_str(), "topbar" | "top_bar"))
}

pub(crate) fn has_word(haystack: &str, word: &str) -> bool {
    let mut rest = haystack;
    while let Some(pos) = rest.find(word) {
        let before_ok = rest[..pos]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_');
        let after_ok = rest[pos + word.len()..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_');
        if before_ok && after_ok {
            return true;
        }
        rest = &rest[pos + word.len()..];
    }
    false
}

pub(crate) fn strip_code_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    let mut quote: Option<char> = None;
    let mut escaped = false;
    while let Some(ch) = chars.next() {
        if let Some(q) = quote {
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        if matches!(ch, '"' | '\'' | '`') {
            quote = Some(ch);
            out.push(ch);
        } else if ch == '/' && chars.peek() == Some(&'/') {
            chars.next();
            for c in chars.by_ref() {
                if c == '\n' {
                    out.push('\n');
                    break;
                }
            }
        } else if ch == '/' && chars.peek() == Some(&'*') {
            chars.next();
            while let Some(c) = chars.next() {
                if c == '\n' {
                    out.push('\n');
                } else if c == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    break;
                }
            }
        } else {
            out.push(ch);
        }
    }
    out
}

pub(crate) fn strip_html_comments(input: &str) -> String {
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
