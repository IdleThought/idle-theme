//! JSON backward-compatibility fixtures for all 4 `Idle*` apps (`--features json`).

use idle_theme_core::{
    AmbientGlowLevel, AppearanceMode, AreaFillOpacity, ChartColorMode, CornerStyle, Density,
    GlassIntensity, HexColor, IDLE_MARKET_DEFAULTS, IDLE_RESOURCE_DEFAULTS,
    IDLE_SIM_CRAFT_DEFAULTS, IDLE_SYNC_DEFAULTS, LegacyOrCanonicalTheme, LineStrokeStyle,
    ThemeConfig, ThemeDefinition, ThemeError, ThemeKind, ThemeRegistry, load_config_json,
    save_config_json,
};

#[test]
fn idle_market_series_price_aliases_roundtrip() {
    let json = r##"{
        "id": "market-custom",
        "name": "Market Custom",
        "polarity": "dark",
        "palette": {
            "bg_canvas": "#0d1117",
            "bg_surface": "#141a24",
            "bg_elevated": "#1c2433",
            "border_default": "#2a3447",
            "text_primary": "#e6edf7",
            "text_secondary": "#9fb0c7",
            "text_muted": "#8899b0",
            "accent_primary": "#2dd4bf",
            "accent_secondary": "#38bdf8",
            "status_safe": "#34d399",
            "status_warn": "#fbbf24",
            "status_danger": "#f87171",
            "series_price": "#2dd4bf",
            "series_vwap": "#38bdf8",
            "series_bull": "#34d399",
            "series_spy": "#22d3ee",
            "series_shadow": "#f472b6",
            "series_volume": "#fb923c",
            "series_bear": "#f87171",
            "series_signal": "#fde047"
        }
    }"##;

    let def = ThemeDefinition::from_json_str(json).expect("market json should parse");
    assert_eq!(def.id.as_str(), "market-custom");
    assert_eq!(def.kind, ThemeKind::Dark);
    assert_eq!(def.palette.series_1, HexColor::from_hex_u32(0x2dd4bf));
    assert_eq!(def.palette.series_2, HexColor::from_hex_u32(0x38bdf8));
    assert_eq!(def.palette.series_3, HexColor::from_hex_u32(0x34d399));
    assert_eq!(def.palette.series_4, HexColor::from_hex_u32(0x22d3ee));
    assert_eq!(def.palette.series_5, HexColor::from_hex_u32(0xf472b6));
    assert_eq!(def.palette.series_6, HexColor::from_hex_u32(0xfb923c));
    assert_eq!(def.palette.series_7, HexColor::from_hex_u32(0xf87171));
    assert_eq!(def.palette.series_8, HexColor::from_hex_u32(0xfde047));

    let serialized = def.to_json_pretty().expect("serialize market theme");
    assert!(serialized.contains("\"series_1\""));
    assert!(!serialized.contains("\"series_price\""));
    let roundtrip = ThemeDefinition::from_json_str(&serialized).expect("roundtrip");
    assert_eq!(roundtrip, def);

    let market_cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
    let saved = save_config_json(&market_cfg).expect("save market config");
    let loaded = load_config_json(&saved, IDLE_MARKET_DEFAULTS).expect("load market config");
    assert_eq!(loaded.glass, GlassIntensity::Liquid);
    assert_eq!(loaded.glow, AmbientGlowLevel::Subtle);
    assert_eq!(loaded.corners, CornerStyle::Modern);
    assert_eq!(loaded.density, Density::Comfortable);
}

#[test]
fn idle_resource_series_cpu_aliases_and_partial_config() {
    let theme_json = r##"{
        "id": "resource-custom",
        "name": "Resource Custom",
        "kind": "dark",
        "palette": {
            "bg_canvas": "#0d1117",
            "bg_surface": "#141a24",
            "bg_elevated": "#1c2433",
            "border_default": "#2a3447",
            "text_primary": "#e6edf7",
            "text_secondary": "#9fb0c7",
            "text_muted": "#8899b0",
            "accent_primary": "#38bdf8",
            "accent_secondary": "#a78bfa",
            "status_safe": "#34d399",
            "status_warn": "#fbbf24",
            "status_danger": "#f87171",
            "series_cpu": "#2dd4bf",
            "series_ram": "#38bdf8",
            "series_gpu": "#34d399",
            "series_net_down": "#22d3ee",
            "series_net_up": "#f472b6",
            "series_disk": "#fb923c",
            "series_temp": "#f87171",
            "series_pinned": "#fde047"
        }
    }"##;

    let def = ThemeDefinition::from_json_str(theme_json).expect("resource theme json");
    assert_eq!(def.palette.series_1, HexColor::from_hex_u32(0x2dd4bf));
    assert_eq!(def.palette.series_2, HexColor::from_hex_u32(0x38bdf8));
    assert_eq!(def.palette.series_3, HexColor::from_hex_u32(0x34d399));
    assert_eq!(def.palette.series_4, HexColor::from_hex_u32(0x22d3ee));
    assert_eq!(def.palette.series_5, HexColor::from_hex_u32(0xf472b6));
    assert_eq!(def.palette.series_6, HexColor::from_hex_u32(0xfb923c));
    assert_eq!(def.palette.series_7, HexColor::from_hex_u32(0xf87171));
    assert_eq!(def.palette.series_8, HexColor::from_hex_u32(0xfde047));

    // Legacy idle-resource ThemeConfig omitting glass, glow, corners, density, accent_swatch_id.
    let partial_cfg = r##"{
        "appearance": "system",
        "active_dark_theme_id": "tokyo-night",
        "active_light_theme_id": "warm-paper",
        "vibe": {
            "oled_pure_black": true,
            "accent_override": "#38bdf8"
        }
    }"##;
    let cfg = load_config_json(partial_cfg, IDLE_RESOURCE_DEFAULTS).expect("partial cfg");
    assert_eq!(cfg.appearance, AppearanceMode::FollowWindows);
    assert_eq!(cfg.active_dark_theme_id, "tokyo-night");
    assert_eq!(cfg.active_light_theme_id, "warm-paper");
    assert_eq!(cfg.glass, GlassIntensity::Crisp);
    assert_eq!(cfg.glow, AmbientGlowLevel::Off);
    assert_eq!(cfg.corners, CornerStyle::Modern);
    assert_eq!(cfg.density, Density::Comfortable);
    assert_eq!(cfg.accent_swatch_id, None);
    assert!(cfg.vibe.oled_pure_black);
    assert_eq!(
        cfg.vibe.accent_override,
        Some(HexColor::from_hex_u32(0x38bdf8))
    );
    assert_eq!(cfg.vibe.chart_color_mode, ChartColorMode::MultiColor);
    assert_eq!(cfg.vibe.line_stroke, LineStrokeStyle::Crisp);
    assert_eq!(cfg.vibe.area_fill, AreaFillOpacity::Subtle);
    assert_eq!(cfg.vibe.ui_font_scale_pct, 100);
}

#[test]
fn idle_sync_lime_spark_config_roundtrip() {
    let sync_json = r##"{
        "appearance": "dark",
        "active_dark_theme_id": "idle-midnight",
        "active_light_theme_id": "idle-daylight",
        "accent_swatch_id": "lime-spark",
        "glass": "crisp",
        "glow": "subtle",
        "corners": "modern",
        "density": "comfortable",
        "vibe": {
            "oled_pure_black": false,
            "accent_override": null,
            "chart_color_mode": "multi_color",
            "line_stroke": "bold",
            "area_fill": "vibrant",
            "ui_font_scale_pct": 110
        }
    }"##;

    let cfg = load_config_json(sync_json, IDLE_SYNC_DEFAULTS).expect("sync cfg");
    assert_eq!(cfg.accent_swatch_id.as_deref(), Some("lime-spark"));
    assert_eq!(cfg.glass, GlassIntensity::Crisp);
    assert_eq!(cfg.glow, AmbientGlowLevel::Subtle);
    assert_eq!(cfg.vibe.line_stroke, LineStrokeStyle::Bold);
    assert_eq!(cfg.vibe.area_fill, AreaFillOpacity::Vibrant);
    assert_eq!(cfg.vibe.ui_font_scale_pct, 110);

    let saved = save_config_json(&cfg).expect("save sync cfg");
    let reloaded = load_config_json(&saved, IDLE_SYNC_DEFAULTS).expect("reload sync cfg");
    assert_eq!(reloaded, cfg);
}

#[test]
fn idle_sim_craft_legacy_strings_upgrade_to_canonical_with_cyan_pulse() {
    let dark_cfg = load_config_json("\"dark\"", IDLE_SIM_CRAFT_DEFAULTS).expect("legacy dark");
    assert_eq!(dark_cfg.appearance, AppearanceMode::Dark);
    assert_eq!(dark_cfg.active_dark_theme_id, "idle-midnight");
    assert_eq!(dark_cfg.accent_swatch_id.as_deref(), Some("cyan-pulse"));
    assert_eq!(dark_cfg.glass, GlassIntensity::Crisp);
    assert_eq!(dark_cfg.glow, AmbientGlowLevel::Off);

    let light_union: LegacyOrCanonicalTheme =
        serde_json::from_str("\"light\"").expect("legacy light union");
    let light_cfg = light_union.into_theme_config(IDLE_SIM_CRAFT_DEFAULTS);
    assert_eq!(light_cfg.appearance, AppearanceMode::Light);
    assert_eq!(light_cfg.active_light_theme_id, "idle-daylight");
    assert_eq!(light_cfg.accent_swatch_id.as_deref(), Some("cyan-pulse"));

    let saved = save_config_json(&light_cfg).expect("save upgraded sim-craft cfg");
    let reloaded = load_config_json(&saved, IDLE_SIM_CRAFT_DEFAULTS).expect("reload upgraded");
    assert_eq!(reloaded, light_cfg);
}

#[test]
fn registry_json_import_rejects_builtin_override_and_bad_hex() {
    let mut reg = ThemeRegistry::new();
    let builtin_json = reg
        .export_theme_json("idle-midnight")
        .expect("export builtin");
    assert!(matches!(
        reg.import_custom_json(&builtin_json),
        Err(ThemeError::BuiltinThemeImmutable { .. })
    ));

    let bad_hex = builtin_json
        .replace("\"idle-midnight\"", "\"bad-custom\"")
        .replace("#0d1117", "not-a-hex");
    assert!(matches!(
        reg.import_custom_json(&bad_hex),
        Err(ThemeError::Json { .. })
    ));

    let bad_id = builtin_json.replace("\"idle-midnight\"", "\"Bad Id\"");
    assert!(matches!(
        reg.import_custom_json(&bad_id),
        Err(ThemeError::Json { .. })
    ));
}

#[test]
fn legacy_builtin_key_deserializes_and_roundtrips_to_is_builtin() {
    let base_template = |builtin_line: &str| {
        format!(
            r##"{{
        "id": "legacy-builtin-theme",
        "name": "Legacy Builtin Fixture",
        "kind": "dark",
        {builtin_line}
        "palette": {{
            "bg_canvas": "#0d1117",
            "bg_surface": "#141a24",
            "bg_elevated": "#1c2433",
            "border_default": "#2a3447",
            "text_primary": "#e6edf7",
            "text_secondary": "#9fb0c7",
            "text_muted": "#8899b0",
            "accent_primary": "#2dd4bf",
            "accent_secondary": "#38bdf8",
            "status_safe": "#34d399",
            "status_warn": "#fbbf24",
            "status_danger": "#f87171",
            "series_1": "#2dd4bf",
            "series_2": "#38bdf8",
            "series_3": "#34d399",
            "series_4": "#22d3ee",
            "series_5": "#f472b6",
            "series_6": "#fb923c",
            "series_7": "#f87171",
            "series_8": "#fde047"
        }}
    }}"##
        )
    };

    let false_json = base_template("\"builtin\": false,");
    let def_false = ThemeDefinition::from_json_str(&false_json).expect("parse builtin=false");
    assert!(!def_false.is_builtin);
    let ser_false = def_false.to_json_pretty().expect("serialize false");
    assert!(ser_false.contains("\"is_builtin\": false"));
    assert!(!ser_false.contains("\"builtin\":"));
    assert_eq!(
        ThemeDefinition::from_json_str(&ser_false).expect("roundtrip false"),
        def_false
    );

    let true_json = base_template("\"builtin\": true,");
    let def_true = ThemeDefinition::from_json_str(&true_json).expect("parse builtin=true");
    assert!(def_true.is_builtin);
    let ser_true = def_true.to_json_pretty().expect("serialize true");
    assert!(ser_true.contains("\"is_builtin\": true"));
    assert!(!ser_true.contains("\"builtin\":"));
    assert_eq!(
        ThemeDefinition::from_json_str(&ser_true).expect("roundtrip true"),
        def_true
    );

    let omitted_json = base_template("");
    let def_omitted = ThemeDefinition::from_json_str(&omitted_json).expect("parse omitted");
    assert!(!def_omitted.is_builtin);

    let mut reg = ThemeRegistry::new();
    let imported_false = reg
        .import_custom_json(&false_json)
        .expect("import custom builtin=false");
    assert!(!imported_false.is_builtin);

    let imported_true = reg
        .import_custom_json(&true_json)
        .expect("import custom builtin=true normalized");
    assert!(!imported_true.is_builtin);
}
