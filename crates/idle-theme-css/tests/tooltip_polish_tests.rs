//! CSS regression tests for topmost tooltip layering, scrollbar elimination, and wrapping guards.

use idle_theme_css::{
    BASE_BUNDLE_CSS, DEFINED_IT_CLASSES, DEFINED_IT_VARS, FORMS_CSS, OVERLAYS_CSS,
    OVERLAYS_EXT_CSS, TOKENS_CSS,
};

#[test]
fn tooltip_z_index_sits_above_toast_popover_and_modal() {
    let modal = parse_z_token(TOKENS_CSS, "--it-z-modal");
    let popover = parse_z_token(TOKENS_CSS, "--it-z-popover");
    let toast = parse_z_token(TOKENS_CSS, "--it-z-toast");
    let tooltip = parse_z_token(TOKENS_CSS, "--it-z-tooltip");
    let shutdown = parse_z_token(TOKENS_CSS, "--it-z-shutdown");

    assert_eq!(tooltip, 190);
    assert!(
        tooltip > toast,
        "tooltip z ({tooltip}) must exceed toast ({toast})"
    );
    assert!(
        tooltip > popover,
        "tooltip z ({tooltip}) must exceed popover ({popover})"
    );
    assert!(
        tooltip > modal,
        "tooltip z ({tooltip}) must exceed modal ({modal})"
    );
    assert!(
        tooltip < shutdown,
        "tooltip z ({tooltip}) must stay below shutdown ({shutdown})"
    );

    for var in [
        "--it-z-tooltip",
        "--it-tooltip-max-w",
        "--it-tooltip-multiline-max-w",
        "--it-tooltip-pad",
    ] {
        assert!(
            DEFINED_IT_VARS.contains(&var),
            "DEFINED_IT_VARS missing {var}"
        );
    }
}

#[test]
fn tooltip_layer_and_bubble_never_scroll_or_clip_to_tiny_height() {
    let layer = collect_rule_body(OVERLAYS_CSS, ".it-tooltip-layer");
    assert_decl(&layer, ".it-tooltip-layer", "z-index: var(--it-z-tooltip);");

    let layer_ext = collect_rule_body(OVERLAYS_EXT_CSS, ".it-tooltip-layer");
    assert_decl(
        &layer_ext,
        ".it-tooltip-layer",
        "font-family: var(--it-font-sans);",
    );
    assert_decl(&layer_ext, ".it-tooltip-layer", "user-select: none;");

    let portal_tip = collect_rule_body(OVERLAYS_EXT_CSS, ".it-tooltip-layer > .it-tooltip");
    assert_decl(
        &portal_tip,
        ".it-tooltip-layer > .it-tooltip",
        "z-index: var(--it-z-tooltip);",
    );
    assert_decl(
        &portal_tip,
        ".it-tooltip-layer > .it-tooltip",
        "overflow: hidden;",
    );
    assert!(
        !portal_tip.contains("overflow-y: auto"),
        "tooltip bubble must never show a vertical scrollbar:\n{portal_tip}"
    );
    assert!(
        !portal_tip.contains("--it-overlay-max-h"),
        "tooltip bubble must not squash to viewport max-height inside tiny chrome strips:\n{portal_tip}"
    );

    let multiline = collect_rule_body(OVERLAYS_EXT_CSS, ".it-tooltip.is-multiline");
    assert_decl(
        &multiline,
        ".it-tooltip.is-multiline",
        "--it-tooltip-multiline-max-w",
    );

    let wrap = collect_rule_body(OVERLAYS_EXT_CSS, ".it-tooltip-wrap");
    assert_decl(&wrap, ".it-tooltip-wrap", "min-width: 0;");
    assert_decl(&wrap, ".it-tooltip-wrap", "max-width: 100%;");

    let wrap_block = collect_rule_body(OVERLAYS_EXT_CSS, ".it-tooltip-wrap.is-block");
    assert_decl(&wrap_block, ".it-tooltip-wrap.is-block", "display: flex;");
    assert_decl(&wrap_block, ".it-tooltip-wrap.is-block", "width: 100%;");

    let pop_z = collect_rule_body(OVERLAYS_EXT_CSS, ".it-tooltip-layer > .it-popover");
    assert_decl(
        &pop_z,
        ".it-tooltip-layer > .it-popover",
        "z-index: var(--it-z-popover);",
    );
    let pop_children = collect_rule_body(OVERLAYS_EXT_CSS, ".it-popover > *");
    assert_decl(&pop_children, ".it-popover > *", "min-width: 0;");
    assert_decl(&pop_children, ".it-popover > *", "max-width: 100%;");
}

#[test]
fn component_wrapping_and_clipping_guards_present_in_bundle() {
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-btn"),
        ".it-btn",
        "overflow: hidden;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-btn"),
        ".it-btn",
        "min-width: 0;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-btn > span"),
        ".it-btn > span",
        "text-overflow: ellipsis;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-btn.is-wrap"),
        ".it-btn.is-wrap",
        "overflow: visible;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-badge"),
        ".it-badge",
        "text-overflow: ellipsis;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-badge.is-wrap"),
        ".it-badge.is-wrap",
        "overflow: visible;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-segmented-btn"),
        ".it-segmented-btn",
        "text-overflow: ellipsis;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-tab"),
        ".it-tab",
        "max-width: 100%;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-select"),
        ".it-select",
        "text-overflow: ellipsis;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-card-title"),
        ".it-card-title",
        "flex: 1 1 120px;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-card-title-group"),
        ".it-card-title-group",
        "flex: 1 1 140px;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-panel-head > :not(.it-btn-group)"),
        ".it-panel-head > :not(.it-btn-group)",
        "flex: 1 1 160px;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-page-header-copy"),
        ".it-page-header-copy",
        "flex: 1 1 180px;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-chart-title-group"),
        ".it-chart-title-group",
        "flex: 1 1 140px;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-disclosure-summary > span:first-child"),
        ".it-disclosure-summary > span:first-child",
        "flex: 1 1 120px;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-setting-row-control > .it-slider-row"),
        ".it-setting-row-control > .it-slider-row",
        "min-width: min(160px, 100%);",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-hotkey-value"),
        ".it-hotkey-value",
        "min-width: 0;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-slider-label"),
        ".it-slider-label",
        "min-width: 0;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-context-menu-control-label"),
        ".it-context-menu-control-label",
        "min-width: 0;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-modal-body"),
        ".it-modal-body",
        "overflow-x: hidden;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-toast"),
        ".it-toast",
        "min-width: 0;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-toast-actions"),
        ".it-toast-actions",
        "max-width: 100%;",
    );
    assert_decl(
        &collect_rule_body(BASE_BUNDLE_CSS, ".it-input-error"),
        ".it-input-error",
        "overflow-wrap: break-word;",
    );
}

#[test]
fn controls_use_snug_line_height_to_prevent_descender_clipping() {
    let btn = collect_rule_body(BASE_BUNDLE_CSS, ".it-btn");
    assert_decl(&btn, ".it-btn", "line-height: var(--it-leading-snug);");
    assert!(
        !btn.contains("line-height: 1;"),
        ".it-btn must not clip descenders with line-height: 1:\n{btn}"
    );
    for sel in [
        ".it-btn.is-wrap",
        ".it-badge",
        ".it-chip",
        ".it-menu-item",
        ".it-segmented-btn",
        ".it-tab",
        ".it-nav-group-label",
        ".it-nav-item",
        ".it-hotkey-trigger",
        ".it-slider-label",
        ".it-context-menu-control-label",
        ".it-footer-item > span",
        ".it-slide-label",
    ] {
        let body = collect_rule_body(BASE_BUNDLE_CSS, sel);
        assert_decl(&body, sel, "line-height: var(--it-leading-snug);");
    }
}

#[test]
fn tooltips_and_host_stage_prevent_mid_word_shattering_and_viewport_pinch() {
    let tip = collect_rule_body(BASE_BUNDLE_CSS, ".it-tooltip");
    assert_decl(&tip, ".it-tooltip", "overflow-wrap: break-word;");
    assert!(
        !tip.contains("overflow-wrap: anywhere;"),
        ".it-tooltip must not shatter words via overflow-wrap: anywhere:\n{tip}"
    );

    assert!(
        DEFINED_IT_CLASSES.contains(&"it-tooltip-host-stage"),
        "DEFINED_IT_CLASSES missing it-tooltip-host-stage"
    );

    let stage = collect_rule_body(OVERLAYS_EXT_CSS, ".it-tooltip-host-stage");
    assert_decl(&stage, ".it-tooltip-host-stage", "box-sizing: border-box;");
    assert_decl(
        &stage,
        ".it-tooltip-host-stage",
        "font-family: var(--it-font-sans);",
    );
    assert_decl(&stage, ".it-tooltip-host-stage", "width: max-content;");
    assert_decl(&stage, ".it-tooltip-host-stage", "overflow: visible;");
    assert!(
        !stage.contains("100vw"),
        ".it-tooltip-host-stage must not pinch width to 100vw:\n{stage}"
    );

    let stage_tip = collect_rule_body(OVERLAYS_EXT_CSS, ".it-tooltip-host-stage > .it-tooltip");
    assert_decl(
        &stage_tip,
        ".it-tooltip-host-stage > .it-tooltip",
        "width: max-content;",
    );
    assert_decl(
        &stage_tip,
        ".it-tooltip-host-stage > .it-tooltip",
        "max-width: var(--it-tooltip-max-w);",
    );
    assert_decl(
        &stage_tip,
        ".it-tooltip-host-stage > .it-tooltip",
        "overflow: visible;",
    );
    assert!(
        !stage_tip.contains("100vw"),
        ".it-tooltip-host-stage > .it-tooltip must not pinch max-width to 100vw:\n{stage_tip}"
    );
}

#[test]
fn column_containers_reset_child_flex_basis() {
    let row_title = collect_rule_body(BASE_BUNDLE_CSS, ".it-card-title");
    assert_decl(&row_title, ".it-card-title", "flex: 1 1 120px;");

    let base_idx = BASE_BUNDLE_CSS
        .find(".it-card-title {\n  flex: 1 1 120px;\n}")
        .expect("missing .it-card-title flex: 1 1 120px rule in BASE_BUNDLE_CSS");
    let reset_idx = BASE_BUNDLE_CSS
        .find(".it-card-title-group > .it-card-title")
        .expect("missing .it-card-title-group > .it-card-title reset rule in BASE_BUNDLE_CSS");
    assert!(
        reset_idx > base_idx,
        "column-flex reset rule must appear after .it-card-title base flex rule"
    );

    for sel in [
        ".it-card-title-group > .it-card-title",
        ".it-chart-title-group > .it-card-title",
        ".it-modal-title-group > .it-card-title",
        ".it-card > .it-card-title",
        ".it-card-body > .it-card-title",
    ] {
        let body = collect_rule_body(BASE_BUNDLE_CSS, sel);
        assert_decl(&body, sel, "flex: 0 0 auto;");
        assert!(
            !body.contains("120px"),
            "{sel} must not inherit vertical 120px flex-basis:\n{body}"
        );
    }

    let media_idx = FORMS_CSS
        .find("@media (max-width: 520px)")
        .expect("missing @media (max-width: 520px) block in FORMS_CSS");
    let media_slice = &FORMS_CSS[media_idx..];
    let media_end = media_slice
        .find("\n}")
        .expect("unclosed @media (max-width: 520px) block in FORMS_CSS");
    let media_520 = &media_slice[..media_end];

    let row_520 = collect_rule_body(media_520, ".it-setting-row");
    assert_decl(
        &row_520,
        ".it-setting-row (<=520px)",
        "flex-direction: column;",
    );

    let copy_520 = collect_rule_body(media_520, ".it-setting-row-copy");
    assert_decl(
        &copy_520,
        ".it-setting-row-copy (<=520px)",
        "flex: 0 0 auto;",
    );
    assert_decl(&copy_520, ".it-setting-row-copy (<=520px)", "width: 100%;");
    assert!(
        !copy_520.contains("12rem"),
        ".it-setting-row-copy (<=520px) must not keep 12rem vertical flex-basis:\n{copy_520}"
    );
}

fn parse_z_token(css: &str, name: &str) -> i32 {
    let prefix = format!("{name}:");
    css.lines()
        .map(str::trim)
        .find_map(|line| {
            line.strip_prefix(&prefix)
                .map(|rest| rest.trim().trim_end_matches(';').trim())
                .and_then(|val| val.parse::<i32>().ok())
        })
        .unwrap_or_else(|| panic!("missing integer z-index token {name}"))
}

fn assert_decl(body: &str, selector: &str, expected: &str) {
    assert!(
        body.contains(expected),
        "selector '{selector}' missing '{expected}', collected:\n{body}"
    );
}

fn collect_rule_body(css: &str, target: &str) -> String {
    let mut collected = String::new();
    let mut pending_selectors: Vec<String> = Vec::new();
    let mut rule_depth = 0usize;
    let mut matching_rule = false;

    for raw_line in css.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("/*") || line.starts_with('*') {
            continue;
        }
        if matching_rule {
            if line == "}" {
                matching_rule = false;
                pending_selectors.clear();
            } else {
                collected.push_str(line);
                collected.push('\n');
            }
            continue;
        }
        if let Some((head_raw, rest)) = line.split_once('{')
            && let Some((body_inline, _)) = rest.split_once('}')
        {
            let head = head_raw.trim();
            if !head.starts_with('@') {
                pending_selectors.extend(head.split(',').map(|s| s.trim().to_string()));
                if pending_selectors.iter().any(|s| s == target) {
                    collected.push_str(body_inline.trim());
                    collected.push('\n');
                }
                pending_selectors.clear();
            }
            continue;
        }
        if line.ends_with('{') {
            let head = line.trim_end_matches('{').trim();
            if head.starts_with('@') {
                rule_depth += 1;
                pending_selectors.clear();
                continue;
            }
            pending_selectors.extend(head.split(',').map(|s| s.trim().to_string()));
            if pending_selectors.iter().any(|s| s == target) {
                matching_rule = true;
            } else {
                rule_depth += 1;
                pending_selectors.clear();
            }
        } else if line.ends_with(',') && rule_depth <= 1 {
            pending_selectors.push(line.trim_end_matches(',').trim().to_string());
        } else if line == "}" {
            rule_depth = rule_depth.saturating_sub(1);
            pending_selectors.clear();
        }
    }
    collected
}
