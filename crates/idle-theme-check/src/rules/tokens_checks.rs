//! Low-level color, dimension, variable, and `.it-*` class checks shared by `rules::tokens`.

use std::borrow::Cow;
use std::collections::BTreeSet;

use idle_theme_css::LEGACY_UNPREFIXED_PREFIXES;

use crate::config::LegacyStage;
use crate::model::{LintRuleId, Severity, Violation};
use crate::rules::RuleContext;
use crate::scan::css::CssDeclaration;

pub(crate) fn check_var_definition(
    ctx: &RuleContext<'_>,
    rel: &str,
    decl: &CssDeclaration,
    out: &mut Vec<Violation>,
) {
    let name = decl.property.as_str();
    if ctx.is_defined_var(name) || ctx.config.is_var_allowed(name) {
        return;
    }
    if ctx.is_known_legacy_var(name) {
        ctx.emit(
            out,
            LintRuleId::It009,
            legacy_severity(ctx.config.legacy_stage),
            rel,
            decl.line,
            decl.col,
            format!("legacy unprefixed variable definition '{name}'"),
            Some(format!("{name}: {};", decl.value)),
        );
    } else if name.starts_with("--it-")
        || LEGACY_UNPREFIXED_PREFIXES
            .iter()
            .any(|p| name.starts_with(p))
    {
        ctx.emit(
            out,
            LintRuleId::It007,
            Severity::Error,
            rel,
            decl.line,
            decl.col,
            format!("unapproved custom property definition '{name}'"),
            Some(format!("{name}: {};", decl.value)),
        );
    }
}

pub(crate) fn check_var_ref(
    ctx: &RuleContext<'_>,
    rel: &str,
    var_name: &str,
    local_defs: &BTreeSet<String>,
    line: usize,
    col: usize,
    out: &mut Vec<Violation>,
) {
    let is_local_domain = local_defs.contains(var_name)
        && (ctx.config.is_domain_allowed(rel) || ctx.config.is_token_file(rel));
    if ctx.is_defined_var(var_name) || ctx.config.is_var_allowed(var_name) || is_local_domain {
        return;
    }
    if var_name.starts_with("--it-") {
        ctx.emit(
            out,
            LintRuleId::It007,
            Severity::Error,
            rel,
            line,
            col,
            format!("undefined token 'var({var_name})'"),
            None,
        );
        return;
    }
    if LEGACY_UNPREFIXED_PREFIXES
        .iter()
        .any(|p| var_name.starts_with(p))
    {
        if ctx.is_known_legacy_var(var_name) {
            ctx.emit(
                out,
                LintRuleId::It009,
                legacy_severity(ctx.config.legacy_stage),
                rel,
                line,
                col,
                format!("legacy unprefixed variable 'var({var_name})'"),
                None,
            );
        } else {
            ctx.emit(
                out,
                LintRuleId::It007,
                Severity::Error,
                rel,
                line,
                col,
                format!("unknown or unallowlisted variable 'var({var_name})'"),
                None,
            );
        }
        return;
    }
    ctx.emit(
        out,
        LintRuleId::It007,
        Severity::Error,
        rel,
        line,
        col,
        format!("unallowlisted variable 'var({var_name})'"),
        None,
    );
}

pub(crate) fn check_markup_class_value(
    ctx: &RuleContext<'_>,
    rel: &str,
    raw: &str,
    line: usize,
    col: usize,
    out: &mut Vec<Violation>,
) {
    for tok in raw.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_') {
        if tok.starts_with("it-") && tok.len() > 3 && !ctx.is_defined_class(tok) {
            ctx.emit(
                out,
                LintRuleId::It007,
                Severity::Error,
                rel,
                line,
                col,
                format!("unapproved '.{tok}' class (not in DEFINED_IT_CLASSES)"),
                Some(raw.to_string()),
            );
        }
    }
}

pub(crate) fn check_markup_classes(
    ctx: &RuleContext<'_>,
    rel: &str,
    values: &[String],
    line: usize,
    col: usize,
    out: &mut Vec<Violation>,
) {
    for raw in values {
        check_markup_class_value(ctx, rel, raw, line, col, out);
    }
}

pub(crate) fn check_dimension_decl(
    ctx: &RuleContext<'_>,
    rel: &str,
    decl: &CssDeclaration,
    out: &mut Vec<Violation>,
) {
    let prop = decl.property.as_str();
    let is_z = prop == "z-index";
    let is_checked =
        is_z || matches!(
            prop,
            "gap" | "row-gap" | "column-gap" | "border-radius" | "font-size" | "margin" | "padding"
        ) || (prop.starts_with("border-") && prop.ends_with("-radius"))
            || prop.starts_with("margin-")
            || prop.starts_with("padding-");
    if !is_checked {
        return;
    }

    let stripped = strip_tokenized_calls(&decl.value);
    for tok in stripped.split_whitespace() {
        if is_z {
            let clean = tok.trim_matches(',');
            if clean != "0" && !clean.is_empty() && clean.parse::<i32>().is_ok() {
                emit_dim_violation(ctx, rel, decl, clean, out);
            }
            continue;
        }
        let allowed = tok.eq_ignore_ascii_case("0")
            || tok.eq_ignore_ascii_case("0px")
            || tok.eq_ignore_ascii_case("0rem")
            || tok.eq_ignore_ascii_case("1px")
            || tok.eq_ignore_ascii_case("999px")
            || tok.eq_ignore_ascii_case("50%")
            || tok.eq_ignore_ascii_case("100%")
            || tok.eq_ignore_ascii_case("auto")
            || tok.eq_ignore_ascii_case("inherit")
            || tok.eq_ignore_ascii_case("initial")
            || tok.eq_ignore_ascii_case("unset")
            || tok.eq_ignore_ascii_case("none");
        if !allowed && (has_unit_number(tok, "px") || has_unit_number(tok, "rem")) {
            emit_dim_violation(ctx, rel, decl, tok, out);
        }
    }
}

fn emit_dim_violation(
    ctx: &RuleContext<'_>,
    rel: &str,
    decl: &CssDeclaration,
    token: &str,
    out: &mut Vec<Violation>,
) {
    ctx.emit(
        out,
        LintRuleId::It002,
        Severity::Error,
        rel,
        decl.line,
        decl.col,
        format!(
            "raw dimension literal '{token}' in '{}: {}'",
            decl.property, decl.value
        ),
        Some(format!("{}: {};", decl.property, decl.value)),
    );
}

fn strip_tokenized_calls(value: &str) -> Cow<'_, str> {
    if !value.contains("var(") && !value.contains("calc(") {
        return Cow::Borrowed(value);
    }
    let bytes = value.as_bytes();
    let mut out = String::with_capacity(value.len());
    let mut i = 0usize;
    let mut copy_from = 0usize;
    while i < bytes.len() {
        let rest = &value[i..];
        let prefix_len = if rest.starts_with("var(") {
            4
        } else if rest.starts_with("calc(") {
            5
        } else {
            i += 1;
            continue;
        };
        let is_var = prefix_len == 4;
        let start = i + prefix_len;
        let mut depth = 1usize;
        let mut j = start;
        while j < bytes.len() && depth > 0 {
            if bytes[j] == b'(' {
                depth += 1;
            } else if bytes[j] == b')' {
                depth -= 1;
            }
            j += 1;
        }
        let end_inner = if depth == 0 { j.saturating_sub(1) } else { j };
        if is_var || value[start..end_inner].contains("var(--") {
            out.push_str(&value[copy_from..i]);
            out.push(' ');
            copy_from = j;
        }
        i = j;
    }
    out.push_str(&value[copy_from..]);
    Cow::Owned(out)
}

fn has_unit_number(token: &str, unit: &str) -> bool {
    let Some(split) = token.len().checked_sub(unit.len()) else {
        return false;
    };
    if !token.is_char_boundary(split) || !token[split..].eq_ignore_ascii_case(unit) {
        return false;
    }
    let num = &token[..split];
    !num.is_empty()
        && num
            .bytes()
            .all(|c| c.is_ascii_digit() || c == b'.' || c == b'-')
}

/// Returns `true` when `text` contains a raw CSS hex or functional color literal.
#[must_use]
pub(crate) fn has_raw_color(text: &str) -> bool {
    let bytes = text.as_bytes();
    for (idx, &b) in bytes.iter().enumerate() {
        if b == b'#' {
            let prev_ok = idx == 0
                || matches!(
                    bytes[idx - 1],
                    b' ' | b'\t' | b'\n' | b':' | b',' | b'(' | b'=' | b'"' | b'\''
                );
            let hex_len = bytes[idx + 1..]
                .iter()
                .take_while(|c| c.is_ascii_hexdigit())
                .count();
            let after_ok = idx + 1 + hex_len == bytes.len()
                || (!bytes[idx + 1 + hex_len].is_ascii_alphanumeric()
                    && bytes[idx + 1 + hex_len] != b'-'
                    && bytes[idx + 1 + hex_len] != b'_');
            if prev_ok && after_ok && matches!(hex_len, 3 | 4 | 6 | 8) {
                return true;
            }
        }
    }
    if !bytes.contains(&b'(') {
        return false;
    }
    let lower = text.to_ascii_lowercase();
    for func in ["rgb(", "rgba(", "hsl(", "hsla(", "oklch("] {
        let mut rest = lower.as_str();
        while let Some(pos) = rest.find(func) {
            let valid_prev = pos == 0
                || !rest[..pos]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
            let args_start = &rest[pos + func.len()..];
            if valid_prev
                && let Some(end) = args_start.find(')')
                && args_start[..end].chars().any(|c| c.is_ascii_digit())
            {
                return true;
            }
            rest = args_start;
        }
    }
    false
}

const fn legacy_severity(stage: LegacyStage) -> Severity {
    match stage {
        LegacyStage::Compat => Severity::Warning,
        LegacyStage::Strict => Severity::Error,
    }
}

pub(crate) fn truncate(s: &str) -> String {
    if s.chars().count() <= 64 {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(61).collect();
        out.push_str("...");
        out
    }
}
