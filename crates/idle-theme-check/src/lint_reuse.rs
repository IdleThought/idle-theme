//! Reuse-first advisory rule (`IT023`): flags app-local component reimplementations
//! across CSS, RSX, HTML, and TS/JS when canonical `It*` primitives cover 80-90% of the need.

use crate::lint_advisory_matchers::{collect_rsx_classes, selector_has_class};
use crate::lint_advisory_suppress::emit_adv;
use crate::model::{LintRuleId, Violation};
use crate::rules::RuleContext;
use crate::scan::css::CssDocument;
use crate::scan::rust::{RsxElement, RustScan};
use crate::scan::web::HtmlTag;

const APP_LOCAL_DUPLICATE_CLASSES: &[(&str, &str)] = &[
    ("custom-modal", "ItModal / ItConfirmModal"),
    ("app-modal", "ItModal / ItConfirmModal"),
    ("dialog-backdrop", "ItModal"),
    ("custom-drawer", "ItDrawer"),
    ("drawer-backdrop", "ItDrawer"),
    ("custom-tooltip", "ItTooltip"),
    ("tooltip-bubble", "ItTooltip"),
    ("custom-popover", "ItPopover"),
    ("popover-panel", "ItPopover"),
    ("custom-toast", "ItToast / ItToastStack"),
    ("toast-container", "ItToastStack"),
    ("custom-tabs", "ItTabBar"),
    ("tab-bar", "ItTabBar"),
    ("custom-switch", "ItSwitch"),
    ("toggle-switch", "ItSwitch"),
    ("custom-spinner", "ItSpinner"),
    ("loading-spinner", "ItSpinner"),
    ("custom-skeleton", "ItSkeleton"),
    ("skeleton-loader", "ItSkeleton"),
    ("empty-state", "ItEmptyState"),
    ("error-state", "ItEmptyState (Error variant)"),
    ("kpi-card", "ItKpiTile"),
    ("kpi-tile", "ItKpiTile"),
    ("status-badge", "ItBadge"),
    ("status-dot", "ItStatusDot"),
    ("segmented-control", "ItSegmented"),
    ("context-menu", "ItContextMenu"),
    ("confirm-modal", "ItConfirmModal"),
    ("confirm-dialog", "ItConfirmModal"),
    ("progress-bar", "ItProgressBar"),
    ("markdown-view", "ItMarkdownView"),
    ("markdown-body", "ItMarkdownView"),
    ("thinking-block", "ItThinkingBlock"),
    ("prompt-composer", "ItPromptComposer"),
    ("auto-scroll-pane", "ItAutoScrollPane"),
];

const ROLE_CANONICAL_CLASSES: &[(&str, &[&str], &str)] = &[
    ("tablist", &["it-tabs"], "ItTabBar"),
    ("switch", &["it-switch"], "ItSwitch"),
    ("progressbar", &["it-progress"], "ItProgressBar"),
    ("menu", &["it-context-menu"], "ItContextMenu"),
    (
        "dialog",
        &["it-modal", "it-drawer", "it-infotip-popover"],
        "ItModal / ItDrawer",
    ),
    ("alertdialog", &["it-modal"], "ItConfirmModal / ItModal"),
    (
        "tooltip",
        &["it-tooltip", "it-infotip-popover"],
        "ItTooltip / ItInfoTip",
    ),
];

const SCRIPT_ROLES: &[(&str, &[&str], &str)] = &[
    ("switch", &["it-switch"], "ItSwitch"),
    ("tablist", &["it-tabs"], "ItTabBar"),
    ("menu", &["it-context-menu"], "ItContextMenu"),
    (
        "tooltip",
        &["it-tooltip", "it-infotip-popover"],
        "ItTooltip",
    ),
    (
        "dialog",
        &["it-modal", "it-drawer", "it-infotip-popover"],
        "ItModal / ItDrawer",
    ),
];

/// Runs `IT023` selector checks for app-local classes duplicating canonical `It*` primitives.
pub(crate) fn check_css_reuse(
    ctx: &RuleContext<'_>,
    rel: &str,
    lines: &[&str],
    doc: &CssDocument,
    out: &mut Vec<Violation>,
) {
    for sel in &doc.selectors {
        for &(cls, repl) in APP_LOCAL_DUPLICATE_CLASSES {
            if selector_has_class(&sel.selector, cls) {
                let msg = format!(
                    "app-local class '.{cls}' duplicates canonical {repl}; check ai/manifest.json and compose/extend instead"
                );
                emit_adv(
                    ctx,
                    out,
                    lines,
                    LintRuleId::It023,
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

/// Runs `IT023` raw-tag and ARIA-role checks on a scanned Rust/RSX file.
pub(crate) fn check_rust_reuse(
    ctx: &RuleContext<'_>,
    rel: &str,
    lines: &[&str],
    scan: &RustScan,
    out: &mut Vec<Violation>,
) {
    for elem in &scan.elements {
        let classes = collect_rsx_classes(elem);
        let role = rsx_attr_lit(elem, "role");
        let input_type = rsx_attr_lit(elem, "type").or_else(|| rsx_attr_lit(elem, "r#type"));
        if let Some((msg, snip)) = check_tag_and_role(&elem.tag, input_type, role, &classes) {
            emit_adv(
                ctx,
                out,
                lines,
                LintRuleId::It023,
                rel,
                elem.line,
                elem.col,
                &msg,
                Some(snip),
            );
        }
    }
}

/// Runs `IT023` raw-tag and ARIA-role checks on scanned HTML tags.
pub(crate) fn check_html_reuse(
    ctx: &RuleContext<'_>,
    rel: &str,
    lines: &[&str],
    tags: &[HtmlTag],
    out: &mut Vec<Violation>,
) {
    for tag in tags {
        if tag.name.is_empty() || tag.name.starts_with('/') {
            continue;
        }
        let classes: Vec<String> = tag
            .attr("class")
            .map(|v| v.split_whitespace().map(str::to_string).collect())
            .unwrap_or_default();
        if let Some((msg, snip)) =
            check_tag_and_role(&tag.name, tag.attr("type"), tag.attr("role"), &classes)
        {
            emit_adv(
                ctx,
                out,
                lines,
                LintRuleId::It023,
                rel,
                tag.line,
                tag.col,
                &msg,
                Some(snip),
            );
        }
    }
}

/// Runs `IT023` heuristic checks on TS/JS lines for unstyled native dialogs, progress, and ARIA roles.
pub(crate) fn check_script_reuse(
    ctx: &RuleContext<'_>,
    rel: &str,
    lines: &[&str],
    clean_lines: &[&str],
    out: &mut Vec<Violation>,
) {
    for (idx, line) in clean_lines.iter().enumerate() {
        let ln = idx + 1;
        let window_has = |classes: &[&str]| -> bool {
            let start = idx.saturating_sub(4);
            let end = (idx + 12).min(clean_lines.len());
            clean_lines[start..end]
                .iter()
                .any(|w| classes.iter().any(|c| w.contains(c)))
        };
        if (line.contains("createElement(\"dialog\")") || line.contains("createElement('dialog')"))
            && !window_has(&["it-modal", "it-drawer"])
        {
            emit_adv(
                ctx,
                out,
                lines,
                LintRuleId::It023,
                rel,
                ln,
                1,
                "bare createElement(\"dialog\") bypasses canonical ItModal / ItConfirmModal",
                Some(line.trim().to_string()),
            );
        }
        if (line.contains("createElement(\"progress\")")
            || line.contains("createElement('progress')"))
            && !window_has(&["it-progress"])
        {
            emit_adv(
                ctx,
                out,
                lines,
                LintRuleId::It023,
                rel,
                ln,
                1,
                "bare createElement(\"progress\") bypasses canonical ItProgressBar",
                Some(line.trim().to_string()),
            );
        }
        for &(role, required, repl) in SCRIPT_ROLES {
            if sets_script_role(line, role) && !window_has(required) {
                let msg = format!(
                    "role=\"{role}\" without canonical {} class; prefer {repl}",
                    required.join(" / ")
                );
                emit_adv(
                    ctx,
                    out,
                    lines,
                    LintRuleId::It023,
                    rel,
                    ln,
                    1,
                    &msg,
                    Some(line.trim().to_string()),
                );
            }
        }
    }
}

fn check_tag_and_role(
    tag: &str,
    input_type: Option<&str>,
    role: Option<&str>,
    classes: &[String],
) -> Option<(String, String)> {
    let has_any = |needed: &[&str]| classes.iter().any(|c| needed.contains(&c.as_str()));
    match tag {
        "details" if !has_any(&["it-disclosure", "it-tool-row", "it-thinking"]) => {
            return Some((
                "raw <details> without canonical '.it-disclosure'; prefer ItDisclosure / ItThinkingBlock / ItToolActivityRow".to_string(),
                "<details>".to_string(),
            ));
        }
        "dialog" if !has_any(&["it-modal"]) => {
            return Some((
                "raw <dialog> without canonical '.it-modal'; prefer ItModal / ItConfirmModal"
                    .to_string(),
                "<dialog>".to_string(),
            ));
        }
        "progress" if !has_any(&["it-progress"]) => {
            return Some((
                "raw <progress> without canonical '.it-progress'; prefer ItProgressBar".to_string(),
                "<progress>".to_string(),
            ));
        }
        "input"
            if input_type.is_some_and(|t| t.eq_ignore_ascii_case("range"))
                && !has_any(&["it-slider"]) =>
        {
            return Some((
                "raw <input type=\"range\"> without canonical '.it-slider'; prefer ItSlider"
                    .to_string(),
                "<input type=\"range\">".to_string(),
            ));
        }
        _ => {}
    }
    let role_val = role?.trim();
    for &(target_role, required, repl) in ROLE_CANONICAL_CLASSES {
        if role_val == target_role && !has_any(required) {
            return Some((
                format!(
                    "role=\"{target_role}\" without canonical {} class; prefer {repl}",
                    required.join(" / ")
                ),
                format!("<{tag} role=\"{target_role}\">"),
            ));
        }
    }
    None
}

fn rsx_attr_lit<'a>(elem: &'a RsxElement, name: &str) -> Option<&'a str> {
    elem.attrs
        .iter()
        .find(|a| a.name == name)?
        .value_literals
        .first()
        .map(String::as_str)
}

fn sets_script_role(line: &str, role: &str) -> bool {
    let double = format!("setAttribute(\"role\", \"{role}\")");
    let single = format!("setAttribute('role', '{role}')");
    let compact_d = format!("setAttribute(\"role\",\"{role}\")");
    let compact_s = format!("setAttribute('role','{role}')");
    line.contains(&double)
        || line.contains(&single)
        || line.contains(&compact_d)
        || line.contains(&compact_s)
}
