//! Recursive `rsx! { ... }` token-stream scanner with nested Rust `let`-binding resolution.

use std::collections::BTreeMap;

use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};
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

/// Walks an `rsx!` macro token stream and records elements, attrs, and nested bindings.
pub(crate) fn scan_rsx_tokens(
    stream: TokenStream,
    scan: &mut RustScan,
    scopes: &mut Vec<BTreeMap<String, Vec<String>>>,
) {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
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
                if is_rsx_element_name(&name)
                    && i + 1 < tokens.len()
                    && let TokenTree::Group(g) = &tokens[i + 1]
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
            TokenTree::Literal(lit) => {
                if let Ok(Lit::Str(s)) = syn::parse_str::<Lit>(&lit.to_string()) {
                    let start = lit.span().start();
                    scan.strings.push(RustStringLit {
                        value: s.value(),
                        line: start.line,
                        col: start.column + 1,
                    });
                }
                i += 1;
            }
            TokenTree::Group(g) => {
                let pushed = if g.delimiter() == Delimiter::Brace {
                    try_push_block_bindings(g, scopes)
                } else {
                    false
                };
                scan_rsx_tokens(g.stream(), scan, scopes);
                if pushed {
                    scopes.pop();
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
}

fn try_push_block_bindings(group: &Group, scopes: &mut Vec<BTreeMap<String, Vec<String>>>) -> bool {
    let inner = group.stream();
    let wrapped = quote_braces(inner);
    if let Ok(block) = syn::parse2::<Block>(wrapped) {
        let map = collect_block_bindings(&block);
        if !map.is_empty() {
            scopes.push(map);
            return true;
        }
    }
    false
}

fn quote_braces(inner: TokenStream) -> TokenStream {
    std::iter::once(TokenTree::Group(Group::new(Delimiter::Brace, inner))).collect()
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
        let attr_name_span = match &tokens[i] {
            TokenTree::Ident(id) => Some((id.to_string(), id.span())),
            TokenTree::Literal(lit) => {
                syn::parse_str::<Lit>(&lit.to_string())
                    .ok()
                    .and_then(|parsed| match parsed {
                        Lit::Str(s) => Some((s.value(), lit.span())),
                        _ => None,
                    })
            }
            _ => None,
        };
        if let Some((attr_name, span)) = attr_name_span
            && i + 1 < tokens.len()
            && matches!(&tokens[i + 1], TokenTree::Punct(p) if p.as_char() == ':')
        {
            let start = span.start();
            let mut val_tokens = Vec::new();
            let mut j = i + 2;
            while j < tokens.len()
                && !matches!(&tokens[j], TokenTree::Punct(p) if p.as_char() == ',')
            {
                val_tokens.push(tokens[j].clone());
                j += 1;
            }
            let attr = build_rsx_attr(
                attr_name,
                start.line,
                start.column + 1,
                &val_tokens,
                scan,
                scopes,
            );
            attrs.push(attr);
            i = j + 1;
            continue;
        }
        if matches!(&tokens[i], TokenTree::Ident(_))
            && i + 1 < tokens.len()
            && matches!(&tokens[i + 1], TokenTree::Group(g) if g.delimiter() == Delimiter::Brace)
        {
            let pair: TokenStream = tokens[i..=i + 1].iter().cloned().collect();
            scan_rsx_tokens(pair, scan, scopes);
            i += 2;
            continue;
        }
        let child: TokenStream = std::iter::once(tokens[i].clone()).collect();
        scan_rsx_tokens(child, scan, scopes);
        i += 1;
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
            if let Ok(Lit::Str(s)) = syn::parse_str::<Lit>(&lit.to_string()) {
                let val = s.value();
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
    for scope in scopes.iter().rev() {
        if let Some(vals) = scope.get(name) {
            return vals.clone();
        }
    }
    Vec::new()
}

fn is_rsx_element_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !RUST_CONTROL_WORDS.contains(&name)
}
