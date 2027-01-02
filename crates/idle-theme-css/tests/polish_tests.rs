//! Regression tests for `polish.css` optical badge centering, clipping, squircles, and radii.

use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES, POLISH_CSS};

#[test]
fn polish_layer_clip_squircle_concentric_radii_and_optical_centering() {
    assert_decl(
        &collect_rule_body(POLISH_CSS, ".it-root"),
        ".it-root",
        "-webkit-font-smoothing: antialiased;",
    );
    assert_decl(
        &collect_rule_body(POLISH_CSS, ".it-root"),
        ".it-root",
        "text-rendering: optimizeLegibility;",
    );
    for sel in [".it-btn", ".it-badge", ".it-chip", ".it-card"] {
        assert_decl(
            &collect_rule_body(POLISH_CSS, sel),
            sel,
            "background-clip: padding-box;",
        );
    }
    assert!(DEFINED_IT_CLASSES.contains(&"it-badge-text"));
    assert!(!POLISH_CSS.contains(".it-badge:not(.is-wrap):not(:has(*))"));
    assert!(
        POLISH_CSS
            .contains("@supports (text-box-trim: trim-both) and (text-box-edge: cap alphabetic)")
    );
    let badge_checks = [
        (
            ".it-badge",
            "display: inline-flex;|align-items: center;|justify-content: center;",
        ),
        (
            ".it-badge:not(.is-wrap)",
            "min-height: 20px;|padding-block: 0;|line-height: 1;",
        ),
        (
            ".it-badge.is-sm:not(.is-wrap)",
            "min-height: 18px;|padding-inline: var(--it-space-1);",
        ),
        (
            ".it-badge.is-pill:not(.is-wrap)",
            "min-width: 20px;|padding-inline: var(--it-space-1);",
        ),
        (
            ".it-badge.is-pill.is-sm:not(.is-wrap)",
            "min-width: 18px;|min-height: 18px;|padding-inline: var(--it-space-1);",
        ),
        (
            ".it-badge-text",
            "display: inline-block;|min-width: 0;|line-height: 1;",
        ),
        (
            ".it-badge:not(.is-wrap) > .it-badge-text",
            "text-box-trim: trim-both;|text-box-edge: cap alphabetic;",
        ),
        (
            ".it-badge.it-num",
            "font-family: inherit;|font-variant-numeric: tabular-nums;",
        ),
        (
            ".it-badge.is-pill.it-num",
            "font-variant-numeric: proportional-nums;|font-feature-settings: \"tnum\" 0, \"pnum\" 1;",
        ),
        (
            ".it-badge.is-wrap",
            "text-box-trim: normal;|line-height: 1.3;",
        ),
        (
            ".it-badge.is-wrap .it-badge-text",
            "text-box-trim: normal;|line-height: 1.3;",
        ),
        (
            ".it-nav-badge",
            "display: inline-flex;|align-items: center;",
        ),
        (
            ".it-segmented > .it-segmented-btn",
            "border-radius: max(0px, calc(var(--it-radius-md) - var(--it-segmented-pad)));",
        ),
        (
            ".it-tabs.is-pill > .it-tab",
            "border-radius: max(0px, calc(var(--it-radius-md) - var(--it-segmented-pad)));",
        ),
    ];
    for (sel, exp) in badge_checks {
        let body = collect_rule_body(POLISH_CSS, sel);
        for d in exp.split('|') {
            assert_decl(&body, sel, d);
        }
    }
    for needle in [
        "@supports (corner-shape: squircle)",
        "calc(var(--it-radius-lg) * 1.65)",
        "calc(var(--it-radius-md) * 1.65)",
        "calc(var(--it-radius-sm) * 1.65)",
    ] {
        assert!(POLISH_CSS.contains(needle));
    }
    for sel in [
        ".it-badge",
        ".it-chip",
        ".it-dot",
        ".it-switch-track",
        ".it-switch-thumb",
        ".it-avatar",
    ] {
        assert_decl(
            &collect_rule_body(POLISH_CSS, sel),
            sel,
            "corner-shape: round;",
        );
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
