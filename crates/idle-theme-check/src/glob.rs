//! Pure-Rust glob matcher with normalized forward-slash relative paths.

use std::borrow::Cow;
use std::path::Path;

/// Normalizes a path to forward slashes without a leading `./`.
#[must_use]
pub fn normalize_rel_path(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    let trimmed = raw.strip_prefix("./").unwrap_or(&raw);
    trimmed.trim_start_matches('/').to_string()
}

/// Normalizes a caller-supplied glob or relative path pattern string.
#[must_use]
pub fn normalize_pattern(pattern: &str) -> String {
    let raw = pattern.trim().replace('\\', "/");
    let trimmed = raw.strip_prefix("./").unwrap_or(&raw);
    trimmed.trim_start_matches('/').to_string()
}

fn normalize_pattern_cow(pattern: &str) -> Cow<'_, str> {
    let trimmed = pattern.trim();
    if !trimmed.contains('\\') && !trimmed.starts_with("./") && !trimmed.starts_with('/') {
        return Cow::Borrowed(trimmed);
    }
    let replaced = if trimmed.contains('\\') {
        Cow::Owned(trimmed.replace('\\', "/"))
    } else {
        Cow::Borrowed(trimmed)
    };
    let s = replaced.strip_prefix("./").unwrap_or(&replaced);
    let clean = s.trim_start_matches('/');
    if clean.len() == trimmed.len() && !trimmed.contains('\\') {
        Cow::Borrowed(trimmed)
    } else {
        Cow::Owned(clean.to_string())
    }
}

/// Returns `true` if `rel_path` matches any glob pattern in `patterns`.
#[must_use]
pub fn matches_any_glob(patterns: &[String], rel_path: &str) -> bool {
    if patterns.is_empty() {
        return false;
    }
    let path = normalize_pattern_cow(rel_path);
    patterns
        .iter()
        .any(|pat| glob_match_normalized(pat, path.as_ref()))
}

/// Matches a normalized forward-slash `path` against a glob `pattern`.
///
/// Supports `**` (zero or more segments), `*` (within segment), `?`, `{a,b}` alternatives,
/// and `[abc]` / `[a-z]` / `[!a-z]` character classes.
#[must_use]
pub fn glob_match(pattern: &str, path: &str) -> bool {
    let norm_path = normalize_pattern_cow(path);
    glob_match_normalized(pattern, norm_path.as_ref())
}

fn glob_match_normalized(pattern: &str, norm_path: &str) -> bool {
    let pat = normalize_pattern_cow(pattern);
    if let Some(dir_prefix) = pat.strip_suffix('/') {
        return norm_path == dir_prefix
            || norm_path
                .strip_prefix(dir_prefix)
                .is_some_and(|rest| rest.starts_with('/'));
    }
    if !pat.as_bytes().contains(&b'{') {
        return match_bytes(pat.as_bytes(), norm_path.as_bytes());
    }
    let expanded = expand_braces(pat.as_ref());
    expanded
        .iter()
        .any(|variant| match_bytes(variant.as_bytes(), norm_path.as_bytes()))
}

fn expand_braces(pattern: &str) -> Vec<String> {
    let bytes = pattern.as_bytes();
    let mut open = None;
    let mut depth = 0usize;
    for (idx, &b) in bytes.iter().enumerate() {
        match b {
            b'{' => {
                if open.is_none() {
                    open = Some(idx);
                }
                depth += 1;
            }
            b'}' if depth > 0 => {
                depth -= 1;
                if depth == 0
                    && let Some(start) = open
                {
                    let prefix = &pattern[..start];
                    let body = &pattern[start + 1..idx];
                    let suffix = &pattern[idx + 1..];
                    let mut out = Vec::new();
                    for alt in split_brace_alternatives(body) {
                        let candidate = format!("{prefix}{alt}{suffix}");
                        out.extend(expand_braces(&candidate));
                    }
                    return out;
                }
            }
            _ => {}
        }
    }
    vec![pattern.to_string()]
}

fn split_brace_alternatives(body: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    for (idx, ch) in body.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                parts.push(&body[start..idx]);
                start = idx + 1;
            }
            _ => {}
        }
    }
    parts.push(&body[start..]);
    parts
}

fn match_bytes(pat: &[u8], text: &[u8]) -> bool {
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star_p = None;
    let mut star_t = 0usize;
    let mut star_is_double = false;

    while ti < text.len() {
        if pi + 1 < pat.len() && pat[pi] == b'*' && pat[pi + 1] == b'*' {
            let mut next = pi + 2;
            if next < pat.len() && pat[next] == b'/' {
                next += 1;
            }
            star_p = Some(next);
            star_t = ti;
            star_is_double = true;
            pi = next;
        } else if pi < pat.len() && pat[pi] == b'*' {
            star_p = Some(pi + 1);
            star_t = ti;
            star_is_double = false;
            pi += 1;
        } else if pi < pat.len() && pat[pi] == b'?' && text[ti] != b'/' {
            pi += 1;
            ti += 1;
        } else if pi < pat.len() && pat[pi] == b'[' {
            if let Some((matched, next_p)) = match_char_class(&pat[pi..], text[ti]) {
                if matched {
                    pi += next_p;
                    ti += 1;
                    continue;
                }
            } else if pat[pi] == text[ti] {
                pi += 1;
                ti += 1;
                continue;
            }
            if !backtrack(&mut pi, &mut ti, &mut star_t, star_p, star_is_double, text) {
                return false;
            }
        } else if pi < pat.len() && pat[pi] == text[ti] {
            pi += 1;
            ti += 1;
        } else if !backtrack(&mut pi, &mut ti, &mut star_t, star_p, star_is_double, text) {
            return false;
        }
    }

    while pi < pat.len() {
        if pat[pi] == b'*' {
            pi += 1;
        } else if pi + 1 < pat.len() && pat[pi] == b'/' && pat[pi + 1] == b'*' {
            pi += 2;
        } else {
            break;
        }
    }
    pi == pat.len()
}

fn backtrack(
    pi: &mut usize,
    ti: &mut usize,
    star_t: &mut usize,
    star_p: Option<usize>,
    is_double: bool,
    text: &[u8],
) -> bool {
    let Some(sp) = star_p else {
        return false;
    };
    if !is_double && text[*star_t] == b'/' {
        return false;
    }
    *star_t += 1;
    *ti = *star_t;
    *pi = sp;
    true
}

fn match_char_class(pat: &[u8], ch: u8) -> Option<(bool, usize)> {
    let mut idx = 1usize;
    let negated = if idx < pat.len() && (pat[idx] == b'!' || pat[idx] == b'^') {
        idx += 1;
        true
    } else {
        false
    };
    let mut matched = false;
    while idx < pat.len() && pat[idx] != b']' {
        if idx + 2 < pat.len() && pat[idx + 1] == b'-' && pat[idx + 2] != b']' {
            if ch >= pat[idx] && ch <= pat[idx + 2] {
                matched = true;
            }
            idx += 3;
        } else {
            if pat[idx] == ch {
                matched = true;
            }
            idx += 1;
        }
    }
    if idx < pat.len() && pat[idx] == b']' && ch != b'/' {
        Some((if negated { !matched } else { matched }, idx + 1))
    } else {
        None
    }
}
