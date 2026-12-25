//! Rules `IT001` (raw colors), `IT002` (raw dimensions), `IT007` (approved tokens/classes),
//! and `IT009` (legacy unprefixed variables).

use std::collections::BTreeSet;

use crate::model::{LintRuleId, Severity, Violation};
use crate::rules::RuleContext;
use crate::rules::tokens_checks::{
    check_dimension_decl, check_markup_classes, check_var_definition, check_var_ref, has_raw_color,
    truncate,
};
use crate::scan::css::{
    CssDocument, extract_it_classes, extract_var_refs, parse_inline_declarations,
};
use crate::scan::rust::RustScan;
use crate::scan::web::{HtmlScan, ScriptScan};

/// Runs `IT001`, `IT002`, `IT007`, and `IT009` on a parsed CSS document.
pub(crate) fn check_css_tokens(
    ctx: &RuleContext<'_>,
    rel: &str,
    doc: &CssDocument,
    out: &mut Vec<Violation>,
) {
    let check_colors = !ctx.config.is_color_allowed(rel);
    let check_dims = !ctx.config.is_layout_allowed(rel);
    let is_token_or_domain = ctx.config.is_token_file(rel) || ctx.config.is_domain_allowed(rel);

    for decl in &doc.declarations {
        if check_colors && has_raw_color(&decl.value) {
            ctx.emit(
                out,
                LintRuleId::It001,
                Severity::Error,
                rel,
                decl.line,
                decl.col,
                format!("raw color literal in '{}: {}'", decl.property, decl.value),
                Some(format!("{}: {};", decl.property, decl.value)),
            );
        }
        if check_dims {
            check_dimension_decl(ctx, rel, decl, out);
        }
        if decl.property.starts_with("--") && !is_token_or_domain {
            check_var_definition(ctx, rel, decl, out);
        }
        for var_name in extract_var_refs(&decl.value) {
            check_var_ref(ctx, rel, &var_name, &doc.var_defs, decl.line, decl.col, out);
        }
    }

    for sel in &doc.selectors {
        for cls in extract_it_classes(&sel.selector) {
            if !ctx.defined_classes.contains(cls.as_str()) {
                ctx.emit(
                    out,
                    LintRuleId::It007,
                    Severity::Error,
                    rel,
                    sel.line,
                    sel.col,
                    format!("unregistered '.{cls}' class (not in DEFINED_IT_CLASSES)"),
                    Some(sel.selector.clone()),
                );
            }
        }
    }
}

/// Runs `IT001` and `IT002` on non-test Rust string literals and RSX inline `style:` attrs.
pub(crate) fn check_rust_tokens(
    ctx: &RuleContext<'_>,
    rel: &str,
    scan: &RustScan,
    out: &mut Vec<Violation>,
) {
    let check_colors = !ctx.config.is_color_allowed(rel);
    let check_dims = !ctx.config.is_layout_allowed(rel);
    let empty_defs = BTreeSet::new();

    if check_colors {
        for s in &scan.strings {
            if has_raw_color(&s.value) {
                let snip = truncate(&s.value);
                ctx.emit(
                    out,
                    LintRuleId::It001,
                    Severity::Error,
                    rel,
                    s.line,
                    s.col,
                    format!("raw color literal in Rust string '{snip}'"),
                    Some(snip),
                );
            }
        }
    }

    for elem in &scan.elements {
        for attr in &elem.attrs {
            if attr.name == "style" {
                for raw in &attr.value_literals {
                    for decl in parse_inline_declarations(raw, attr.line, attr.col) {
                        if check_dims {
                            check_dimension_decl(ctx, rel, &decl, out);
                        }
                        for var_name in extract_var_refs(&decl.value) {
                            check_var_ref(
                                ctx,
                                rel,
                                &var_name,
                                &empty_defs,
                                decl.line,
                                decl.col,
                                out,
                            );
                        }
                    }
                }
            } else if attr.name == "class" {
                check_markup_classes(ctx, rel, &attr.value_literals, attr.line, attr.col, out);
            }
        }
    }
}

/// Runs token checks on HTML `<style>` blocks, inline `style="..."`, and `class="..."`.
pub(crate) fn check_html_tokens(
    ctx: &RuleContext<'_>,
    rel: &str,
    scan: &HtmlScan,
    out: &mut Vec<Violation>,
) {
    for doc in &scan.style_blocks {
        check_css_tokens(ctx, rel, doc, out);
    }
    let check_colors = !ctx.config.is_color_allowed(rel);
    let check_dims = !ctx.config.is_layout_allowed(rel);
    let empty_defs = BTreeSet::new();
    for decl in &scan.inline_styles {
        if check_colors && has_raw_color(&decl.value) {
            ctx.emit(
                out,
                LintRuleId::It001,
                Severity::Error,
                rel,
                decl.line,
                decl.col,
                format!(
                    "raw color literal in inline style '{}: {}'",
                    decl.property, decl.value
                ),
                Some(format!("{}: {}", decl.property, decl.value)),
            );
        }
        if check_dims {
            check_dimension_decl(ctx, rel, decl, out);
        }
        for var_name in extract_var_refs(&decl.value) {
            check_var_ref(ctx, rel, &var_name, &empty_defs, decl.line, decl.col, out);
        }
    }
    for tag in &scan.tags {
        if let Some(cls_val) = tag.attr("class") {
            let vals = vec![cls_val.to_string()];
            check_markup_classes(ctx, rel, &vals, tag.line, tag.col, out);
        }
    }
}

/// Runs token checks on TS/JS `.style.*` assignments, string literals, and template markup.
pub(crate) fn check_script_tokens(
    ctx: &RuleContext<'_>,
    rel: &str,
    scan: &ScriptScan,
    out: &mut Vec<Violation>,
) {
    let check_colors = !ctx.config.is_color_allowed(rel);
    let check_dims = !ctx.config.is_layout_allowed(rel);
    let empty_defs = BTreeSet::new();

    for decl in &scan.style_decls {
        if check_colors && has_raw_color(&decl.value) {
            ctx.emit(
                out,
                LintRuleId::It001,
                Severity::Error,
                rel,
                decl.line,
                decl.col,
                format!(
                    "raw color literal in script style '{}: {}'",
                    decl.property, decl.value
                ),
                Some(format!("{}: {}", decl.property, decl.value)),
            );
        }
        if check_dims {
            check_dimension_decl(ctx, rel, decl, out);
        }
        for var_name in extract_var_refs(&decl.value) {
            check_var_ref(ctx, rel, &var_name, &empty_defs, decl.line, decl.col, out);
        }
    }

    for span in &scan.strings {
        if check_colors && has_raw_color(&span.text) {
            let snip = truncate(&span.text);
            ctx.emit(
                out,
                LintRuleId::It001,
                Severity::Error,
                rel,
                span.line,
                span.col,
                format!("raw color literal in script string '{snip}'"),
                Some(snip),
            );
        }
        for var_name in extract_var_refs(&span.text) {
            check_var_ref(ctx, rel, &var_name, &empty_defs, span.line, span.col, out);
        }
    }

    for tag in &scan.tags {
        if let Some(cls_val) = tag.attr("class") {
            let vals = vec![cls_val.to_string()];
            check_markup_classes(ctx, rel, &vals, tag.line, tag.col, out);
        }
    }
}
