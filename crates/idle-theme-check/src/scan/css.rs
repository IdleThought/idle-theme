//! Zero-dependency W3C-subset CSS tokenizer, selector-stack parser, and helper extractors.

use std::collections::BTreeSet;

/// One CSS property declaration with selector and nesting context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssDeclaration {
    pub selectors: Vec<String>,
    pub inside_nested_rule: bool,
    pub property: String,
    pub value: String,
    pub line: usize,
    pub col: usize,
}

/// One CSS selector entry extracted from a style rule header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssSelectorSpan {
    pub selector: String,
    pub line: usize,
    pub col: usize,
}

/// One statement at-rule (such as `@import`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssAtRule {
    pub name: String,
    pub prelude: String,
    pub line: usize,
    pub col: usize,
}

/// Parsed CSS document summary used by guardrail rules.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CssDocument {
    pub declarations: Vec<CssDeclaration>,
    pub selectors: Vec<CssSelectorSpan>,
    pub at_rules: Vec<CssAtRule>,
    pub var_defs: BTreeSet<String>,
}

enum FrameKind {
    Style { selectors: Vec<String> },
    AtRule { name: String },
}

/// Parses a stylesheet into declarations, selectors, at-rules, and defined custom properties.
#[must_use]
pub fn parse_css(input: &str) -> CssDocument {
    parse_css_with_origin(input, 1, 1)
}
pub(crate) fn parse_css_at_line(input: &str, base_line: usize) -> CssDocument {
    parse_css_with_origin(input, base_line, 1)
}

/// Parses an inline `style="..."` declaration list starting at `(base_line, base_col)`.
#[must_use]
pub fn parse_inline_declarations(
    style: &str,
    base_line: usize,
    base_col: usize,
) -> Vec<CssDeclaration> {
    let wrapped = format!("__inline__ {{ {style} }}");
    let mut doc = parse_css_with_origin(&wrapped, base_line, base_col.saturating_sub(13));
    for decl in &mut doc.declarations {
        decl.selectors.clear();
        if decl.line == base_line {
            decl.col = base_col;
        }
    }
    doc.declarations
}

fn parse_css_with_origin(input: &str, base_line: usize, base_col: usize) -> CssDocument {
    let mut doc = CssDocument::default();
    let mut stack: Vec<FrameKind> = Vec::new();
    let mut cursor = Cursor::new(input, base_line, base_col);
    let mut buf = String::new();
    let mut buf_pos: Option<(usize, usize)> = None;

    while let Some((ch, line, col)) = cursor.next_char() {
        if ch == '/' && cursor.peek() == Some('*') {
            cursor.skip_comment();
            continue;
        }
        if ch == '"' || ch == '\'' {
            if buf_pos.is_none() {
                buf_pos = Some((line, col));
            }
            push_quoted(&mut cursor, ch, &mut buf);
            continue;
        }
        match ch {
            '{' => {
                let (hl, hc) = buf_pos.unwrap_or((line, col));
                push_block(&mut doc, &mut stack, buf.trim(), hl, hc);
                buf.clear();
                buf_pos = None;
            }
            '}' => {
                let tail = buf.trim();
                let (tl, tc) = buf_pos.unwrap_or((line, col));
                if !tail.is_empty() {
                    record_statement(&mut doc, &stack, tail, tl, tc);
                }
                buf.clear();
                buf_pos = None;
                stack.pop();
            }
            ';' => {
                let stmt = buf.trim();
                let (sl, sc) = buf_pos.unwrap_or((line, col));
                if !stmt.is_empty() {
                    record_statement(&mut doc, &stack, stmt, sl, sc);
                }
                buf.clear();
                buf_pos = None;
            }
            _ => {
                if !ch.is_whitespace() && buf_pos.is_none() {
                    buf_pos = Some((line, col));
                }
                if !(buf.is_empty() && ch.is_whitespace()) {
                    buf.push(ch);
                }
            }
        }
    }

    let rem = buf.trim();
    if !rem.is_empty() {
        let (rl, rc) = buf_pos.unwrap_or((base_line, base_col));
        record_statement(&mut doc, &stack, rem, rl, rc);
    }
    doc
}

fn push_block(
    doc: &mut CssDocument,
    stack: &mut Vec<FrameKind>,
    header: &str,
    line: usize,
    col: usize,
) {
    if let Some(rest) = header.strip_prefix('@') {
        let name = rest
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        doc.at_rules.push(CssAtRule {
            name: name.clone(),
            prelude: header.to_string(),
            line,
            col,
        });
        stack.push(FrameKind::AtRule { name });
        return;
    }

    let selectors = split_selector_list(header);
    for sel in &selectors {
        doc.selectors.push(CssSelectorSpan {
            selector: sel.clone(),
            line,
            col,
        });
    }
    stack.push(FrameKind::Style { selectors });
}

fn record_statement(
    doc: &mut CssDocument,
    stack: &[FrameKind],
    stmt: &str,
    line: usize,
    col: usize,
) {
    if let Some(rest) = stmt.strip_prefix('@') {
        let name = rest
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        doc.at_rules.push(CssAtRule {
            name,
            prelude: stmt.to_string(),
            line,
            col,
        });
        return;
    }

    let Some((prop_raw, val_raw)) = split_declaration(stmt) else {
        return;
    };
    let property = prop_raw.trim().to_ascii_lowercase();
    let value = val_raw.trim().to_string();
    if property.is_empty() {
        return;
    }
    if property.starts_with("--") {
        doc.var_defs.insert(property.clone());
    }

    let mut selectors_ref: Option<&Vec<String>> = None;
    let mut style_depth = 0usize;
    for frame in stack {
        match frame {
            FrameKind::Style { selectors: sels } => {
                style_depth += 1;
                selectors_ref = Some(sels);
            }
            FrameKind::AtRule { name } if name == "keyframes" => return,
            FrameKind::AtRule { .. } => {}
        }
    }
    doc.declarations.push(CssDeclaration {
        selectors: selectors_ref.cloned().unwrap_or_default(),
        inside_nested_rule: style_depth > 1,
        property,
        value,
        line,
        col,
    });
}

fn split_declaration(stmt: &str) -> Option<(&str, &str)> {
    let mut paren = 0usize;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (idx, ch) in stmt.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '(' => paren += 1,
            ')' => paren = paren.saturating_sub(1),
            ':' if paren == 0 => return Some((&stmt[..idx], &stmt[idx + 1..])),
            _ => {}
        }
    }
    None
}

fn split_selector_list(header: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut paren = 0usize;
    let mut bracket = 0usize;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut start = 0usize;

    for (idx, ch) in header.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '(' => paren += 1,
            ')' => paren = paren.saturating_sub(1),
            '[' => bracket += 1,
            ']' => bracket = bracket.saturating_sub(1),
            ',' if paren == 0 && bracket == 0 => {
                let item = header[start..idx].trim();
                if !item.is_empty() {
                    out.push(item.to_string());
                }
                start = idx + 1;
            }
            _ => {}
        }
    }
    let tail = header[start..].trim();
    if !tail.is_empty() {
        out.push(tail.to_string());
    }
    out
}
fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b'_'
}

/// Visits each custom property name (`--foo`) referenced in `var(--foo, ...)` without allocating.
pub(crate) fn for_each_var_ref(value: &str, mut f: impl FnMut(&str)) {
    let mut rest = value;
    while let Some(idx) = rest.find("var(") {
        let ok = idx == 0 || !is_ident_byte(rest.as_bytes()[idx - 1]);
        let after = &rest[idx + 4..];
        if ok {
            let trimmed = after.trim_start();
            let len = trimmed.bytes().take_while(|&b| is_ident_byte(b)).count();
            if len > 2 && trimmed[..len].starts_with("--") {
                f(&trimmed[..len]);
            }
        }
        rest = after;
    }
}

/// Extracts all referenced custom property names (`--foo`) from `var(--foo, ...)` calls.
#[must_use]
pub fn extract_var_refs(value: &str) -> Vec<String> {
    let mut o = Vec::new();
    for_each_var_ref(value, |n| o.push(n.to_string()));
    o
}
/// Visits each `.it-*` class name (without the leading dot) in a CSS selector without allocating.
pub(crate) fn for_each_it_class(selector: &str, mut f: impl FnMut(&str)) {
    for (idx, b) in selector.bytes().enumerate() {
        if b == b'.' && selector[idx + 1..].starts_with("it-") {
            let tail = &selector[idx + 1..];
            let len = tail.bytes().take_while(|&c| is_ident_byte(c)).count();
            if len > 3 {
                f(&tail[..len]);
            }
        }
    }
}
/// Extracts all `.it-*` class names (without the leading dot) from a CSS selector string.
#[must_use]
pub fn extract_it_classes(selector: &str) -> Vec<String> {
    let mut o = Vec::new();
    for_each_it_class(selector, |n| o.push(n.to_string()));
    o
}
fn push_quoted(cursor: &mut Cursor<'_>, quote: char, out: &mut String) {
    out.push(quote);
    let mut escaped = false;
    while let Some((ch, _, _)) = cursor.next_char() {
        out.push(ch);
        if escaped {
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == quote {
            break;
        }
    }
}

struct Cursor<'a> {
    chars: core::iter::Peekable<core::str::Chars<'a>>,
    line: usize,
    col: usize,
}

impl<'a> Cursor<'a> {
    fn new(input: &'a str, base_line: usize, base_col: usize) -> Self {
        Self {
            chars: input.chars().peekable(),
            line: base_line,
            col: base_col,
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.chars.peek().copied()
    }

    fn next_char(&mut self) -> Option<(char, usize, usize)> {
        let ch = self.chars.next()?;
        let (line, col) = (self.line, self.col);
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some((ch, line, col))
    }

    fn skip_comment(&mut self) {
        let _ = self.next_char(); // '*'
        while let Some((ch, _, _)) = self.next_char() {
            if ch == '*' && self.peek() == Some('/') {
                let _ = self.next_char();
                break;
            }
        }
    }
}
