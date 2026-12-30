//! Regression tests for sidebar/nav containment and cross-library flex/grid overflow guards.

use idle_theme_css::{
    BASE_BUNDLE_CSS, COMPONENTS_CSS, DEFINED_IT_CLASSES, MODIFIERS_CSS, POLISH_CSS,
    SETTINGS_PANEL_CSS, SHELL_CSS, SHELL_EXT_CSS,
};

#[test]
fn sidebar_and_nav_item_containment_rules() {
    for cls in ["it-sidebar-nav", "it-nav-label", "it-nav-badge"] {
        assert!(
            DEFINED_IT_CLASSES.contains(&cls),
            "DEFINED_IT_CLASSES must register '{cls}'"
        );
    }

    let sidebar = collect_rule_body(SHELL_CSS, ".it-sidebar");
    assert_decl(&sidebar, ".it-sidebar", "overflow-x: hidden;");
    assert_decl(&sidebar, ".it-sidebar", "min-width: 0;");
    assert_decl(&sidebar, ".it-sidebar", "box-sizing: border-box;");
    assert_decl(&sidebar, ".it-sidebar", "flex: 0 0 var(--it-sidebar-w);");
    assert_decl(&sidebar, ".it-sidebar", "max-width: var(--it-sidebar-w);");
    assert!(
        !sidebar.contains("overflow: visible;") && !sidebar.contains("overflow-x: visible;"),
        ".it-sidebar must not allow visible horizontal overflow:\n{sidebar}"
    );

    let sidebar_nav = collect_rule_body(SHELL_EXT_CSS, ".it-sidebar-nav");
    let direct_nav = collect_rule_body(SHELL_EXT_CSS, ".it-sidebar > nav");
    for (sel, body) in [
        (".it-sidebar-nav", &sidebar_nav),
        (".it-sidebar > nav", &direct_nav),
    ] {
        assert_decl(body, sel, "min-width: 0;");
        assert_decl(body, sel, "overflow-x: hidden;");
        assert_decl(body, sel, "overflow-y: auto;");
        assert_decl(body, sel, "box-sizing: border-box;");
        assert!(
            !body.contains("overflow: visible;") && !body.contains("overflow-x: visible;"),
            "{sel} must not allow visible horizontal overflow:\n{body}"
        );
    }

    let nav_item = collect_rule_body(SHELL_CSS, ".it-nav-item");
    assert_decl(&nav_item, ".it-nav-item", "width: 100%;");
    assert_decl(&nav_item, ".it-nav-item", "max-width: 100%;");
    assert_decl(&nav_item, ".it-nav-item", "min-width: 0;");
    assert_decl(&nav_item, ".it-nav-item", "box-sizing: border-box;");
    assert_decl(&nav_item, ".it-nav-item", "overflow: hidden;");

    let collapsed_item = collect_rule_body(SHELL_CSS, ".it-sidebar.is-collapsed .it-nav-item");
    assert_decl(
        &collapsed_item,
        ".it-sidebar.is-collapsed .it-nav-item",
        "justify-content: center;",
    );
    assert_decl(
        &collapsed_item,
        ".it-sidebar.is-collapsed .it-nav-item",
        "width: var(--it-icon-btn-size);",
    );
    assert_decl(
        &collapsed_item,
        ".it-sidebar.is-collapsed .it-nav-item",
        "height: var(--it-icon-btn-size);",
    );

    let nav_label = collect_rule_body(SHELL_EXT_CSS, ".it-nav-label");
    assert_decl(&nav_label, ".it-nav-label", "flex: 1 1 auto;");
    assert_decl(&nav_label, ".it-nav-label", "min-width: 0;");
    assert_decl(&nav_label, ".it-nav-label", "overflow: hidden;");
    assert_decl(&nav_label, ".it-nav-label", "text-overflow: ellipsis;");
    assert_decl(&nav_label, ".it-nav-label", "white-space: nowrap;");
    assert_decl(&nav_label, ".it-nav-label", "text-align: start;");

    let nav_badge = collect_rule_body(SHELL_EXT_CSS, ".it-nav-badge");
    assert_decl(&nav_badge, ".it-nav-badge", "flex-shrink: 0;");
    assert_decl(&nav_badge, ".it-nav-badge", "margin-inline-start: auto;");

    let nav_icon = collect_rule_body(SHELL_EXT_CSS, ".it-nav-item > .it-icon");
    assert_decl(&nav_icon, ".it-nav-item > .it-icon", "flex-shrink: 0;");

    let nav_direct_badge = collect_rule_body(SHELL_EXT_CSS, ".it-nav-item > .it-badge");
    assert_decl(
        &nav_direct_badge,
        ".it-nav-item > .it-badge",
        "flex-shrink: 0;",
    );
    assert_decl(
        &nav_direct_badge,
        ".it-nav-item > .it-badge",
        "margin-inline-start: auto;",
    );
}

#[test]
fn app_shell_main_and_cross_library_overflow_guards() {
    for sel in [
        ".it-app-shell",
        ".it-app-shell-body",
        ".it-app-shell-content",
        ".it-app-shell-main",
        ".it-card",
        ".it-card-head",
        ".it-card-title",
        ".it-panel-head",
        ".it-page-title",
        ".it-tile",
        ".it-setting-row",
        ".it-field",
        ".it-toolbar",
        ".it-topbar",
        ".it-chart-head",
        ".it-table-wrap",
        ".it-settings-stack",
        ".it-drawer",
        ".it-input",
        ".it-select",
        ".it-modal-head",
        ".it-modal-body",
    ] {
        let body = collect_rule_body(COMPONENTS_CSS, sel);
        assert_decl(&body, sel, "min-width: 0;");
    }

    let settings_panel = collect_rule_body(SETTINGS_PANEL_CSS, ".it-settings-panel");
    assert_decl(&settings_panel, ".it-settings-panel", "min-width: 0;");

    for sel in [
        ".it-badge",
        ".it-btn",
        ".it-infotip-btn",
        ".it-strip-actions",
    ] {
        let body = collect_rule_body(BASE_BUNDLE_CSS, sel);
        assert_decl(&body, sel, "flex-shrink: 0;");
    }
}

#[test]
fn concentric_pill_radii_wrap_and_interaction_polish_rules() {
    let pill_tabs = collect_rule_body(BASE_BUNDLE_CSS, ".it-tabs.is-pill");
    assert_decl(
        &pill_tabs,
        ".it-tabs.is-pill",
        "border-radius: var(--it-radius-md);",
    );
    assert!(
        !pill_tabs.contains("border-radius: var(--it-radius-pill);"),
        ".it-tabs.is-pill must not use raw pill radius that clips wrapped rows:\n{pill_tabs}"
    );

    let pill_tabs_sm = collect_rule_body(BASE_BUNDLE_CSS, ".it-tabs.is-pill.is-sm");
    assert_decl(
        &pill_tabs_sm,
        ".it-tabs.is-pill.is-sm",
        "border-radius: var(--it-radius-sm);",
    );

    let segmented = collect_rule_body(BASE_BUNDLE_CSS, ".it-segmented");
    assert_decl(
        &segmented,
        ".it-segmented",
        "border-radius: var(--it-radius-md);",
    );
    assert!(
        !segmented.contains("border-radius: var(--it-radius-pill);"),
        ".it-segmented must use rounded-track radius:\n{segmented}"
    );

    let segmented_sm = collect_rule_body(BASE_BUNDLE_CSS, ".it-segmented.is-sm");
    assert_decl(
        &segmented_sm,
        ".it-segmented.is-sm",
        "border-radius: var(--it-radius-sm);",
    );

    let wrap_tabs = collect_rule_body(BASE_BUNDLE_CSS, ".it-tabs.is-wrap");
    assert_decl(&wrap_tabs, ".it-tabs.is-wrap", "flex-wrap: wrap;");
    assert_decl(&wrap_tabs, ".it-tabs.is-wrap", "overflow-x: visible;");

    let rail_tabs = collect_rule_body(BASE_BUNDLE_CSS, ".it-tabs.is-rail");
    assert_decl(&rail_tabs, ".it-tabs.is-rail", "flex-wrap: nowrap;");
    assert_decl(&rail_tabs, ".it-tabs.is-rail", "overflow-x: hidden;");

    let badge_wrap = collect_rule_body(BASE_BUNDLE_CSS, ".it-badge.is-wrap");
    assert_decl(
        &badge_wrap,
        ".it-badge.is-wrap",
        "border-radius: var(--it-radius-md);",
    );

    let disclosure = collect_rule_body(BASE_BUNDLE_CSS, ".it-disclosure");
    assert_decl(&disclosure, ".it-disclosure", "overflow: hidden;");

    for required in [
        ".it-btn.is-danger:hover",
        ".it-btn.is-warn:hover",
        ".it-btn.is-safe:hover",
        ".it-icon-btn.is-ghost:hover",
        ".it-icon-btn.is-danger:hover",
        ".it-checkbox-input[aria-checked=\"mixed\"] + .it-checkbox-box",
        "var(--it-slider-pct)",
        "@keyframes it-fade-in",
        "@keyframes it-pop-in",
        "@keyframes it-dialog-in",
        "@keyframes it-drawer-in-right",
        "@keyframes it-drawer-in-left",
        "@keyframes it-toast-in",
        "[data-it-reduced-motion=\"true\"] *",
    ] {
        assert!(
            BASE_BUNDLE_CSS.contains(required),
            "BASE_BUNDLE_CSS missing polish rule '{required}'"
        );
    }
}

#[test]
fn responsive_shell_wrapping_and_clipping_containment_guards() {
    let topbar = collect_rule_body(BASE_BUNDLE_CSS, ".it-topbar");
    assert_decl(&topbar, ".it-topbar", "min-height: var(--it-topbar-h);");
    assert_decl(&topbar, ".it-topbar", "flex-shrink: 0;");
    assert!(
        !topbar
            .lines()
            .any(|l| l.trim() == "height: var(--it-topbar-h);"),
        ".it-topbar must not fix height:\n{topbar}"
    );

    let topbar_wrap = collect_rule_body(BASE_BUNDLE_CSS, ".it-topbar.is-wrap");
    assert_decl(&topbar_wrap, ".it-topbar.is-wrap", "flex-wrap: wrap;");
    let topbar_wrap_zone =
        collect_rule_body(BASE_BUNDLE_CSS, ".it-topbar.is-wrap > .it-topbar-zone");
    assert_decl(
        &topbar_wrap_zone,
        ".it-topbar.is-wrap > .it-topbar-zone",
        "flex-wrap: wrap;",
    );
    let topbar_wrap_end = collect_rule_body(
        BASE_BUNDLE_CSS,
        ".it-topbar.is-wrap > .it-topbar-zone.is-end",
    );
    assert_decl(
        &topbar_wrap_end,
        ".it-topbar.is-wrap > .it-topbar-zone.is-end",
        "margin-inline-start: auto;",
    );

    let topbar_compact = collect_rule_body(BASE_BUNDLE_CSS, ".it-topbar.is-compact");
    assert!(
        !topbar_compact.contains("padding: 0 var(--it-space-3);"),
        ".it-topbar.is-compact must retain vertical padding:\n{topbar_compact}"
    );

    let footer = collect_rule_body(BASE_BUNDLE_CSS, ".it-footer");
    assert_decl(&footer, ".it-footer", "min-height: var(--it-footer-h);");
    assert_decl(&footer, ".it-footer", "flex-shrink: 0;");
    assert!(
        !footer
            .lines()
            .any(|l| l.trim() == "height: var(--it-footer-h);"),
        ".it-footer must not fix height:\n{footer}"
    );

    let strip = collect_rule_body(BASE_BUNDLE_CSS, ".it-strip");
    assert_decl(&strip, ".it-strip", "flex-shrink: 0;");
    assert_decl(&strip, ".it-strip", "flex-wrap: wrap;");

    let app_main = collect_rule_body(BASE_BUNDLE_CSS, ".it-app-shell-main");
    assert_decl(&app_main, ".it-app-shell-main", "min-height: 0;");

    let tabs_rail = collect_rule_body(
        BASE_BUNDLE_CSS,
        ".it-settings-shell.is-tabs .it-settings-rail",
    );
    assert_decl(
        &tabs_rail,
        ".it-settings-shell.is-tabs .it-settings-rail",
        "flex-direction: row;",
    );
    assert_decl(
        &tabs_rail,
        ".it-settings-shell.is-tabs .it-settings-rail",
        "flex-wrap: wrap;",
    );

    for sel in [
        ".it-tile-head",
        ".it-tile-actions",
        ".it-kpi-label",
        ".it-disclosure-summary",
        ".it-list-row",
        ".it-media-frame-head",
        ".it-segmented",
        ".it-setting-row",
        ".it-banner-actions",
        ".it-slot-row",
    ] {
        let body = collect_rule_body(BASE_BUNDLE_CSS, sel);
        assert_decl(&body, sel, "flex-wrap: wrap;");
    }

    for sel in [".it-modal-head", ".it-modal-foot", ".it-drawer-head"] {
        let body = collect_rule_body(BASE_BUNDLE_CSS, sel);
        assert_decl(&body, sel, "flex-shrink: 0;");
    }
    for sel in [".it-modal-body", ".it-drawer-body", ".it-console-list"] {
        let body = collect_rule_body(BASE_BUNDLE_CSS, sel);
        assert_decl(&body, sel, "min-height: 0;");
    }

    let sticky_th = collect_rule_body(BASE_BUNDLE_CSS, ".it-table.is-sticky-head th");
    assert_decl(
        &sticky_th,
        ".it-table.is-sticky-head th",
        "var(--it-bg-elevated)",
    );

    for sel in [".it-infotip-popover", ".it-popover"] {
        let body = collect_rule_body(BASE_BUNDLE_CSS, sel);
        assert_decl(&body, sel, "max-height: calc(100vh - var(--it-space-8));");
        assert_decl(&body, sel, "overflow-y: auto;");
    }

    let ctx_menu = collect_rule_body(BASE_BUNDLE_CSS, ".it-context-menu");
    assert_decl(
        &ctx_menu,
        ".it-context-menu",
        "min-width: min(212px, var(--it-overlay-max-w));",
    );
    assert_decl(
        &ctx_menu,
        ".it-context-menu",
        "max-width: min(296px, var(--it-overlay-max-w));",
    );
    assert_decl(
        &ctx_menu,
        ".it-context-menu",
        "max-height: var(--it-overlay-max-h);",
    );

    let layer_pop = collect_rule_body(BASE_BUNDLE_CSS, ".it-tooltip-layer > .it-popover");
    assert_decl(
        &layer_pop,
        ".it-tooltip-layer > .it-popover",
        "pointer-events: auto;",
    );

    let layer_tip = collect_rule_body(BASE_BUNDLE_CSS, ".it-tooltip-layer > .it-tooltip");
    assert_decl(
        &layer_tip,
        ".it-tooltip-layer > .it-tooltip",
        "var(--it-overlay-max-w)",
    );

    let pos_pop = collect_rule_body(BASE_BUNDLE_CSS, ".it-popover[data-it-positioned=\"true\"]");
    assert_decl(
        &pos_pop,
        ".it-popover[data-it-positioned=\"true\"]",
        "var(--it-overlay-max-w)",
    );

    let bounds = collect_rule_body(BASE_BUNDLE_CSS, ".it-overlay-bounds");
    assert_decl(&bounds, ".it-overlay-bounds", "min-width: 0;");

    assert!(SETTINGS_PANEL_CSS.contains("minmax(min(176px, 100%), 1fr)"));
    assert!(SETTINGS_PANEL_CSS.contains("minmax(min(220px, 100%), 1fr)"));
    let vibe_switch = collect_rule_body(SETTINGS_PANEL_CSS, ".it-vibe-grid > .it-switch");
    assert!(
        !vibe_switch.contains("max-width: max-content;"),
        ".it-vibe-grid > .it-switch must not exceed container width:\n{vibe_switch}"
    );
}

#[test]
fn overlay_tooltip_signal_and_title_floor_guards() {
    assert!(
        BASE_BUNDLE_CSS.contains(".it-tooltip-wrap > .it-tooltip[data-it-placement=\"left\"]"),
        "left placement fallback must be scoped to .it-tooltip-wrap > .it-tooltip"
    );
    assert!(
        BASE_BUNDLE_CSS.contains(".it-tooltip-wrap > .it-tooltip[data-it-placement=\"right\"]"),
        "right placement fallback must be scoped to .it-tooltip-wrap > .it-tooltip"
    );
    assert!(
        !BASE_BUNDLE_CSS.contains("\n.it-tooltip[data-it-placement="),
        "unscoped .it-tooltip[data-it-placement=...] rule must not clobber portal tooltips"
    );

    let list_row_main = collect_rule_body(BASE_BUNDLE_CSS, ".it-list-row-main");
    assert_decl(&list_row_main, ".it-list-row-main", "flex: 1 1 120px;");

    let tile_title_group = collect_rule_body(BASE_BUNDLE_CSS, ".it-tile-title-group");
    assert_decl(
        &tile_title_group,
        ".it-tile-title-group",
        "flex: 1 1 120px;",
    );

    let sig_idx = BASE_BUNDLE_CSS
        .find("@keyframes it-signal-bar")
        .expect("missing @keyframes it-signal-bar");
    let sig_line_end = BASE_BUNDLE_CSS[sig_idx..]
        .find('\n')
        .unwrap_or(BASE_BUNDLE_CSS.len() - sig_idx);
    let sig_block = &BASE_BUNDLE_CSS[sig_idx..sig_idx + sig_line_end];
    assert!(
        sig_block.contains("scaleY("),
        "signal equalizer animation must use GPU scaleY transform:\n{sig_block}"
    );
    let nested_av = collect_rule_body(BASE_BUNDLE_CSS, ".it-chip .it-avatar.is-signal-active");
    assert_decl(
        &nested_av,
        ".it-chip .it-avatar.is-signal-active",
        "box-shadow: none;",
    );
    for sel in [
        ".it-avatar.is-signal-active",
        ".it-chip.is-signal-active",
        ".it-badge.is-signal-active",
        ".it-tile.is-signal-active",
        ".it-icon-btn.is-signal-active",
    ] {
        let body = collect_rule_body(BASE_BUNDLE_CSS, sel);
        assert!(
            !body.contains("0 0 0 6px"),
            "{sel} must not emit clip-prone 6px outer shadow:\n{body}"
        );
    }

    let reduced_idx = MODIFIERS_CSS
        .find("@media (prefers-reduced-motion: reduce)")
        .expect("missing prefers-reduced-motion block");
    let reduced_slice = &MODIFIERS_CSS[reduced_idx..];
    let reduced_end = reduced_slice
        .find("\n}")
        .expect("unclosed prefers-reduced-motion block");
    assert!(
        reduced_slice[..reduced_end].contains(".it-tooltip-layer"),
        "prefers-reduced-motion block must cover .it-tooltip-layer portal elements"
    );
}

#[test]
fn polish_layer_clip_squircle_concentric_radii_and_optical_centering() {
    let root = collect_rule_body(POLISH_CSS, ".it-root");
    assert_decl(&root, ".it-root", "-webkit-font-smoothing: antialiased;");
    assert_decl(&root, ".it-root", "text-rendering: optimizeLegibility;");

    for sel in [".it-btn", ".it-badge", ".it-chip", ".it-card"] {
        let body = collect_rule_body(POLISH_CSS, sel);
        assert_decl(&body, sel, "background-clip: padding-box;");
    }

    assert!(DEFINED_IT_CLASSES.contains(&"it-badge-text"));
    for (sel, exp) in [
        (
            ".it-badge:not(.is-wrap)",
            "min-height: 20px;|line-height: 1;",
        ),
        (
            ".it-badge:not(.is-wrap):not(:has(*))",
            "display: inline-block;|align-content: center;|text-align: center;|height: 20px;|min-width: 20px;|padding-block: 0;|text-box-trim: trim-both;|text-box-edge: cap alphabetic;",
        ),
        (
            ".it-badge-text",
            "display: inline-block;|line-height: 1;|text-box-trim: trim-both;|text-box-edge: cap alphabetic;",
        ),
        (
            ".it-badge.it-num",
            "font-family: inherit;|font-variant-numeric: tabular-nums;",
        ),
        (
            ".it-badge.is-wrap",
            "text-box-trim: normal;|line-height: 1.3;",
        ),
        (
            ".it-badge.is-wrap .it-badge-text",
            "text-box-trim: normal;|line-height: 1.3;",
        ),
    ] {
        let body = collect_rule_body(POLISH_CSS, sel);
        for d in exp.split('|') {
            assert_decl(&body, sel, d);
        }
    }

    let nav_badge = collect_rule_body(POLISH_CSS, ".it-nav-badge");
    assert_decl(&nav_badge, ".it-nav-badge", "display: inline-flex;");
    assert_decl(&nav_badge, ".it-nav-badge", "align-items: center;");

    for sel in [
        ".it-segmented > .it-segmented-btn",
        ".it-tabs.is-pill > .it-tab",
    ] {
        let body = collect_rule_body(POLISH_CSS, sel);
        assert_decl(
            &body,
            sel,
            "border-radius: max(0px, calc(var(--it-radius-md) - var(--it-segmented-pad)));",
        );
    }

    assert!(POLISH_CSS.contains("@supports (corner-shape: squircle)"));
    assert!(POLISH_CSS.contains("calc(var(--it-radius-lg) * 1.65)"));
    assert!(POLISH_CSS.contains("calc(var(--it-radius-md) * 1.65)"));
    assert!(POLISH_CSS.contains("calc(var(--it-radius-sm) * 1.65)"));
    let round_body = collect_rule_body(POLISH_CSS, ".it-badge");
    assert_decl(&round_body, ".it-badge", "corner-shape: round;");
    for pill_sel in [
        ".it-chip",
        ".it-dot",
        ".it-switch-track",
        ".it-switch-thumb",
        ".it-avatar",
    ] {
        let body = collect_rule_body(POLISH_CSS, pill_sel);
        assert_decl(&body, pill_sel, "corner-shape: round;");
    }
    assert!(
        BASE_BUNDLE_CSS.contains("text-box-trim: trim-both;")
            && BASE_BUNDLE_CSS.contains("background-clip: padding-box;")
    );
}

fn assert_decl(body: &str, selector: &str, expected: &str) {
    assert!(
        body.contains(expected),
        "selector '{selector}' missing declaration '{expected}', collected:\n{body}"
    );
}

/// Collects all declarations declared in any non-comment top-level or `@layer` rule matching `target`.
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
