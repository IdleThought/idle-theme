//! `syn` AST visitor collecting production safety hits, non-doc strings, and `rsx!` elements.

use std::collections::BTreeMap;

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::visit::{self, Visit};
use syn::{
    Attribute, Block, Expr, ExprCall, ExprIf, ExprLit, ExprMethodCall, ExprReference, ExprUnsafe,
    ItemFn, ItemForeignMod, ItemImpl, ItemMod, ItemTrait, Lit, Macro, Pat, Stmt,
};

use crate::scan::rust_rsx::scan_rsx_tokens;

pub use crate::scan::rust_rsx::{RsxAttr, RsxElement};

/// One non-test string literal extracted from Rust code or RSX text nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustStringLit {
    pub value: String,
    pub line: usize,
    pub col: usize,
}

/// One production safety violation candidate (`unsafe`, `.unwrap()`, `.expect()`, `panic!`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafetyHit {
    pub kind: &'static str,
    pub line: usize,
    pub col: usize,
    pub detail: String,
}

/// Complete scan output for a single Rust source file.
#[derive(Debug, Clone, Default)]
pub struct RustScan {
    pub parse_error: Option<String>,
    pub elements: Vec<RsxElement>,
    pub strings: Vec<RustStringLit>,
    pub safety_hits: Vec<SafetyHit>,
}

/// Returns `true` when `rel_path` is a test file (`tests/**`, `*_tests.rs`, `*_test.rs`).
#[must_use]
pub fn is_test_path(rel_path: &str) -> bool {
    rel_path.starts_with("tests/")
        || rel_path.contains("/tests/")
        || rel_path.ends_with("_tests.rs")
        || rel_path.ends_with("_test.rs")
}

/// Parses a Rust file with `syn` and extracts RSX elements, non-doc strings, and safety hits.
#[must_use]
pub fn scan_rust(source: &str, rel_path: &str) -> RustScan {
    let mut scan = RustScan::default();
    let file = match syn::parse_file(source) {
        Ok(parsed) => parsed,
        Err(err) => {
            scan.parse_error = Some(err.to_string());
            return scan;
        }
    };
    let mut visitor = RustVisitor {
        scan: &mut scan,
        in_test: is_test_path(rel_path),
        bindings: Vec::new(),
    };
    visitor.visit_file(&file);
    scan
}

struct RustVisitor<'a> {
    scan: &'a mut RustScan,
    in_test: bool,
    bindings: Vec<BTreeMap<String, Vec<String>>>,
}

impl RustVisitor<'_> {
    fn push_safety(&mut self, kind: &'static str, span: Span, detail: &str) {
        if self.in_test {
            return;
        }
        let start = span.start();
        self.scan.safety_hits.push(SafetyHit {
            kind,
            line: start.line,
            col: start.column + 1,
            detail: detail.to_string(),
        });
    }
}

impl<'ast> Visit<'ast> for RustVisitor<'_> {
    fn visit_attribute(&mut self, attr: &'ast Attribute) {
        if attr.path().is_ident("doc") {
            return;
        }
        visit::visit_attribute(self, attr);
    }

    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        let prev = self.in_test;
        if has_test_attr(&node.attrs) {
            self.in_test = true;
        }
        visit::visit_item_mod(self, node);
        self.in_test = prev;
    }

    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        let prev = self.in_test;
        if has_test_attr(&node.attrs) {
            self.in_test = true;
        }
        if node.sig.unsafety.is_some() {
            self.push_safety("unsafe", node.sig.fn_token.span, "unsafe fn");
        }
        visit::visit_item_fn(self, node);
        self.in_test = prev;
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        let prev = self.in_test;
        if has_test_attr(&node.attrs) {
            self.in_test = true;
        }
        if node.unsafety.is_some() {
            self.push_safety("unsafe", node.impl_token.span, "unsafe impl");
        }
        visit::visit_item_impl(self, node);
        self.in_test = prev;
    }

    fn visit_item_trait(&mut self, node: &'ast ItemTrait) {
        if node.unsafety.is_some() {
            self.push_safety("unsafe", node.trait_token.span, "unsafe trait");
        }
        visit::visit_item_trait(self, node);
    }

    fn visit_item_foreign_mod(&mut self, node: &'ast ItemForeignMod) {
        if node.unsafety.is_some() {
            self.push_safety("unsafe", node.abi.extern_token.span, "unsafe extern");
        }
        visit::visit_item_foreign_mod(self, node);
    }

    fn visit_expr_unsafe(&mut self, node: &'ast ExprUnsafe) {
        self.push_safety("unsafe", node.unsafe_token.span, "unsafe block");
        visit::visit_expr_unsafe(self, node);
    }

    fn visit_expr_method_call(&mut self, node: &'ast ExprMethodCall) {
        if node.method == "unwrap" {
            self.push_safety("unwrap", node.method.span(), ".unwrap()");
        } else if node.method == "expect" {
            self.push_safety("expect", node.method.span(), ".expect()");
        }
        visit::visit_expr_method_call(self, node);
    }

    fn visit_block(&mut self, block: &'ast Block) {
        if self.in_test {
            visit::visit_block(self, block);
            return;
        }
        self.bindings.push(collect_block_bindings(block));
        visit::visit_block(self, block);
        self.bindings.pop();
    }

    fn visit_expr_lit(&mut self, node: &'ast ExprLit) {
        if !self.in_test
            && let Lit::Str(lit) = &node.lit
        {
            let start = lit.span().start();
            self.scan.strings.push(RustStringLit {
                value: lit.value(),
                line: start.line,
                col: start.column + 1,
            });
        }
    }

    fn visit_macro(&mut self, mac: &'ast Macro) {
        let last_seg = mac.path.segments.last();
        if last_seg.is_some_and(|seg| seg.ident == "panic") {
            self.push_safety("panic", mac.bang_token.span, "panic!()");
        }
        if last_seg.is_some_and(|seg| seg.ident == "rsx") && !self.in_test {
            let saved_len = self.bindings.len();
            scan_rsx_tokens(mac.tokens.clone(), self.scan, &mut self.bindings, false);
            self.bindings.truncate(saved_len);
            return;
        }
        if !self.in_test {
            scan_macro_strings(mac.tokens.clone(), self.scan);
        }
    }
}

pub(crate) fn collect_block_bindings(block: &Block) -> BTreeMap<String, Vec<String>> {
    let mut scope = BTreeMap::new();
    for stmt in &block.stmts {
        if let Stmt::Local(local) = stmt
            && let Some(init) = &local.init
            && let Some(name) = extract_local_ident(&local.pat)
        {
            let mut lits = Vec::new();
            collect_expr_strings(&init.expr, &mut lits);
            if !lits.is_empty() {
                scope.insert(name, lits);
            }
        }
    }
    scope
}

fn has_test_attr(attrs: &[Attribute]) -> bool {
    for attr in attrs {
        let Some(last) = attr.path().segments.last() else {
            continue;
        };
        if last.ident == "test" {
            return true;
        }
        if last.ident == "cfg"
            && let Ok(tokens) = attr.meta.require_list()
        {
            let text = tokens.tokens.to_string();
            if text == "test"
                || text
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|t| t == "test")
            {
                return true;
            }
        }
    }
    false
}

fn extract_local_ident(pat: &Pat) -> Option<String> {
    match pat {
        Pat::Ident(pi) => Some(pi.ident.to_string()),
        Pat::Type(pt) => extract_local_ident(&pt.pat),
        _ => None,
    }
}

fn collect_expr_strings(expr: &Expr, out: &mut Vec<String>) {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(s), ..
        }) => out.push(s.value()),
        Expr::Array(arr) => arr.elems.iter().for_each(|e| collect_expr_strings(e, out)),
        Expr::Reference(ExprReference { expr, .. }) => collect_expr_strings(expr, out),
        Expr::Call(ExprCall { args, .. }) => args.iter().for_each(|a| collect_expr_strings(a, out)),
        Expr::MethodCall(mc) => collect_expr_strings(&mc.receiver, out),
        Expr::If(ExprIf {
            then_branch,
            else_branch,
            ..
        }) => {
            for stmt in &then_branch.stmts {
                if let Stmt::Expr(e, _) = stmt {
                    collect_expr_strings(e, out);
                }
            }
            if let Some((_, else_expr)) = else_branch {
                collect_expr_strings(else_expr, out);
            }
        }
        Expr::Match(m) => m
            .arms
            .iter()
            .for_each(|a| collect_expr_strings(&a.body, out)),
        Expr::Paren(p) => collect_expr_strings(&p.expr, out),
        Expr::Block(b) => {
            for stmt in &b.block.stmts {
                if let Stmt::Expr(e, _) = stmt {
                    collect_expr_strings(e, out);
                }
            }
        }
        _ => {}
    }
}

fn scan_macro_strings(tokens: TokenStream, scan: &mut RustScan) {
    for tt in tokens {
        match tt {
            TokenTree::Literal(lit) => {
                let raw = lit.to_string();
                if (raw.starts_with('"') || raw.starts_with("r\"") || raw.starts_with("r#"))
                    && let Ok(Lit::Str(s)) = syn::parse_str::<Lit>(&raw)
                {
                    let start = lit.span().start();
                    scan.strings.push(RustStringLit {
                        value: s.value(),
                        line: start.line,
                        col: start.column + 1,
                    });
                }
            }
            TokenTree::Group(g) => scan_macro_strings(g.stream(), scan),
            _ => {}
        }
    }
}
