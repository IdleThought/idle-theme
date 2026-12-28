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
