//! Comment- and string-aware JS/TypeScript scanner.

use crate::scan::css::CssDeclaration;
use crate::scan::web::{
    HtmlTag, WebTextSpan, advance_char, first_quoted_string, first_quoted_with_rest, scan_html,
};

/// One `document.createElement("button")` site with its surrounding attribute context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonCreateSite {
    pub line: usize,
    pub col: usize,
    pub classes: Vec<String>,
    pub has_aria_label: bool,
    pub text_literals: Vec<String>,
}

/// Result of scanning a `.ts` / `.tsx` / `.js` / `.jsx` / `.mjs` file.
#[derive(Debug, Clone, Default)]
pub struct ScriptScan {
    pub strings: Vec<WebTextSpan>,
    pub style_decls: Vec<CssDeclaration>,
    pub tags: Vec<HtmlTag>,
    pub title_assignments: Vec<(usize, usize, String)>,
    pub button_creates: Vec<ButtonCreateSite>,
    pub create_svg_ns: Vec<(usize, usize)>,
}

/// Scans JS/TS code skipping `//` and `/* ... */` comments.
#[must_use]
pub fn scan_script(source: &str) -> ScriptScan {
    let mut out = ScriptScan::default();
    let cleaned = strip_js_comments(source);
    extract_script_strings(&cleaned, &mut out.strings);
    for span in &out.strings {
        if span.text.contains('<') {
            let embedded = scan_html(&span.text);
            for mut tag in embedded.tags {
                tag.line = span.line + tag.line.saturating_sub(1);
                out.tags.push(tag);
            }
            for mut decl in embedded.inline_styles {
                decl.line = span.line + decl.line.saturating_sub(1);
                out.style_decls.push(decl);
            }
        }
    }
    scan_script_lines(&cleaned, &mut out);
    out
}

fn scan_script_lines(cleaned: &str, out: &mut ScriptScan) {
    let lines: Vec<&str> = cleaned.lines().collect();
    for (idx, line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        if let Some(pos) = line.find(".style.") {
            parse_dot_style(&line[pos + 7..], line_no, pos + 8, &mut out.style_decls);
        }
        if let Some(pos) = line.find("setProperty(") {
            parse_set_property(&line[pos + 12..], line_no, pos + 13, &mut out.style_decls);
        }
        if let Some(pos) = find_title_assignment(line) {
            out.title_assignments
                .push((line_no, pos + 1, line.trim().to_string()));
        }
        if let Some(pos) = line.find("createElementNS(")
            && (line.contains("\"svg\"") || line.contains("'svg'"))
        {
            out.create_svg_ns.push((line_no, pos + 1));
        }
        if let Some(pos) = find_create_button(line) {
            let end = (idx + 8).min(lines.len());
            let window = lines[idx..end].join("\n");
            let classes = extract_js_button_classes(&window);
            let has_aria_label = window.contains("aria-label") || window.contains("ariaLabel");
            let text_literals = extract_js_button_texts(&window);
            out.button_creates.push(ButtonCreateSite {
                line: line_no,
                col: pos + 1,
                classes,
                has_aria_label,
                text_literals,
            });
        }
    }
}

fn parse_dot_style(rest: &str, line: usize, col: usize, out: &mut Vec<CssDeclaration>) {
    let prop_js: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    if prop_js.is_empty() || prop_js == "setProperty" {
        return;
    }
    let Some(rhs) = rest[prop_js.len()..].trim_start().strip_prefix('=') else {
        return;
    };
    if rhs.starts_with('=') {
        return;
    }
    let Some(val) = first_quoted_string(rhs.trim_start()) else {
        return;
    };
    out.push(CssDeclaration {
        selectors: Vec::new(),
        inside_nested_rule: false,
        property: camel_to_kebab(&prop_js),
        value: val,
        line,
        col,
    });
}

fn parse_set_property(rest: &str, line: usize, col: usize, out: &mut Vec<CssDeclaration>) {
    let Some((prop, after)) = first_quoted_with_rest(rest.trim_start()) else {
        return;
    };
    let Some(after_comma) = after.trim_start().strip_prefix(',') else {
        return;
    };
    let Some(val) = first_quoted_string(after_comma.trim_start()) else {
        return;
    };
    out.push(CssDeclaration {
        selectors: Vec::new(),
        inside_nested_rule: false,
        property: prop.to_ascii_lowercase(),
        value: val,
        line,
        col,
    });
}

fn find_title_assignment(line: &str) -> Option<usize> {
    if let Some(pos) = line.find(".title")
        && let Some(rhs) = line[pos + 6..].trim_start().strip_prefix('=')
        && !rhs.starts_with('=')
    {
        return Some(pos);
    }
    if let Some(pos) = line.find("setAttribute(") {
        let args = line[pos + 13..].trim_start();
        if args.starts_with("\"title\"") || args.starts_with("'title'") {
            return Some(pos);
        }
    }
    None
}

fn find_create_button(line: &str) -> Option<usize> {
    let pos = line.find("createElement(")?;
    let args = line[pos + 14..].trim_start();
    if args.starts_with("\"button\"") || args.starts_with("'button'") {
        Some(pos)
    } else {
        None
    }
}

fn extract_js_button_classes(window: &str) -> Vec<String> {
    let mut classes = Vec::new();
    for marker in ["className", "classList.add(", "\"class\""] {
        let mut rest = window;
        while let Some(idx) = rest.find(marker) {
            let after = &rest[idx + marker.len()..];
            let end = after.find([';', '\n']).unwrap_or(after.len());
            let mut spans = Vec::new();
            extract_script_strings(&after[..end], &mut spans);
            for span in spans {
                classes.extend(span.text.split_whitespace().map(str::to_string));
            }
            rest = after;
        }
    }
    classes
}

fn extract_js_button_texts(window: &str) -> Vec<String> {
    let mut texts = Vec::new();
    for line in window.lines() {
        for marker in [".textContent", ".innerText"] {
            let Some(pos) = line.find(marker) else {
                continue;
            };
            let after = line[pos + marker.len()..].trim_start();
            let Some(rhs) = after.strip_prefix('=') else {
                continue;
            };
            if rhs.starts_with('=') {
                continue;
            }
            let end = rhs.find(';').unwrap_or(rhs.len());
            let expr = rhs[..end].trim();
            if expr.contains('+') || expr.contains("${") {
                continue;
            }
            let mut spans = Vec::new();
            extract_script_strings(expr, &mut spans);
            for span in spans {
                let trimmed = span.text.trim();
                if !trimmed.is_empty() {
                    texts.push(trimmed.to_string());
                }
            }
        }
    }
    texts
}

fn strip_js_comments(input: &str) -> String {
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

fn extract_script_strings(cleaned: &str, out: &mut Vec<WebTextSpan>) {
    let mut chars = cleaned.chars();
    let (mut line, mut col) = (1usize, 1usize);
    while let Some(ch) = chars.next() {
        if matches!(ch, '"' | '\'' | '`') {
            let start = (line, col);
            let mut val = String::new();
            let mut escaped = false;
            for inner in chars.by_ref() {
                advance_char(inner, &mut line, &mut col);
                if escaped {
                    val.push(inner);
                    escaped = false;
                } else if inner == '\\' {
                    escaped = true;
                } else if inner == ch {
                    break;
                } else {
                    val.push(inner);
                }
            }
            out.push(WebTextSpan {
                text: val,
                line: start.0,
                col: start.1,
            });
        }
        advance_char(ch, &mut line, &mut col);
    }
}

fn camel_to_kebab(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 4);
    for ch in input.chars() {
        if ch.is_ascii_uppercase() {
            out.push('-');
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}
