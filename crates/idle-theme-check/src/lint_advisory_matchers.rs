//! Selector, markup, RSX, and script pattern matchers for advisory rules `IT013`-`IT016`.

use crate::lint_advisory_suppress::emit_adv;
use crate::model::{LintRuleId, Violation};
use crate::rules::RuleContext;
use crate::scan::css::CssDocument;
use crate::scan::rust::RsxElement;
use crate::scan::web::HtmlTag;

pub(crate) const LEGACY_STACKED_BTN_CLASSES: &[&str] = &[
    "btn",
    "btn-primary",
    "btn-secondary",
    "btn-danger",
    "btn-ghost",
    "btn-sm",
    "btn-xs",
    "btn-default",
];

pub(crate) const BANNED_OVERLAY_CLASSES: &[(&str, &str)] = &[
    ("modal-scrim", "ItModal"),
    ("modal-backdrop", "ItModal"),
    ("info-tip-popover", "ItInfoTip"),
    ("slide-confirm-track", "ItSlideToConfirm"),
];

pub(crate) const LEGACY_DATA_ATTRS: &[(&str, &str, &str)] = &[
    ("data-glass", "data_glass", "glass"),
    ("data-glow", "data_glow", "glow"),
    ("data-corners", "data_corners", "corners"),
    ("data-density", "data_density", "density"),
];

const HTML_VOID_TAGS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

pub(crate) fn check_css_doc_advisory(
    ctx: &RuleContext<'_>,
    rel: &str,
    lines: &[&str],
    doc: &CssDocument,
    out: &mut Vec<Violation>,
) {
    for sel in &doc.selectors {
        if has_stacked_btn_in_selector(&sel.selector) {
            emit_adv(
                ctx,
                out,
                lines,
                LintRuleId::It013,
                rel,
                sel.line,
                sel.col,
                "stacked legacy '.btn' selector alongside '.it-btn'; use pure '.it-btn' modifiers",
                Some(sel.selector.clone()),
            );
        }
        for &(cls, repl) in BANNED_OVERLAY_CLASSES {
            if selector_has_class(&sel.selector, cls) {
                let msg = format!(
                    "app-local overlay class '.{cls}' duplicates canonical {repl} in idle-theme"
                );
                emit_adv(
                    ctx,
                    out,
                    lines,
                    LintRuleId::It014,
                    rel,
                    sel.line,
                    sel.col,
                    &msg,
                    Some(sel.selector.clone()),
                );
            }
        }
        for &(attr, _, _) in LEGACY_DATA_ATTRS {
            if selector_has_attr(&sel.selector, attr) {
                let msg = format!(
                    "legacy attribute selector '[{attr}]' duplicates '[data-it-{}]' from ItThemeProvider",
                    &attr[5..]
                );
                emit_adv(
                    ctx,
                    out,
                    lines,
                    LintRuleId::It016,
                    rel,
                    sel.line,
                    sel.col,
                    &msg,
                    Some(sel.selector.clone()),
                );
            }
        }
    }
}

pub(crate) fn check_html_tags_advisory(
    ctx: &RuleContext<'_>,
    rel: &str,
    lines: &[&str],
    tags: &[HtmlTag],
    out: &mut Vec<Violation>,
) {
    let mut stack: Vec<(String, bool)> = Vec::new();
    for tag in tags {
        if tag.name.is_empty() {
            continue;
        }
        if let Some(close_name) = tag.name.strip_prefix('/') {
            if let Some(pos) = stack.iter().rposition(|(n, _)| n == close_name) {
                stack.truncate(pos);
            }
            continue;
        }
        let classes = tag
            .attr("class")
            .map(|v| v.split_whitespace().map(str::to_string).collect::<Vec<_>>())
            .unwrap_or_default();
        if has_stacked_btn_tokens(&classes) {
            emit_adv(
                ctx,
                out,
                lines,
                LintRuleId::It013,
                rel,
                tag.line,
                tag.col,
                "stacked legacy button class alongside 'it-btn'; use pure '.it-btn' modifiers",
                Some(classes.join(" ")),
            );
        }
        if tag.name == "select" && !stack.iter().any(|(_, w)| *w) {
            emit_adv(
                ctx,
                out,
                lines,
                LintRuleId::It015,
                rel,
                tag.line,
                tag.col,
                "bare <select> missing '.it-select-wrap'; wrap in '.it-select-wrap'",
                Some("<select>".to_string()),
            );
        }
        for &(attr, _, ds) in LEGACY_DATA_ATTRS {
            if tag.attr(attr).is_some() {
                let msg = format!(
                    "legacy attribute '{attr}' duplicates 'data-it-{ds}' from ItThemeProvider"
                );
                emit_adv(
                    ctx,
                    out,
                    lines,
                    LintRuleId::It016,
                    rel,
                    tag.line,
                    tag.col,
                    &msg,
                    Some(attr.to_string()),
                );
            }
        }
        if !HTML_VOID_TAGS.contains(&tag.name.as_str()) {
            let wraps = classes.iter().any(|c| c == "it-select-wrap");
            stack.push((tag.name.clone(), wraps));
        }
    }
}

pub(crate) fn has_stacked_btn_tokens(classes: &[String]) -> bool {
    classes.iter().any(|c| c == "it-btn")
        && classes
            .iter()
            .any(|c| LEGACY_STACKED_BTN_CLASSES.contains(&c.as_str()))
}

pub(crate) fn has_stacked_btn_in_selector(selector: &str) -> bool {
    selector.split([' ', '>', '+', '~', ',']).any(|seg| {
        selector_has_class(seg, "it-btn")
            && LEGACY_STACKED_BTN_CLASSES
                .iter()
                .any(|cls| selector_has_class(seg, cls))
    })
}

pub(crate) fn selector_has_class(selector: &str, name: &str) -> bool {
    let mut rest = selector;
    while let Some(dot) = rest.find('.') {
        let after = &rest[dot + 1..];
        let tok: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if tok == name {
            return true;
        }
        rest = after;
    }
    false
}

pub(crate) fn selector_has_attr(selector: &str, attr: &str) -> bool {
    let mut rest = selector;
    while let Some(open) = rest.find('[') {
        let after = rest[open + 1..].trim_start();
        if let Some(tail) = after.strip_prefix(attr)
            && tail.chars().next().is_some_and(|c| {
                matches!(c, ']' | '=' | '~' | '|' | '^' | '$' | '*') || c.is_whitespace()
            })
        {
            return true;
        }
        rest = after;
    }
    false
}

pub(crate) fn has_script_legacy_attr(line: &str, attr: &str, ds: &str) -> bool {
    let matched_method = [
        "setAttribute(",
        "removeAttribute(",
        "getAttribute(",
        "hasAttribute(",
    ]
    .iter()
    .any(|m| {
        line.find(m).is_some_and(|p| {
            let args = line[p + m.len()..].trim_start();
            args.starts_with(&format!("\"{attr}\"")) || args.starts_with(&format!("'{attr}'"))
        })
    });
    if matched_method {
        return true;
    }
    let needle = format!(".dataset.{ds}");
    let mut rest = line;
    while let Some(pos) = rest.find(&needle) {
        let after = &rest[pos + needle.len()..];
        if !after
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return true;
        }
        rest = after;
    }
    false
}

pub(crate) fn collect_rsx_classes(elem: &RsxElement) -> Vec<String> {
    elem.attrs
        .iter()
        .filter(|a| a.name == "class")
        .flat_map(|a| a.value_literals.iter())
        .flat_map(|v| {
            v.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
                .filter(|t| !t.is_empty())
                .map(str::to_string)
        })
        .collect()
}

pub(crate) fn html_tag_has_class(tag: &HtmlTag, needle: &str) -> bool {
    tag.attr("class")
        .is_some_and(|v| v.split_whitespace().any(|t| t == needle))
}
