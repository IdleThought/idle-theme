//! RSX token helpers and button inner-text extraction for icon-only theme toggle enforcement.

use std::collections::BTreeMap;

use proc_macro2::{Delimiter, Group, Spacing, Span, TokenStream, TokenTree};
use syn::{Block, Lit};

use crate::scan::rust::collect_block_bindings;
use crate::scan::rust_rsx::{is_infix_continuation, is_preceded_by_field};

pub(crate) const RUST_CONTROL_WORDS: &[&str] = &[
    "if", "else", "for", "while", "loop", "match", "unsafe", "async", "move", "let", "return",
    "in", "as", "fn", "struct", "enum", "impl", "trait", "mod", "pub", "use", "type", "const",
    "static", "true", "false", "ref", "mut", "where", "crate", "self", "super",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TextHeader {
    None,
    WaitEq,
    WaitIn,
    WaitBody,
    WaitMatchBody,
}

/// Summary of literal text nodes collected from inside a `<button>` or `ItButton`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RsxTextSummary {
    pub literals: Vec<String>,
    pub has_unresolved: bool,
}

pub(crate) fn collect_button_text(
    tokens: &[TokenTree],
    scopes: &mut Vec<BTreeMap<String, Vec<String>>>,
) -> RsxTextSummary {
    let mut out = RsxTextSummary::default();
    collect_text_slice(tokens, scopes, &mut out);
    out
}

fn collect_text_slice(
    tokens: &[TokenTree],
    scopes: &mut Vec<BTreeMap<String, Vec<String>>>,
    out: &mut RsxTextSummary,
) {
    let mut mode = TextHeader::None;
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
                    let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                    collect_text_slice(&inner, scopes, out);
                    i += 3;
                    continue;
                }
                if let Some(next_mode) = next_text_header(&name, mode, tokens.get(i + 1)) {
                    mode = next_mode;
                    i += 1;
                    continue;
                }
                if mode == TextHeader::None
                    && !is_preceded_by_field(tokens, i)
                    && !RUST_CONTROL_WORDS.contains(&name.as_str())
                    && let Some(TokenTree::Group(g)) = tokens.get(i + 1)
                    && g.delimiter() == Delimiter::Brace
                {
                    let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                    let start = skip_rsx_attrs(&inner);
                    collect_text_slice(&inner[start..], scopes, out);
                    i += 2;
                    continue;
                }
                i += 1;
            }
            TokenTree::Punct(p) => {
                if is_punct_pair(tokens, i, '&', '&')
                    && matches!(mode, TextHeader::WaitBody | TextHeader::WaitMatchBody)
                    && matches!(tokens.get(i + 2), Some(TokenTree::Ident(id)) if id == "let")
                {
                    mode = TextHeader::WaitEq;
                    i += 2;
                } else {
                    if p.as_char() == '=' && mode == TextHeader::WaitEq {
                        mode = TextHeader::WaitBody;
                    } else if p.as_char() == ';' {
                        mode = TextHeader::None;
                    }
                    i += 1;
                }
            }
            TokenTree::Literal(lit) => {
                if mode == TextHeader::None
                    && let Some(val) = parse_str_lit(lit)
                {
                    classify_rsx_string(&val, scopes, out);
                }
                i += 1;
            }
            TokenTree::Group(g) => {
                if g.delimiter() == Delimiter::Brace {
                    if mode == TextHeader::WaitMatchBody
                        && !is_infix_continuation(tokens.get(i + 1))
                    {
                        mode = TextHeader::None;
                        let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                        collect_match_arms(&inner, scopes, out);
                        i += 1;
                        continue;
                    }
                    if mode == TextHeader::WaitBody && !is_infix_continuation(tokens.get(i + 1)) {
                        mode = TextHeader::None;
                    }
                    collect_brace_expr(g, scopes, out);
                }
                i += 1;
            }
        }
    }
}

fn collect_brace_expr(
    group: &Group,
    scopes: &mut Vec<BTreeMap<String, Vec<String>>>,
    out: &mut RsxTextSummary,
) {
    let pushed = try_push_block_bindings(group, scopes);
    let inner: Vec<TokenTree> = group.stream().into_iter().collect();
    let body = skip_leading_let_stmts(&inner);
    if !body.is_empty() {
        if let Some(var_name) = try_simple_var_ref(body) {
            let resolved = resolve_in_scopes(scopes, &var_name);
            if resolved.is_empty() {
                out.has_unresolved = true;
            } else {
                out.literals.extend(resolved);
            }
        } else {
            let (before, before_unres) = (out.literals.len(), out.has_unresolved);
            collect_text_slice(body, scopes, out);
            if out.literals.len() == before
                && out.has_unresolved == before_unres
                && !looks_like_element_list(body)
            {
                out.has_unresolved = true;
            }
        }
    }
    if pushed {
        scopes.pop();
    }
}

fn collect_match_arms(
    tokens: &[TokenTree],
    scopes: &mut Vec<BTreeMap<String, Vec<String>>>,
    out: &mut RsxTextSummary,
) {
    let mut i = 0usize;
    while let Some(rel) =
        (i..tokens.len().saturating_sub(1)).find(|&j| is_punct_pair(tokens, j, '=', '>'))
    {
        let body_start = rel + 2;
        if body_start >= tokens.len() {
            break;
        }
        let body_end = find_match_arm_end(tokens, body_start);
        collect_text_slice(&tokens[body_start..body_end], scopes, out);
        i = body_end
            + usize::from(
                matches!(tokens.get(body_end), Some(TokenTree::Punct(p)) if p.as_char() == ','),
            );
    }
}

fn find_match_arm_end(tokens: &[TokenTree], start: usize) -> usize {
    if matches!(tokens.get(start), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace)
        && !is_infix_continuation(tokens.get(start + 1))
    {
        return start + 1;
    }
    if matches!(tokens.get(start), Some(TokenTree::Ident(id)) if id == "rsx")
        && matches!(tokens.get(start + 1), Some(TokenTree::Punct(p)) if p.as_char() == '!')
        && matches!(tokens.get(start + 2), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace)
    {
        return start + 3;
    }
    find_comma(tokens, start)
}

fn skip_rsx_attrs(tokens: &[TokenTree]) -> usize {
    let mut i = 0usize;
    while i < tokens.len() {
        if (try_parse_attr_name(&tokens[i]).is_some() && is_single_colon(tokens, i + 1))
            || is_punct_pair(tokens, i, '.', '.')
        {
            i = find_comma(tokens, i + 2) + 1;
        } else if matches!(&tokens[i], TokenTree::Ident(id) if !RUST_CONTROL_WORDS.contains(&id.to_string().as_str()))
            && matches!(tokens.get(i + 1), Some(TokenTree::Punct(p)) if p.as_char() == ',')
        {
            i += 2;
        } else {
            break;
        }
    }
    i.min(tokens.len())
}

fn skip_leading_let_stmts(mut tokens: &[TokenTree]) -> &[TokenTree] {
    while matches!(tokens.first(), Some(TokenTree::Ident(id)) if id == "let") {
        let Some(semi) = tokens
            .iter()
            .position(|tt| matches!(tt, TokenTree::Punct(p) if p.as_char() == ';'))
        else {
            return tokens;
        };
        tokens = &tokens[semi + 1..];
    }
    tokens
}

fn try_simple_var_ref(tokens: &[TokenTree]) -> Option<String> {
    let is_var = |id: &proc_macro2::Ident| !RUST_CONTROL_WORDS.contains(&id.to_string().as_str());
    match tokens {
        [TokenTree::Ident(id)] if is_var(id) => Some(id.to_string()),
        [TokenTree::Punct(p), TokenTree::Ident(id)]
            if matches!(p.as_char(), '&' | '*') && is_var(id) =>
        {
            Some(id.to_string())
        }
        [
            TokenTree::Ident(id),
            TokenTree::Punct(dot),
            TokenTree::Ident(m),
            TokenTree::Group(args),
        ] if dot.as_char() == '.'
            && matches!(m.to_string().as_str(), "as_str" | "clone")
            && args.delimiter() == Delimiter::Parenthesis
            && args.stream().is_empty() =>
        {
            Some(id.to_string())
        }
        _ => None,
    }
}

fn looks_like_element_list(tokens: &[TokenTree]) -> bool {
    let mut i = 0usize;
    let mut saw_elem = false;
    while i < tokens.len() {
        if let TokenTree::Ident(id) = &tokens[i]
            && !RUST_CONTROL_WORDS.contains(&id.to_string().as_str())
            && matches!(tokens.get(i + 1), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace)
        {
            saw_elem = true;
            i += 2;
            continue;
        }
        return false;
    }
    saw_elem
}

fn classify_rsx_string(
    val: &str,
    scopes: &[BTreeMap<String, Vec<String>>],
    out: &mut RsxTextSummary,
) {
    let unescaped = val.replace("{{", "").replace("}}", "");
    if !unescaped.contains('{') && !unescaped.contains('}') {
        if !val.trim().is_empty() {
            out.literals.push(val.to_string());
        }
        return;
    }
    let trimmed = unescaped.trim();
    if let Some(inner) = trimmed.strip_prefix('{').and_then(|s| s.strip_suffix('}'))
        && !inner.is_empty()
        && !inner.contains('{')
        && !inner.contains('}')
        && inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        let resolved = resolve_in_scopes(scopes, inner);
        if resolved.is_empty() {
            out.has_unresolved = true;
        } else {
            out.literals.extend(resolved);
        }
        return;
    }
    out.has_unresolved = true;
}

fn next_text_header(
    name: &str,
    current: TextHeader,
    next: Option<&TokenTree>,
) -> Option<TextHeader> {
    match (name, next) {
        ("if" | "while", Some(TokenTree::Ident(id))) if id == "let" => Some(TextHeader::WaitEq),
        ("if" | "while", _) => Some(TextHeader::WaitBody),
        ("match", _) => Some(TextHeader::WaitMatchBody),
        ("for", _) => Some(TextHeader::WaitIn),
        ("in", _) if current == TextHeader::WaitIn => Some(TextHeader::WaitBody),
        _ => None,
    }
}

pub(crate) fn is_single_colon(tokens: &[TokenTree], idx: usize) -> bool {
    matches!(tokens.get(idx), Some(TokenTree::Punct(p)) if p.as_char() == ':')
        && !is_punct_pair(tokens, idx, ':', ':')
}

pub(crate) fn is_punct_pair(tokens: &[TokenTree], idx: usize, first: char, second: char) -> bool {
    matches!(
        (tokens.get(idx), tokens.get(idx + 1)),
        (Some(TokenTree::Punct(p1)), Some(TokenTree::Punct(p2)))
            if p1.as_char() == first && p1.spacing() == Spacing::Joint && p2.as_char() == second
    )
}

pub(crate) fn parse_str_lit(lit: &proc_macro2::Literal) -> Option<String> {
    match syn::parse_str::<Lit>(&lit.to_string()).ok()? {
        Lit::Str(s) => Some(s.value()),
        _ => None,
    }
}

pub(crate) fn try_parse_attr_name(tt: &TokenTree) -> Option<(String, Span)> {
    match tt {
        TokenTree::Ident(id) => Some((id.to_string(), id.span())),
        TokenTree::Literal(lit) => Some((parse_str_lit(lit)?, lit.span())),
        _ => None,
    }
}

pub(crate) fn find_comma(tokens: &[TokenTree], start: usize) -> usize {
    tokens[start..]
        .iter()
        .position(|t| matches!(t, TokenTree::Punct(p) if p.as_char() == ','))
        .map_or(tokens.len(), |off| start + off)
}

pub(crate) fn try_push_block_bindings(
    group: &Group,
    scopes: &mut Vec<BTreeMap<String, Vec<String>>>,
) -> bool {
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

pub(crate) fn resolve_in_scopes(
    scopes: &[BTreeMap<String, Vec<String>>],
    name: &str,
) -> Vec<String> {
    scopes
        .iter()
        .rev()
        .find_map(|s| s.get(name))
        .cloned()
        .unwrap_or_default()
}
