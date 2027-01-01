//! Google M3 / WCAG 2.2 / WAI-ARIA APG / Apple HIG enforcement rules (`IT018`–`IT021`).

use crate::model::{LintRuleId, Severity, Violation};
use crate::rules::RuleContext;
use crate::scan::css::{CssDeclaration, CssDocument};
use crate::scan::rust::{RustScan, is_test_path};
use crate::scan::web::HtmlScan;

const PHYSICAL_DIR_PROPS: &[&str] = &[
    "padding-left",
    "padding-right",
    "margin-left",
    "margin-right",
    "border-left",
    "border-right",
    "border-left-width",
    "border-right-width",
    "border-left-style",
    "border-right-style",
    "border-left-color",
    "border-right-color",
    "border-top-left-radius",
    "border-top-right-radius",
    "border-bottom-left-radius",
    "border-bottom-right-radius",
];

pub(crate) const INTERACTIVE_STATES: &[&str] = &[
    ":hover",
    ":active",
    ".is-active",
    ".is-selected",
    ".is-checked",
    ".is-armed",
    ".is-dragging",
    ".is-recording",
    "[aria-checked=\"true\"]",
    "[aria-selected=\"true\"]",
    "[aria-pressed=\"true\"]",
];

pub(crate) const SHADOW_EXEMPT_SUBSTRINGS: &[&str] = &[
    "::before",
    "::after",
    ".it-switch-thumb",
    ".it-dot",
    ".it-badge",
    ".it-avatar",
    ".it-progress",
    ".it-level-meter",
    ".it-modal",
    ".it-popover",
    ".it-toast",
    ".it-tooltip",
    ".it-context-menu",
    ".it-drawer",
    ".it-banner",
    ".it-strip",
    ".it-empty",
    ".it-error-state",
    ".it-skeleton",
    ".it-spinner",
    ".it-slider-detent",
    ".it-theme-card-strip",
    ".it-inline-confirm",
    ".it-list-row",
    ".it-nav-item",
    ".studio-workspace",
    ".it-swatch-dot",
];

const NON_INTERACTIVE_TAGS: &[&str] = &[
    "div", "span", "li", "section", "article", "tr", "td", "p", "header", "footer",
];

const NON_BUTTON_ROLES: &[&str] = &[
    "dialog",
    "alertdialog",
    "menu",
    "tooltip",
    "none",
    "presentation",
];

fn line_suppressed(lines: &[&str], line: usize, rule: LintRuleId) -> bool {
    let needle = format!("idle-theme-allow: {}", rule.as_str());
    let cur = line
        .checked_sub(1)
        .and_then(|i| lines.get(i))
        .is_some_and(|l| l.contains(&needle));
    let prev = line
        .checked_sub(2)
        .and_then(|i| lines.get(i))
        .is_some_and(|l| l.contains(&needle));
    cur || prev
}

/// Checks CSS declarations against `IT018` (focus outline), `IT019` (logical props), and `IT021` (focus-visible shadow guard).
pub(crate) fn check_css_standards(
    ctx: &RuleContext<'_>,
    rel: &str,
    raw_text: &str,
    doc: &CssDocument,
    out: &mut Vec<Violation>,
) {
    let lines: Vec<&str> = raw_text.lines().collect();
    let skip_logical = ctx.config.is_token_file(rel)
        || ctx.config.is_layout_allowed(rel)
        || rel.ends_with("legacy_aliases.css");

    for decl in &doc.declarations {
        check_it018(ctx, rel, &lines, decl, out);
        if !skip_logical {
            check_it019(ctx, rel, &lines, decl, out);
        }
        check_it021(ctx, rel, &lines, decl, out);
    }
}

fn check_it018(
    ctx: &RuleContext<'_>,
    rel: &str,
    lines: &[&str],
    decl: &CssDeclaration,
    out: &mut Vec<Violation>,
) {
    let is_focus_sel = decl
        .selectors
        .iter()
        .any(|s| s.contains(":focus-visible") || s.contains(":focus"));
    if !is_focus_sel {
        return;
    }
    let val = decl.value.trim().to_ascii_lowercase();
    let strips_outline = (decl.property == "outline"
        && (val == "none" || val == "0" || val == "0px"))
        || (decl.property == "outline-width" && (val == "0" || val == "0px"));
    if strips_outline && !line_suppressed(lines, decl.line, LintRuleId::It018) {
        ctx.emit(
            out,
            LintRuleId::It018,
            Severity::Warning,
            rel,
            decl.line,
            decl.col,
            "do not strip focus outline on :focus/:focus-visible; use 'outline: 2px solid transparent' for forced-colors safety".to_string(),
            Some(format!("{}: {}", decl.property, decl.value)),
        );
    }
}

fn check_it019(
    ctx: &RuleContext<'_>,
    rel: &str,
    lines: &[&str],
    decl: &CssDeclaration,
    out: &mut Vec<Violation>,
) {
    if decl.selectors.iter().any(|s| s.contains("[dir=\"rtl\"]")) {
        return;
    }
    let val = decl.value.trim().to_ascii_lowercase();
    let bad = PHYSICAL_DIR_PROPS.contains(&decl.property.as_str())
        || (decl.property == "text-align" && (val == "left" || val == "right"));
    if bad && !line_suppressed(lines, decl.line, LintRuleId::It019) {
        ctx.emit(
            out,
            LintRuleId::It019,
            Severity::Warning,
            rel,
            decl.line,
            decl.col,
            format!(
                "use CSS logical properties instead of physical '{}: {}' for RTL compliance",
                decl.property, decl.value
            ),
            Some(format!("{}: {}", decl.property, decl.value)),
        );
    }
}

fn check_it021(
    ctx: &RuleContext<'_>,
    rel: &str,
    lines: &[&str],
    decl: &CssDeclaration,
    out: &mut Vec<Violation>,
) {
    if decl.property != "box-shadow" {
        return;
    }
    let val = decl.value.to_ascii_lowercase();
    if val.contains("var(--it-focus-ring)") || val.contains("inset 0 0 0 2px") {
        return;
    }
    for sel in &decl.selectors {
        if sel.contains(":focus-visible") || sel.contains(":not(:focus-visible)") {
            continue;
        }
        if !INTERACTIVE_STATES.iter().any(|st| sel.contains(st)) {
            continue;
        }
        if SHADOW_EXEMPT_SUBSTRINGS.iter().any(|ex| sel.contains(ex)) {
            continue;
        }
        if !line_suppressed(lines, decl.line, LintRuleId::It021) {
            ctx.emit(
                out,
                LintRuleId::It021,
                Severity::Warning,
                rel,
                decl.line,
                decl.col,
                "interactive box-shadow rule must include ':not(:focus-visible)' or preserve var(--it-focus-ring)".to_string(),
                Some(sel.clone()),
            );
            break;
        }
    }
}

fn find_attr<'a>(
    elem: &'a crate::scan::rust::RsxElement,
    name: &str,
) -> Option<&'a crate::scan::rust::RsxAttr> {
    elem.attrs.iter().find(|a| a.name == name)
}

fn attr_lit<'a>(elem: &'a crate::scan::rust::RsxElement, name: &str) -> Option<&'a str> {
    find_attr(elem, name)?
        .value_literals
        .first()
        .map(String::as_str)
}

/// Checks Rust/RSX elements against `IT020` (keyboard activation parity, tabindex, aria-disabled).
pub(crate) fn check_rust_standards(
    ctx: &RuleContext<'_>,
    rel: &str,
    raw_text: &str,
    scan: &RustScan,
    out: &mut Vec<Violation>,
) {
    if is_test_path(rel) {
        return;
    }
    let lines: Vec<&str> = raw_text.lines().collect();
    for elem in &scan.elements {
        let tag = elem.tag.as_str();
        let role = attr_lit(elem, "role").map(str::trim).unwrap_or("");
        let aria_hidden = attr_lit(elem, "aria_hidden") == Some("true")
            || attr_lit(elem, "aria-hidden") == Some("true");
        let class_val = attr_lit(elem, "class").unwrap_or("");

        if let Some(tab) = find_attr(elem, "tabindex")
            && let Some(raw_val) = tab.value_literals.first()
            && let Ok(n) = raw_val.trim().parse::<i32>()
            && n > 0
            && !line_suppressed(&lines, tab.line, LintRuleId::It020)
        {
            ctx.emit(
                out,
                LintRuleId::It020,
                Severity::Warning,
                rel,
                tab.line,
                tab.col,
                format!("positive tabindex='{n}' breaks natural focus order (WCAG 2.4.3); use '0' or '-1'"),
                Some(format!("tabindex: \"{n}\"")),
            );
        }

        if matches!(tag, "div" | "span")
            && role.is_empty()
            && let Some(ad) =
                find_attr(elem, "aria_disabled").or_else(|| find_attr(elem, "aria-disabled"))
            && !line_suppressed(&lines, ad.line, LintRuleId::It020)
        {
            ctx.emit(
                out,
                LintRuleId::It020,
                Severity::Warning,
                rel,
                ad.line,
                ad.col,
                format!("prohibited aria-disabled on roleless <{tag}>; move to native control or add interactive role"),
                Some(ad.name.clone()),
            );
        }

        if NON_INTERACTIVE_TAGS.contains(&tag)
            && !aria_hidden
            && !class_val.contains("backdrop")
            && !NON_BUTTON_ROLES.contains(&role)
            && let Some(onclick) = find_attr(elem, "onclick")
            && find_attr(elem, "onkeydown").is_none()
            && find_attr(elem, "onkeyup").is_none()
        {
            let line = onclick.line;
            let is_propagation_guard = onclick.raw_value.contains("stop_propagation");
            if !is_propagation_guard && !line_suppressed(&lines, line, LintRuleId::It020) {
                ctx.emit(
                    out,
                    LintRuleId::It020,
                    Severity::Warning,
                    rel,
                    line,
                    elem.col,
                    format!("clickable <{tag}> lacks keyboard handler (onkeydown/onkeyup); use <button> or add role + Enter/Space handler"),
                    Some(format!("{tag} {{ onclick: ... }}")),
                );
            }
        }
    }
}

/// Checks HTML tags against `IT020` (positive tabindex, roleless aria-disabled, clickable non-interactive tags).
pub(crate) fn check_html_standards(
    ctx: &RuleContext<'_>,
    rel: &str,
    raw_text: &str,
    scan: &HtmlScan,
    out: &mut Vec<Violation>,
) {
    for doc in &scan.style_blocks {
        check_css_standards(ctx, rel, raw_text, doc, out);
    }
    let lines: Vec<&str> = raw_text.lines().collect();
    for tag in &scan.tags {
        let name = tag.name.as_str();
        let role = tag.attr("role").unwrap_or("").trim();
        let aria_hidden = tag.attr("aria-hidden") == Some("true");
        let class_val = tag.attr("class").unwrap_or("");
        if let Some(raw_tab) = tag.attr("tabindex")
            && let Ok(n) = raw_tab.trim().parse::<i32>()
            && n > 0
            && !line_suppressed(&lines, tag.line, LintRuleId::It020)
        {
            ctx.emit(
                out,
                LintRuleId::It020,
                Severity::Warning,
                rel,
                tag.line,
                tag.col,
                format!("positive tabindex='{n}' breaks natural focus order (WCAG 2.4.3)"),
                Some(format!("tabindex=\"{n}\"")),
            );
        }
        if matches!(name, "div" | "span")
            && role.is_empty()
            && tag.attr("aria-disabled").is_some()
            && !line_suppressed(&lines, tag.line, LintRuleId::It020)
        {
            ctx.emit(
                out,
                LintRuleId::It020,
                Severity::Warning,
                rel,
                tag.line,
                tag.col,
                format!("prohibited aria-disabled on roleless <{name}>"),
                Some(name.to_string()),
            );
        }
        if NON_INTERACTIVE_TAGS.contains(&name)
            && !aria_hidden
            && !class_val.contains("backdrop")
            && !NON_BUTTON_ROLES.contains(&role)
            && tag.attr("onclick").is_some()
            && tag.attr("onkeydown").is_none()
            && tag.attr("onkeyup").is_none()
            && !line_suppressed(&lines, tag.line, LintRuleId::It020)
        {
            ctx.emit(
                out,
                LintRuleId::It020,
                Severity::Warning,
                rel,
                tag.line,
                tag.col,
                format!("clickable <{name}> lacks keyboard handler (onkeydown/onkeyup)"),
                Some(name.to_string()),
            );
        }
    }
}
