//! Recursive `rsx! { ... }` token-stream scanner with nested Rust `let`-binding resolution.

use std::collections::BTreeMap;

use proc_macro2::{Delimiter, Group, Punct, Spacing, Span, TokenStream, TokenTree};
use syn::{Block, Lit};

use crate::scan::rust::{RustScan, RustStringLit, collect_block_bindings};

/// One RSX element attribute extracted from `rsx! { tag { attr: value } }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RsxAttr {
    pub name: String,
    pub value_literals: Vec<String>,
    pub raw_value: String,
    pub line: usize,
    pub col: usize,
}

/// One lowercase HTML/SVG element discovered inside an `rsx!` macro invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RsxElement {
    pub tag: String,
    pub attrs: Vec<RsxAttr>,
    pub line: usize,
    pub col: usize,
}

const RUST_CONTROL_WORDS: &[&str] = &[
    "if", "else", "for", "while", "loop", "match", "unsafe", "async", "move", "let", "return",
    "in", "as", "fn", "struct", "enum", "impl", "trait", "mod", "pub", "use", "type", "const",
    "static", "true", "false", "ref", "mut", "where", "crate", "self", "super",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HeaderMode {
    None,
    WaitEq,
    WaitIn,
    WaitBody,
}

/// Walks an `rsx!` macro token stream and records elements, attrs, and nested bindings.
pub(crate) fn scan_rsx_tokens(
    stream: TokenStream,
    scan: &mut RustScan,
    scopes: &mut Vec<BTreeMap<String, Vec<String>>>,
) {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    let mut header_mode = HeaderMode::None;
    let mut i = 0usize;
    while i < tokens.len() {
        match &tokens[i] {
            TokenTree::Ident(ident) => {
                let name = ident.to_string();
                if name == "rsx"
                    && i + 2 < tokens.len()
                    && matches!(&tokens[i + 1], TokenTree::Punct(p) if p.as_char() == '!')
                    && let TokenTree::Group(g) = &tokens[i + 2]
                    && g.delimiter() == Delimiter::Brace
                {
                    scan_rsx_tokens(g.stream(), scan, scopes);
                    i += 3;
                    continue;
                }
                if let Some(next_mode) =
                    next_header_mode_for_ident(&name, header_mode, tokens.get(i + 1))
                {
                    header_mode = next_mode;
                    i += 1;
                    continue;
                }
                if header_mode == HeaderMode::None
                    && !is_preceded_by_path_or_field(&tokens, i)
                    && is_rsx_element_name(&name)
                    && let Some(TokenTree::Group(g)) = tokens.get(i + 1)
                    && g.delimiter() == Delimiter::Brace
                {
                    let start = ident.span().start();
                    let elem =
                        parse_rsx_element(name, start.line, start.column + 1, g, scan, scopes);
                    scan.elements.push(elem);
                    i += 2;
                    continue;
                }
                i += 1;
            }
            TokenTree::Punct(p) => i += advance_header_on_punct(&tokens, i, p, &mut header_mode),
            TokenTree::Literal(lit) => {
                if let Some(value) = parse_str_lit(lit) {
                    let start = lit.span().start();
                    scan.strings.push(RustStringLit {
                        value,
                        line: start.line,
                        col: start.column + 1,
                    });
                }
                i += 1;
            }
            TokenTree::Group(g) => {
                if g.delimiter() == Delimiter::Brace
                    && header_mode == HeaderMode::WaitBody
                    && !is_infix_continuation(tokens.get(i + 1))
                {
                    header_mode = HeaderMode::None;
                }
                let pushed =
                    g.delimiter() == Delimiter::Brace && try_push_block_bindings(g, scopes);
                scan_rsx_tokens(g.stream(), scan, scopes);
                if pushed {
                    scopes.pop();
                }
                i += 1;
            }
        }
    }
}

fn next_header_mode_for_ident(
    name: &str,
    current: HeaderMode,
    next: Option<&TokenTree>,
) -> Option<HeaderMode> {
    match (name, next) {
        ("if" | "while", Some(TokenTree::Ident(id))) if id == "let" => Some(HeaderMode::WaitEq),
        ("if" | "while" | "match", _) => Some(HeaderMode::WaitBody),
        ("for", _) => Some(HeaderMode::WaitIn),
        ("in", _) if current == HeaderMode::WaitIn => Some(HeaderMode::WaitBody),
        _ => None,
    }
}

fn advance_header_on_punct(
    tokens: &[TokenTree],
    idx: usize,
    punct: &Punct,
    header_mode: &mut HeaderMode,
) -> usize {
    if punct.spacing() == Spacing::Joint
        && let Some(TokenTree::Punct(next)) = tokens.get(idx + 1)
    {
        match (punct.as_char(), next.as_char()) {
            ('.', '.')
                if next.spacing() == Spacing::Joint
                    && matches!(tokens.get(idx + 2), Some(TokenTree::Punct(p3)) if p3.as_char() == '=') =>
            {
                return 3;
            }
            ('=', '>') => {
                *header_mode = HeaderMode::None;
                return 2;
            }
            ('=', '=') | ('!', '=') | ('<', '=') | ('>', '=') => return 2,
            ('&', '&')
                if *header_mode == HeaderMode::WaitBody
                    && matches!(tokens.get(idx + 2), Some(TokenTree::Ident(id)) if id == "let") =>
            {
                *header_mode = HeaderMode::WaitEq;
                return 2;
            }
            _ => {}
        }
    }
    if punct.as_char() == '=' && *header_mode == HeaderMode::WaitEq {
        *header_mode = HeaderMode::WaitBody;
    } else if punct.as_char() == ';' {
        *header_mode = HeaderMode::None;
    }
    1
}

fn is_infix_continuation(next: Option<&TokenTree>) -> bool {
    match next {
        Some(TokenTree::Punct(p)) => matches!(
            p.as_char(),
            '&' | '|' | '=' | '!' | '<' | '>' | '.' | '+' | '-' | '*' | '/' | '%' | '^' | '?'
        ),
        Some(TokenTree::Ident(id)) => id == "as",
        _ => false,
    }
}

fn is_preceded_by_path_or_field(tokens: &[TokenTree], idx: usize) -> bool {
    idx > 0
        && (matches!(&tokens[idx - 1], TokenTree::Punct(p) if p.as_char() == '.')
            || (idx >= 2 && is_punct_pair(tokens, idx - 2, ':', ':')))
}

fn is_single_colon(tokens: &[TokenTree], idx: usize) -> bool {
    matches!(tokens.get(idx), Some(TokenTree::Punct(p)) if p.as_char() == ':')
        && !is_punct_pair(tokens, idx, ':', ':')
}

fn is_punct_pair(tokens: &[TokenTree], idx: usize, first: char, second: char) -> bool {
    matches!(
        (tokens.get(idx), tokens.get(idx + 1)),
        (Some(TokenTree::Punct(p1)), Some(TokenTree::Punct(p2)))
            if p1.as_char() == first && p1.spacing() == Spacing::Joint && p2.as_char() == second
    )
}

fn parse_str_lit(lit: &proc_macro2::Literal) -> Option<String> {
    match syn::parse_str::<Lit>(&lit.to_string()).ok()? {
        Lit::Str(s) => Some(s.value()),
        _ => None,
    }
}

fn try_parse_attr_name(tt: &TokenTree) -> Option<(String, Span)> {
    match tt {
        TokenTree::Ident(id) => Some((id.to_string(), id.span())),
        TokenTree::Literal(lit) => Some((parse_str_lit(lit)?, lit.span())),
        _ => None,
    }
}

fn find_comma(tokens: &[TokenTree], start: usize) -> usize {
    let mut j = start;
    while j < tokens.len() && !matches!(&tokens[j], TokenTree::Punct(p) if p.as_char() == ',') {
        j += 1;
    }
    j
}

fn try_push_block_bindings(group: &Group, scopes: &mut Vec<BTreeMap<String, Vec<String>>>) -> bool {
    let wrapped: TokenStream = std::iter::once(TokenTree::Group(Group::new(
        Delimiter::Brace,
        group.stream(),
    )))
    .collect();
    if let Ok(block) = syn::parse2::<Block>(wrapped) {
        let map = collect_block_bindings(&block);
        if !map.is_empty() {
            scopes.push(map);
            return true;
        }
    }
    false
}

fn parse_rsx_element(
    tag: String,
    line: usize,
    col: usize,
    group: &Group,
    scan: &mut RustScan,
    scopes: &mut Vec<BTreeMap<String, Vec<String>>>,
) -> RsxElement {
    let tokens: Vec<TokenTree> = group.stream().into_iter().collect();
    let mut attrs = Vec::new();
    let mut i = 0usize;
    while i < tokens.len() {
        if let Some((attr_name, span)) = try_parse_attr_name(&tokens[i])
            && is_single_colon(&tokens, i + 1)
        {
            let start = span.start();
            let j = find_comma(&tokens, i + 2);
            attrs.push(build_rsx_attr(
                attr_name,
                start.line,
                start.column + 1,
                &tokens[i + 2..j],
                scan,
                scopes,
            ));
            i = j + 1;
            continue;
        }
        if is_punct_pair(&tokens, i, '.', '.') {
            i = find_comma(&tokens, i + 2) + 1;
            continue;
        }
        if let TokenTree::Ident(id) = &tokens[i]
            && !RUST_CONTROL_WORDS.contains(&id.to_string().as_str())
            && matches!(tokens.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == ',')
        {
            let start = id.span().start();
            attrs.push(build_rsx_attr(
                id.to_string(),
                start.line,
                start.column + 1,
                &tokens[i..=i],
                scan,
                scopes,
            ));
            i += 2;
            continue;
        }
        let remaining: TokenStream = tokens[i..].iter().cloned().collect();
        scan_rsx_tokens(remaining, scan, scopes);
        break;
    }
    RsxElement {
        tag,
        attrs,
        line,
        col,
    }
}

fn build_rsx_attr(
    name: String,
    line: usize,
    col: usize,
    val_tokens: &[TokenTree],
    scan: &mut RustScan,
    scopes: &[BTreeMap<String, Vec<String>>],
) -> RsxAttr {
    let mut raw_value = String::new();
    let mut value_literals = Vec::new();
    for tt in val_tokens {
        if !raw_value.is_empty() {
            raw_value.push(' ');
        }
        raw_value.push_str(&tt.to_string());
        collect_attr_literals(tt, &name, scan, scopes, &mut value_literals);
    }
    RsxAttr {
        name,
        value_literals,
        raw_value,
        line,
        col,
    }
}

fn collect_attr_literals(
    tt: &TokenTree,
    attr_name: &str,
    scan: &mut RustScan,
    scopes: &[BTreeMap<String, Vec<String>>],
    out: &mut Vec<String>,
) {
    match tt {
        TokenTree::Literal(lit) => {
            if let Some(val) = parse_str_lit(lit) {
                if attr_name == "class" {
                    expand_fmt_placeholders(&val, scopes, out);
                }
                let start = lit.span().start();
                scan.strings.push(RustStringLit {
                    value: val.clone(),
                    line: start.line,
                    col: start.column + 1,
                });
                out.push(val);
            }
        }
        TokenTree::Ident(id) if attr_name == "class" => {
            out.extend(resolve_in_scopes(scopes, &id.to_string()));
        }
        TokenTree::Group(g) => {
            for inner in g.stream() {
                collect_attr_literals(&inner, attr_name, scan, scopes, out);
            }
        }
        _ => {}
    }
}

fn expand_fmt_placeholders(
    text: &str,
    scopes: &[BTreeMap<String, Vec<String>>],
    out: &mut Vec<String>,
) {
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            break;
        };
        let key = after[..close].trim();
        if !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            out.extend(resolve_in_scopes(scopes, key));
        }
        rest = &after[close + 1..];
    }
}

fn resolve_in_scopes(scopes: &[BTreeMap<String, Vec<String>>], name: &str) -> Vec<String> {
    scopes
        .iter()
        .rev()
        .find_map(|s| s.get(name))
        .cloned()
        .unwrap_or_default()
}

fn is_rsx_element_name(name: &str) -> bool {
    name.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        && !RUST_CONTROL_WORDS.contains(&name)
}
