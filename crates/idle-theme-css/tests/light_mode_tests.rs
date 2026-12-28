//! Regression tests for polarity-aware light/dark glass, glow, and shadow emission.

use idle_theme_core::{
    AppearanceMode, GlassIntensity, IDLE_MARKET_DEFAULTS, ThemeConfig, ThemeRegistry, resolve_theme,
};
use idle_theme_css::{EmitOptions, emit_theme_css};

#[test]
fn light_and_dark_emit_polarity_aware_glass_and_shadows() {
    let registry = ThemeRegistry::new();

    let mut light_cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
    light_cfg.appearance = AppearanceMode::Light;
    light_cfg.active_light_theme_id = "idle-daylight".to_string();
    light_cfg.glass = GlassIntensity::Crisp;
    let light_crisp = emit_theme_css(
        &resolve_theme(&light_cfg, &registry, IDLE_MARKET_DEFAULTS, false),
        &EmitOptions::root(),
    );
    assert!(light_crisp.contains("--it-glass-popover: var(--it-bg-surface);"));
    for prop in ["--it-shadow-popover:", "--it-shadow-modal:"] {
        let line = light_crisp
            .lines()
            .find(|l| l.trim_start().starts_with(prop))
            .expect("missing shadow var in light crisp");
        assert!(line.contains("var(--it-text-primary)"), "{line}");
        assert!(!line.contains("var(--it-bg-canvas)"), "{line}");
    }

    light_cfg.glass = GlassIntensity::Liquid;
    let light_liquid = emit_theme_css(
        &resolve_theme(&light_cfg, &registry, IDLE_MARKET_DEFAULTS, false),
        &EmitOptions::root(),
    );
    assert!(light_liquid.contains(
        "--it-glass-sheen: linear-gradient(180deg, color-mix(in oklch, var(--it-bg-surface) 65%, transparent), transparent);"
    ));
    for prop in ["--it-shadow-popover:", "--it-shadow-modal:"] {
        let line = light_liquid
            .lines()
            .find(|l| l.trim_start().starts_with(prop))
            .expect("missing shadow var in light liquid");
        assert!(line.contains("var(--it-text-primary)"), "{line}");
        assert!(!line.contains("var(--it-bg-canvas)"), "{line}");
    }

    let mut dark_cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
    dark_cfg.appearance = AppearanceMode::Dark;
    dark_cfg.active_dark_theme_id = "idle-midnight".to_string();
    dark_cfg.glass = GlassIntensity::Crisp;
    let dark_crisp = emit_theme_css(
        &resolve_theme(&dark_cfg, &registry, IDLE_MARKET_DEFAULTS, true),
        &EmitOptions::root(),
    );
    assert!(dark_crisp.contains("--it-glass-popover: var(--it-bg-elevated);"));
    for prop in ["--it-shadow-popover:", "--it-shadow-modal:"] {
        let line = dark_crisp
            .lines()
            .find(|l| l.trim_start().starts_with(prop))
            .expect("missing shadow var in dark crisp");
        assert!(line.contains("var(--it-bg-canvas)"), "{line}");
    }
}
