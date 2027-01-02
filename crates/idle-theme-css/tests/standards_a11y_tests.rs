//! Regression tests enforcing Google M3, WCAG 2.2, WAI-ARIA, and Apple HIG CSS invariants.

use idle_theme_css::{
    BASE_BUNDLE_CSS, BASE_CSS, DEFINED_IT_CLASSES, MODIFIERS_CSS, STATIC_STYLESHEETS,
    TOKENS_BASE_CSS,
};

#[test]
fn tokens_and_modifiers_provide_a11y_media_queries_and_floors() {
    for needle in [
        "color-scheme: dark;",
        "--it-text-xs: 0.75rem;",
        "--it-focus-ring: 0 0 0 2px var(--it-bg-surface), 0 0 0 4px var(--it-accent-primary);",
        "@media (pointer: coarse)",
        "@media (prefers-contrast: more)",
        "@media (forced-colors: active)",
        "forced-color-adjust: none;",
        ".it-status-row",
    ] {
        assert!(
            TOKENS_BASE_CSS.contains(needle),
            "tokens.css missing required standards rule: {needle}"
        );
    }

    for needle in [
        "color-scheme: light;",
        "@media (prefers-reduced-motion: reduce)",
        ".it-tooltip-layer",
        ".it-toast-stack",
        ".it-spinner { animation-duration: 3s; animation-iteration-count: infinite; }",
        ".it-progress.is-indeterminate .it-progress-fill",
        "@keyframes it-progress-reduced",
        "--it-segmented-btn-h: 24px;",
        "--it-swatch-size: 24px;",
    ] {
        assert!(
            MODIFIERS_CSS.contains(needle),
            "modifiers.css missing required standards rule: {needle}"
        );
    }
}

#[test]
fn base_css_provides_skip_link_forced_colors_outline_rtl_and_scroll_lock() {
    assert!(DEFINED_IT_CLASSES.contains(&"it-skip-link"));
    assert!(DEFINED_IT_CLASSES.contains(&"it-icon-rtl-mirror"));

    for needle in [
        ".it-skip-link",
        "outline: 2px solid transparent;",
        "[dir=\"rtl\"] .it-icon-rtl-mirror",
        ".it-root:has(.it-modal-backdrop, .it-drawer-backdrop)",
        "overflow: hidden;",
        "[dir=\"rtl\"] .it-slider",
        "[dir=\"rtl\"] .it-level-meter-fill",
    ] {
        assert!(BASE_CSS.contains(needle), "base.css missing: {needle}");
    }
}

#[test]
fn overlays_and_scroll_containers_contain_overscroll_and_preserve_tooltip_hover() {
    let overscroll_hits = BASE_BUNDLE_CSS
        .matches("overscroll-behavior: contain;")
        .count();
    assert!(
        overscroll_hits >= 6,
        "expected >= 6 overscroll-behavior: contain rules, got {overscroll_hits}"
    );
    assert!(
        BASE_BUNDLE_CSS.contains("max-height: calc(100dvh - var(--it-space-8));"),
        "expected 100dvh progressive fallback in overlay styles"
    );
    assert!(
        BASE_BUNDLE_CSS.contains("env(safe-area-inset-top"),
        "expected safe-area-inset support for top chrome/modals"
    );
    assert!(
        BASE_BUNDLE_CSS.contains("pointer-events: auto;"),
        "portal tooltips must allow pointer hover per WCAG 1.4.13"
    );
}

#[test]
fn all_static_stylesheets_avoid_physical_directional_properties_and_outline_none() {
    let banned_props = [
        "padding-left:",
        "padding-right:",
        "margin-left:",
        "margin-right:",
        "border-left:",
        "border-right:",
        "border-top-left-radius:",
        "border-top-right-radius:",
        "border-bottom-left-radius:",
        "border-bottom-right-radius:",
        "text-align: left",
        "text-align: right",
    ];
    for &(name, css) in STATIC_STYLESHEETS {
        if name == "tokens.css" || name == "modifiers.css" || name == "legacy_aliases.css" {
            continue;
        }
        let lower = css.to_ascii_lowercase();
        for prop in banned_props {
            assert!(
                !lower.contains(prop),
                "{name} contains physical directional CSS '{prop}' — use CSS logical properties"
            );
        }
        assert!(
            !lower.contains("outline: none") && !lower.contains("outline: 0;"),
            "{name} strips focus outline — use 'outline: 2px solid transparent;'"
        );
    }
}

#[test]
fn slider_status_hue_slide_thumb_and_active_tab_regressions() {
    for track_sel in [
        "\n.it-slider::-webkit-slider-runnable-track {",
        "\n.it-slider::-moz-range-track {",
    ] {
        let start = BASE_BUNDLE_CSS
            .find(track_sel)
            .unwrap_or_else(|| panic!("missing {track_sel}"));
        let end = BASE_BUNDLE_CSS[start..]
            .find('}')
            .expect("unclosed slider track rule")
            + start;
        let body = &BASE_BUNDLE_CSS[start..=end];
        for needle in [
            "height: 6px;",
            "border-radius: var(--it-radius-pill);",
            "var(--it-slider-pct)",
            "color-mix(in oklch, var(--it-text-primary) 22%, transparent)",
        ] {
            assert!(
                body.contains(needle),
                "{track_sel} missing '{needle}': {body}"
            );
        }
    }
    assert!(BASE_BUNDLE_CSS.contains("margin-top: calc(var(--it-space-1) * -1.25);"));
    assert!(
        !BASE_BUNDLE_CSS.contains(".it-slider { background-clip: content-box; border-radius: 0; }")
    );
    let coarse_start = TOKENS_BASE_CSS
        .find("@media (pointer: coarse)")
        .expect("missing coarse pointer query");
    assert!(
        TOKENS_BASE_CSS[coarse_start..].contains("margin-top: -9px;"),
        "coarse pointer slider thumb must center vertically with margin-top: -9px"
    );

    for &(name, css) in STATIC_STYLESHEETS {
        let mut cursor = 0;
        while let Some(rel_idx) = css[cursor..].find("color-mix(in oklch, var(--it-status-") {
            let start = cursor + rel_idx;
            let mut depth = 0usize;
            let mut end = start;
            for (off, ch) in css[start..].char_indices() {
                if ch == '(' {
                    depth += 1;
                } else if ch == ')' {
                    depth -= 1;
                    if depth == 0 {
                        end = start + off;
                        break;
                    }
                }
            }
            let call = &css[start..=end];
            assert!(
                !call.contains("var(--it-border-"),
                "{name} mixes status hue with chromatic border token in '{call}'"
            );
            cursor = end + 1;
        }
    }

    let thumb_start = BASE_BUNDLE_CSS
        .find("\n.it-slide-thumb {")
        .expect("missing .it-slide-thumb rule");
    let thumb_end = BASE_BUNDLE_CSS[thumb_start..]
        .find('}')
        .expect("unclosed .it-slide-thumb rule")
        + thumb_start;
    assert!(
        BASE_BUNDLE_CSS[thumb_start..=thumb_end]
            .contains("border-radius: calc(var(--it-radius-md) - 1px);"),
        ".it-slide-thumb must use concentric border-radius"
    );

    for sel in ["\n.it-segmented {", "\n.it-tabs.is-pill {"] {
        let start = BASE_BUNDLE_CSS
            .find(sel)
            .unwrap_or_else(|| panic!("missing {sel}"));
        let end = BASE_BUNDLE_CSS[start..]
            .find('}')
            .expect("unclosed track rule")
            + start;
        let body = &BASE_BUNDLE_CSS[start..=end];
        assert!(
            body.contains("background: var(--it-bg-canvas);"),
            "{sel} missing recessed canvas background: {body}"
        );
        assert!(
            body.contains("border: 1px solid var(--it-border-default);"),
            "{sel} missing default border: {body}"
        );
    }

    for sel in [
        "\n.it-segmented-btn.is-active {",
        "\n.it-tabs.is-pill .it-tab.is-active {",
    ] {
        let start = BASE_BUNDLE_CSS
            .find(sel)
            .unwrap_or_else(|| panic!("missing {sel}"));
        let end = BASE_BUNDLE_CSS[start..]
            .find('}')
            .expect("unclosed active rule")
            + start;
        let body = &BASE_BUNDLE_CSS[start..=end];
        for needle in [
            "background: var(--it-bg-active);",
            "border-color: var(--it-accent-border);",
            "font-weight: var(--it-weight-semibold);",
        ] {
            assert!(body.contains(needle), "{sel} missing '{needle}': {body}");
        }
    }
}

#[test]
fn orchestration_and_conversation_selectors_present_in_base_bundle() {
    for sel in [
        ".it-turn-bar",
        ".it-timeline",
        ".it-msg",
        ".it-composer",
        ".it-pipeline",
        ".it-blocking-notice",
        ".it-clip-preview",
        ".it-repo-sidebar",
        ".it-repo-nav-item",
        ".it-dual-workspace",
        ".it-agent-pane-head",
        ".it-composer-target-bar",
        ".it-activity-stream",
        ".it-thinking",
        ".it-plan-checklist",
        ".it-tool-row",
        ".it-heartbeat-strip",
        ".it-auto-scroll",
        ".it-tool-group",
        ".it-md",
        ".it-expandable-preview",
        ".it-dropzone",
        ".it-attachment-chip",
        ".it-workspace-status-bar",
        ".it-delivery-receipt",
    ] {
        assert!(
            BASE_BUNDLE_CSS.contains(sel),
            "BASE_BUNDLE_CSS missing orchestration selector '{sel}'"
        );
    }
}

#[test]
fn thinking_block_surfaces_are_calm_neutral_and_compact_bar_classes_exist() {
    let think_start = BASE_BUNDLE_CSS
        .find("\n.it-thinking {")
        .expect("missing .it-thinking rule");
    let think_end = BASE_BUNDLE_CSS[think_start..]
        .find('}')
        .expect("unclosed .it-thinking rule")
        + think_start;
    let think_body = &BASE_BUNDLE_CSS[think_start..=think_end];
    assert!(think_body.contains("background: var(--it-bg-surface);"));
    assert!(think_body.contains("border: 1px solid var(--it-border-subtle);"));
    for banned in [
        "--it-bg-inset",
        "--it-status-danger",
        "--it-status-warn",
        "--it-accent-primary",
    ] {
        assert!(
            !think_body.contains(banned),
            ".it-thinking must not use tinted/inset token '{banned}': {think_body}"
        );
    }

    let stream_start = BASE_BUNDLE_CSS
        .find("\n.it-thinking.is-streaming {")
        .expect("missing .it-thinking.is-streaming rule");
    let stream_end = BASE_BUNDLE_CSS[stream_start..]
        .find('}')
        .expect("unclosed .it-thinking.is-streaming rule")
        + stream_start;
    let stream_body = &BASE_BUNDLE_CSS[stream_start..=stream_end];
    assert!(stream_body.contains("background: var(--it-bg-elevated);"));
    assert!(stream_body.contains("border-color: var(--it-border-default);"));
    for banned in [
        "--it-bg-inset",
        "--it-status-danger",
        "--it-status-warn",
        "--it-accent-primary",
        "color-mix",
    ] {
        assert!(
            !stream_body.contains(banned),
            ".it-thinking.is-streaming must stay calm neutral (found '{banned}'): {stream_body}"
        );
    }

    for sel in [
        ".it-workspace-status-bar",
        ".it-turn-bar.is-compact",
        ".it-agent-pane-head.is-compact",
        ".it-delivery-receipt",
    ] {
        assert!(
            BASE_BUNDLE_CSS.contains(sel),
            "BASE_BUNDLE_CSS missing compact workspace selector '{sel}'"
        );
    }
    for cls in [
        "it-workspace-status-bar",
        "it-workspace-status-group",
        "it-workspace-status-text",
        "it-delivery-receipt",
        "it-delivery-receipt-label",
        "it-delivery-receipt-sep",
        "it-delivery-receipt-detail",
        "it-delivery-receipt-count",
        "it-secret-input",
        "it-secret-input-actions",
    ] {
        assert!(
            DEFINED_IT_CLASSES.contains(&cls),
            "DEFINED_IT_CLASSES missing '{cls}'"
        );
    }
}

#[test]
fn secret_input_uses_logical_css_and_preserves_focus_ring() {
    for needle in [
        ".it-secret-input",
        ".it-secret-input-actions",
        "padding-inline-end:",
        "inset-inline-end:",
        "box-shadow: var(--it-focus-ring);",
    ] {
        assert!(
            BASE_BUNDLE_CSS.contains(needle),
            "BASE_BUNDLE_CSS missing secret input invariant '{needle}'"
        );
    }
}
