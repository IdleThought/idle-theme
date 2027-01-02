//! Integration tests for `idle-theme-css`: COEP, raw-color ban, spacing tokens, blur, density,
//! legacy alias exclusions, catalog parity, and byte-for-byte determinism.

use std::collections::BTreeSet;

use idle_theme_core::{
    AreaFillOpacity, BUILTIN_THEMES, CornerStyle, Density, GlassIntensity, IDLE_MARKET_DEFAULTS,
    IDLE_RESOURCE_DEFAULTS, LineStrokeStyle, ThemeConfig, ThemeRegistry, resolve_theme,
};
use idle_theme_css::{
    BASE_BUNDLE_CSS, COMPONENTS_CSS, DEFINED_IT_CLASSES, DEFINED_IT_VARS, EmitOptions,
    LEGACY_ALIAS_CSS, PLANE2_LEAF_SELECTORS, SETTINGS_PANEL_CSS, STATIC_STYLESHEETS,
    SeriesNamespace, TOAST_BUNDLE_CSS, TOKENS_CSS, emit_scoped_theme_css, emit_theme_css,
};

#[test]
fn static_css_line_caps_coep_and_no_important() {
    assert_eq!(STATIC_STYLESHEETS.len(), 34);
    for &(name, css) in STATIC_STYLESHEETS {
        assert!(!css.is_empty(), "{name} must not be empty");
        assert!(!css.contains('\r'), "{name} must use LF-only line endings");
        let lines = css.lines().count();
        assert!(lines <= 350, "{name} exceeds 350-line cap ({lines} lines)");
        assert_syntax_balanced(css, name);

        let lower = css.to_ascii_lowercase();
        for forbidden in ["http://", "https://", "@import", "!important"] {
            assert!(
                !lower.contains(forbidden),
                "{name} contains forbidden token '{forbidden}'"
            );
        }
    }
}

#[test]
fn static_css_has_zero_raw_colors_and_tokenized_spacing() {
    let raw_color_needles = ["rgb(", "rgba(", "hsl(", "hsla("];
    for &(name, css) in STATIC_STYLESHEETS {
        let stripped = strip_comments(css);
        assert!(
            !contains_hex_color(&stripped),
            "{name} contains raw #hex color literal"
        );
        let lower = stripped.to_ascii_lowercase();
        for needle in raw_color_needles {
            assert!(
                !lower.contains(needle),
                "{name} contains raw color function '{needle}'"
            );
        }
        assert!(
            !contains_standalone_oklch(&lower),
            "{name} contains standalone oklch() outside color-mix(in oklch, ...)"
        );

        if name != "tokens.css" && name != "modifiers.css" {
            assert_tokenized_declarations(&stripped, name);
        }
    }
}

#[test]
fn legacy_aliases_exclude_status_cliff_and_resolve_to_defined_vars() {
    assert!(
        !LEGACY_ALIAS_CSS.contains("--status-cliff"),
        "LEGACY_ALIAS_CSS must strictly exclude --status-cliff (Decision #4)"
    );
    assert!(LEGACY_ALIAS_CSS.contains("--shadow-md: var(--it-shadow-popover);"));
    assert!(LEGACY_ALIAS_CSS.contains("--accent-soft: var(--it-accent-soft);"));
    assert!(LEGACY_ALIAS_CSS.contains("--bg-input: var(--it-bg-inset);"));
    assert!(LEGACY_ALIAS_CSS.contains("--bg-overlay: var(--it-bg-scrim);"));
    assert!(LEGACY_ALIAS_CSS.contains("--text-on-accent: var(--it-accent-ink);"));

    let defined_vars: BTreeSet<&str> = DEFINED_IT_VARS.iter().copied().collect();
    assert_eq!(
        defined_vars.len(),
        DEFINED_IT_VARS.len(),
        "DEFINED_IT_VARS must not contain duplicates"
    );
    assert!(
        DEFINED_IT_VARS.windows(2).all(|w| w[0] < w[1]),
        "DEFINED_IT_VARS must be strictly sorted"
    );

    let defined_classes: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    assert_eq!(
        defined_classes.len(),
        DEFINED_IT_CLASSES.len(),
        "DEFINED_IT_CLASSES must not contain duplicates"
    );
    assert!(
        DEFINED_IT_CLASSES.windows(2).all(|w| w[0] < w[1]),
        "DEFINED_IT_CLASSES must be strictly sorted"
    );

    let mut declared_vars = BTreeSet::new();
    for &(name, css) in STATIC_STYLESHEETS {
        let stripped = strip_comments(css);
        for var in extract_var_refs(&stripped) {
            if var.starts_with("--it-") {
                assert!(
                    defined_vars.contains(var.as_str()),
                    "{name} references undefined var({var})"
                );
            }
        }
        if name == "tokens.css" || name == "modifiers.css" {
            for var in extract_var_defs(&stripped) {
                if var.starts_with("--it-") {
                    declared_vars.insert(var);
                }
            }
        } else if name != "legacy_aliases.css" {
            for cls in extract_it_classes(&stripped) {
                assert!(
                    defined_classes.contains(cls.as_str()),
                    "{name} uses unregistered class .{cls}"
                );
            }
        }
    }

    let registry = ThemeRegistry::new();
    let cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
    let resolved = resolve_theme(&cfg, &registry, IDLE_MARKET_DEFAULTS, true);
    let emitted = emit_theme_css(&resolved, &EmitOptions::root());
    for var in extract_var_defs(&emitted) {
        if var.starts_with("--it-") {
            declared_vars.insert(var);
        }
    }

    let declared_refs: BTreeSet<&str> = declared_vars.iter().map(String::as_str).collect();
    assert_eq!(
        declared_refs, defined_vars,
        "DEFINED_IT_VARS must match exact set declared in tokens.css + emit_theme_css"
    );
}

#[test]
fn glass_leaf_rule_density_and_vibe_overrides() {
    let allowed: BTreeSet<&str> = PLANE2_LEAF_SELECTORS.iter().copied().collect();
    for bundle_name in ["BASE_BUNDLE_CSS", "TOAST_BUNDLE_CSS"] {
        let css = if bundle_name == "BASE_BUNDLE_CSS" {
            BASE_BUNDLE_CSS
        } else {
            TOAST_BUNDLE_CSS
        };
        let stripped = strip_comments(css);
        check_backdrop_filter_leaf_rules(&stripped, &allowed, bundle_name);
    }

    for token in [
        "[data-it-density=\"comfortable\"]",
        "[data-it-density=\"compact\"]",
        "--it-control-h: max(34px, 2.125rem);",
        "--it-control-h: max(28px, 1.75rem);",
        "--it-topbar-h: 52px;",
        "--it-topbar-h: 44px;",
        "--it-card-pad: 16px;",
        "--it-card-pad: 12px;",
        "--it-table-row-h: 38px;",
        "--it-table-row-h: 30px;",
        "--it-sidebar-w: 256px;",
        "--it-sidebar-w: 224px;",
    ] {
        assert!(
            TOKENS_CSS.contains(token),
            "tokens.css missing spec rule: {token}"
        );
    }

    let registry = ThemeRegistry::new();
    let mut cfg = ThemeConfig::default_for(IDLE_RESOURCE_DEFAULTS);
    cfg.glass = GlassIntensity::Crisp;
    cfg.density = Density::Compact;
    cfg.corners = CornerStyle::Sharp;
    cfg.vibe.oled_pure_black = true;
    cfg.vibe.line_stroke = LineStrokeStyle::Bold;
    cfg.vibe.area_fill = AreaFillOpacity::Vibrant;
    cfg.vibe.set_font_scale_pct(115);

    let resolved = resolve_theme(&cfg, &registry, IDLE_RESOURCE_DEFAULTS, true);
    let crisp_css = emit_theme_css(
        &resolved,
        &EmitOptions {
            emit_legacy_aliases: true,
            series_namespace: SeriesNamespace::Telemetry,
            ..EmitOptions::root()
        },
    );
    assert!(crisp_css.contains("--it-bg-canvas: #000000;"));
    assert!(crisp_css.contains("--it-glass-blur: 0px;"));
    assert!(crisp_css.contains("--it-glass-saturate: 100%;"));
    assert!(crisp_css.contains("--it-topbar-h: 44px;"));
    assert!(crisp_css.contains("--it-control-h: max(28px, 1.75rem);"));
    assert!(crisp_css.contains("--it-chart-stroke-width: 2.5px;"));
    assert!(crisp_css.contains("--it-chart-area-opacity: 28%;"));
    assert!(crisp_css.contains("--it-font-scale: 115%;"));
    assert!(crisp_css.contains("font-size: 115%;"));
    assert!(crisp_css.contains("--series-cpu: var(--it-series-1);"));
    assert!(!crisp_css.contains("--status-cliff"));
    assert!(!crisp_css.contains("http://"));
    assert!(!crisp_css.contains("https://"));
    assert!(!crisp_css.contains("@import"));

    let mut liquid_cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
    liquid_cfg.glass = GlassIntensity::Liquid;
    liquid_cfg.density = Density::Comfortable;
    let liquid_resolved = resolve_theme(&liquid_cfg, &registry, IDLE_MARKET_DEFAULTS, true);
    let liquid_css = emit_theme_css(&liquid_resolved, &EmitOptions::root_market());
    assert!(liquid_css.contains("--it-glass-blur: 20px;"));
    assert!(liquid_css.contains("--it-glass-saturate: 180%;"));
    assert!(liquid_css.contains("--it-topbar-h: 52px;"));
    assert!(liquid_css.contains("--series-price: var(--it-series-1);"));

    let preview_css = emit_theme_css(&liquid_resolved, &EmitOptions::preview_scope());
    assert!(preview_css.starts_with(".it-preview-scope {"));
    assert!(!preview_css.contains("\n  font-size:"));

    let scoped_css = emit_scoped_theme_css(&liquid_resolved, ".custom-zone");
    assert!(scoped_css.starts_with(".custom-zone {"));
}

#[test]
fn determinism_across_all_16_themes_densities_and_glass_modes() {
    let registry = ThemeRegistry::new();
    assert_eq!(BUILTIN_THEMES.len(), 16);

    let mut combinations = 0usize;
    for def in &BUILTIN_THEMES {
        for density in [Density::Comfortable, Density::Compact] {
            for glass in [GlassIntensity::Crisp, GlassIntensity::Liquid] {
                let mut cfg = ThemeConfig::default_for(IDLE_RESOURCE_DEFAULTS);
                cfg.appearance = match def.kind {
                    idle_theme_core::ThemeKind::Dark => idle_theme_core::AppearanceMode::Dark,
                    idle_theme_core::ThemeKind::Light => idle_theme_core::AppearanceMode::Light,
                };
                match def.kind {
                    idle_theme_core::ThemeKind::Dark => {
                        cfg.active_dark_theme_id = def.id.as_str().to_string();
                    }
                    idle_theme_core::ThemeKind::Light => {
                        cfg.active_light_theme_id = def.id.as_str().to_string();
                    }
                }
                cfg.density = density;
                cfg.glass = glass;

                let resolved = resolve_theme(&cfg, &registry, IDLE_RESOURCE_DEFAULTS, true);
                let first = emit_theme_css(&resolved, &EmitOptions::root_and_preview());
                let second = emit_theme_css(&resolved, &EmitOptions::root_and_preview());
                assert_eq!(
                    first,
                    second,
                    "non-deterministic CSS for {}",
                    def.id.as_str()
                );
                assert!(first.ends_with('\n'));
                assert!(!first.contains('\r'));
                assert_syntax_balanced(&first, def.id.as_str());
                let lower = first.to_ascii_lowercase();
                assert!(!lower.contains("http://") && !lower.contains("https://"));
                assert!(!lower.contains("@import"));
                combinations += 1;
            }
        }
    }
    assert_eq!(combinations, 64);
}

#[test]
fn cascade_layer_wrapping_flexible_heights_and_tooltip_rules() {
    for (name, css) in [
        ("COMPONENTS_CSS", COMPONENTS_CSS),
        ("SETTINGS_PANEL_CSS", SETTINGS_PANEL_CSS),
        ("BASE_BUNDLE_CSS", BASE_BUNDLE_CSS),
        ("TOAST_BUNDLE_CSS", TOAST_BUNDLE_CSS),
    ] {
        assert!(
            css.contains("@layer idle-theme {"),
            "{name} must wrap rules in @layer idle-theme"
        );
        assert_syntax_balanced(css, name);
    }
    assert!(BASE_BUNDLE_CSS.contains("min-height: var(--it-control-h);"));
    assert!(BASE_BUNDLE_CSS.contains("min-height: var(--it-btn-h);"));
    assert!(BASE_BUNDLE_CSS.contains("white-space: normal;"));
    assert!(BASE_BUNDLE_CSS.contains("width: max-content;"));
    assert!(BASE_BUNDLE_CSS.contains(".it-tooltip-layer {"));
    assert!(DEFINED_IT_CLASSES.contains(&"it-tooltip-layer"));
    assert!(BASE_BUNDLE_CSS.contains("scaleX(var(--it-level-scale))"));
    assert!(BASE_BUNDLE_CSS.contains("--it-slider-detent-pct"));
    assert!(BASE_BUNDLE_CSS.contains(".it-context-menu {"));
    assert!(BASE_BUNDLE_CSS.contains(".it-menu-item {"));
    assert!(BASE_BUNDLE_CSS.contains(".it-slider-field {"));
    assert!(DEFINED_IT_CLASSES.contains(&"it-context-menu"));
    assert!(DEFINED_IT_CLASSES.contains(&"it-signal-bars"));
    assert!(DEFINED_IT_CLASSES.contains(&"it-hotkey-key"));
    assert!(BASE_BUNDLE_CSS.contains("@keyframes it-signal-bar"));
    assert!(BASE_BUNDLE_CSS.contains("[data-it-reduced-motion=\"true\"] .it-signal-bars > span"));
    assert!(BASE_BUNDLE_CSS.contains("conic-gradient("));
    assert!(BASE_BUNDLE_CSS.contains(".it-radio-card .it-card-head::before"));
    assert!(
        BASE_BUNDLE_CSS
            .contains(".it-nav-item.is-active:not(:focus-visible) { box-shadow: inset 3px 0 0")
    );
    assert!(TOAST_BUNDLE_CSS.contains("box-shadow: inset 3px 0 0 var(--it-status-safe)"));
    assert!(BASE_BUNDLE_CSS.contains(".it-empty > .it-icon"));
    assert!(BASE_BUNDLE_CSS.contains(".it-empty.is-error > .it-icon"));
    assert!(BASE_BUNDLE_CSS.contains(".it-strip.is-safe > .it-topbar-zone > .it-icon"));
    let strip_start = BASE_BUNDLE_CSS
        .find(".it-strip {")
        .expect("missing .it-strip rule");
    let strip_end = BASE_BUNDLE_CSS[strip_start..]
        .find('}')
        .expect("unclosed .it-strip rule")
        + strip_start;
    assert!(
        BASE_BUNDLE_CSS[strip_start..=strip_end].contains("border-radius: var(--it-radius-sm);"),
        ".it-strip must use rounded corners when standalone"
    );
    assert!(BASE_BUNDLE_CSS.contains(".it-app-shell > .it-strip"));
    assert!(BASE_BUNDLE_CSS.contains("border-inline: 0; border-top: 0; border-radius: 0;"));
    assert!(
        BASE_BUNDLE_CSS
            .contains(".it-list-row.is-active:not(:focus-visible) { box-shadow: inset 3px 0 0")
    );
    assert!(BASE_BUNDLE_CSS.contains(
        ".it-list-row:first-child { border-start-start-radius: calc(var(--it-radius-md) - 1px);"
    ));
    for legacy_bar in [
        ".it-nav-item.is-active::before",
        ".it-kpi.is-safe::before",
        ".it-banner.is-safe::before",
        ".it-tile.is-safe::before",
        ".it-list-row.is-active::before",
    ] {
        assert!(
            !BASE_BUNDLE_CSS.contains(legacy_bar),
            "detached straight pseudo-element bar must stay removed: {legacy_bar}"
        );
    }
    assert!(!TOAST_BUNDLE_CSS.contains(".it-toast.is-safe::before"));
    assert!(BASE_BUNDLE_CSS.contains(".it-color-input::-webkit-color-swatch-wrapper"));
    assert!(TOKENS_CSS.contains("--it-shadow-popover: inset 0 1px 0"));
    assert!(BASE_BUNDLE_CSS.contains(".it-btn.is-active > .it-icon"));
    assert!(BASE_BUNDLE_CSS.contains(".it-confirm-modal.is-danger"));
    assert!(BASE_BUNDLE_CSS.contains("radial-gradient(80% 55% at 50% 0%"));
    assert!(BASE_BUNDLE_CSS.contains(".it-hotkey-input:not(.is-recording)"));
    assert!(TOKENS_CSS.contains("[data-it-kind=\"dark\"]"));
    assert!(TOKENS_CSS.contains("[data-it-kind=\"light\"]"));
    assert!(
        TOKENS_CSS.contains(
            "--it-bg-scrim: color-mix(in oklch, var(--it-text-primary) 34%, transparent);"
        )
    );
    assert!(TOKENS_CSS.contains(
        "--it-status-danger-soft: color-mix(in oklch, var(--it-status-danger) 9%, var(--it-bg-surface));"
    ));
    assert!(!BASE_BUNDLE_CSS.contains(".it-chip.is-deafened { opacity: 0.85; }"));
    assert!(BASE_BUNDLE_CSS.contains(".it-slide-confirm.is-confirmed .it-slide-label"));
    assert!(BASE_BUNDLE_CSS.contains(".it-progress.is-indeterminate .it-progress-fill"));
    assert!(BASE_BUNDLE_CSS.contains("@keyframes it-progress-indeterminate"));
    assert!(BASE_BUNDLE_CSS.contains("@keyframes it-progress-indeterminate-rtl"));
    assert!(BASE_BUNDLE_CSS.contains(".it-status-row"));
    assert!(DEFINED_IT_CLASSES.contains(&"it-status-row"));
    assert!(BASE_BUNDLE_CSS.contains(":not([data-it-kind=\"light\"] [data-it-kind=\"dark\"] *)"));
    assert!(TOAST_BUNDLE_CSS.contains(":not([data-it-kind=\"light\"] [data-it-kind=\"dark\"] *)"));
}

#[test]
fn vibe_grid_uses_wrapping_flex_layout_without_equal_track_overflow() {
    let start = SETTINGS_PANEL_CSS
        .find(".it-vibe-grid {")
        .expect("missing .it-vibe-grid rule");
    let block_rest = &SETTINGS_PANEL_CSS[start..];
    let end = block_rest.find('}').expect("unclosed .it-vibe-grid rule");
    let block = &block_rest[..=end];

    assert!(
        block.contains("display: flex;"),
        ".it-vibe-grid must use display: flex, got:\n{block}"
    );
    assert!(
        block.contains("flex-wrap: wrap;"),
        ".it-vibe-grid must wrap items, got:\n{block}"
    );
    assert!(
        SETTINGS_PANEL_CSS.contains(".it-vibe-grid > .it-switch {"),
        "expected .it-vibe-grid > .it-switch rule in SETTINGS_PANEL_CSS"
    );
    assert!(
        !SETTINGS_PANEL_CSS.contains("repeat(auto-fit, minmax(220px, 1fr))"),
        "SETTINGS_PANEL_CSS must not use equal 220px auto-fit tracks that cause segmented controls to overflow"
    );
}

fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let bytes = css.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                if bytes[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            i += 2;
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

fn assert_syntax_balanced(css: &str, label: &str) {
    assert!(
        !css.contains("/*") || css.matches("/*").count() == css.matches("*/").count(),
        "{label}: unclosed CSS comment"
    );
    let stripped = strip_comments(css);
    let mut braces = 0i32;
    let mut parens = 0i32;
    for ch in stripped.chars() {
        match ch {
            '{' => braces += 1,
            '}' => {
                braces -= 1;
                assert!(braces >= 0, "{label}: unmatched '}}'");
            }
            '(' => parens += 1,
            ')' => {
                parens -= 1;
                assert!(parens >= 0, "{label}: unmatched ')'");
            }
            _ => {}
        }
    }
    assert_eq!(braces, 0, "{label}: unbalanced braces");
    assert_eq!(parens, 0, "{label}: unbalanced parens");
}

fn contains_hex_color(css: &str) -> bool {
    let bytes = css.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'#' {
            let hex_len = bytes[i + 1..]
                .iter()
                .take_while(|c| c.is_ascii_hexdigit())
                .count();
            if matches!(hex_len, 3 | 4 | 6 | 8) {
                return true;
            }
        }
    }
    false
}

fn contains_standalone_oklch(lower: &str) -> bool {
    lower.contains("oklch(")
}

fn assert_tokenized_declarations(css: &str, name: &str) {
    for raw_line in css.lines() {
        let line = raw_line.trim();
        let Some((prop, val_raw)) = line.split_once(':') else {
            continue;
        };
        let prop = prop.trim();
        if prop.starts_with("--") || prop.starts_with('@') || line.ends_with('{') {
            continue;
        }
        let is_checked = prop == "gap"
            || prop == "row-gap"
            || prop == "column-gap"
            || prop == "border-radius"
            || prop == "font-size"
            || prop == "z-index"
            || prop == "margin"
            || prop.starts_with("margin-")
            || prop == "padding"
            || prop.starts_with("padding-");
        if !is_checked {
            continue;
        }
        let val = val_raw.trim().trim_end_matches(';').trim();
        if val.contains("var(--it-") || val.starts_with("calc(") {
            continue;
        }
        for tok in val.split_whitespace() {
            let allowed = matches!(tok, "0" | "0px" | "50%" | "100%" | "auto" | "inherit");
            assert!(
                allowed,
                "{name}: untokenized literal '{tok}' in '{prop}: {val}'"
            );
        }
    }
}

fn extract_var_refs(css: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = css;
    while let Some(idx) = rest.find("var(") {
        let after = &rest[idx + 4..];
        let trimmed = after.trim_start();
        let name: String = trimmed
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if name.starts_with("--") {
            out.push(name);
        }
        rest = after;
    }
    out
}

fn extract_var_defs(css: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw_line in css.lines() {
        let line = raw_line.trim();
        if line.starts_with("--")
            && let Some((name, _)) = line.split_once(':')
        {
            out.push(name.trim().to_string());
        }
    }
    out
}

fn extract_it_classes(css: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw_line in css.lines() {
        let line = raw_line.trim();
        if !line.contains('{') && !line.ends_with(',') {
            continue;
        }
        let header = line.split('{').next().unwrap_or(line);
        let bytes = header.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'.' && header[i + 1..].starts_with("it-") {
                let name: String = header[i + 1..]
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                    .collect();
                out.push(name);
                i += 1;
            } else {
                i += 1;
            }
        }
    }
    out
}

fn check_backdrop_filter_leaf_rules(css: &str, allowed: &BTreeSet<&str>, label: &str) {
    let mut pending_selectors = Vec::new();
    let mut in_rule = false;
    for raw_line in css.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if !in_rule {
            if line.ends_with('{') {
                let head = line.trim_end_matches('{').trim();
                if head.starts_with('@') {
                    continue;
                }
                pending_selectors.extend(head.split(',').map(|s| s.trim().to_string()));
                in_rule = true;
            } else if line.ends_with(',') {
                pending_selectors.push(line.trim_end_matches(',').trim().to_string());
            }
        } else if line == "}" {
            pending_selectors.clear();
            in_rule = false;
        } else if line.starts_with("backdrop-filter:")
            || line.starts_with("-webkit-backdrop-filter:")
        {
            let value = line.split_once(':').map(|(_, v)| v).unwrap_or("").trim();
            if value != "none;" && value != "none" {
                for sel in &pending_selectors {
                    assert!(
                        allowed.contains(sel.as_str()),
                        "{label}: non-leaf selector '{sel}' declares backdrop-filter: {value}"
                    );
                }
            }
        }
    }
}
