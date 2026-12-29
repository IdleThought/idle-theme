//! Core parity, alias, swatch, registry, Copy, and vibe-propagation tests.

use core::mem::size_of;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use idle_theme_core::{
    AccentSwatchId, AmbientGlowLevel, AppearanceMode, BUILTIN_SWATCHES, BUILTIN_THEMES,
    ChartColorMode, CornerStyle, DARK_THEMES, Density, GlassIntensity, HexColor,
    IDLE_MARKET_DEFAULTS, IDLE_ORCHESTRATION_DEFAULTS, IDLE_RESOURCE_DEFAULTS,
    IDLE_SIM_CRAFT_DEFAULTS, IDLE_SYNC_DEFAULTS, LIGHT_THEMES, ResolvedTheme, Rgb8, Rgba8,
    StatusInks, ThemeConfig, ThemeDefinition, ThemeError, ThemeId, ThemeKind, ThemePalette,
    ThemeRegistry, VibeTweaks, apply_vibe_tweaks, enforce_distinct_profile_themes,
    find_builtin_theme, find_swatch, resolve_legacy_swatch, resolve_legacy_swatch_hex,
    resolve_theme, resolve_theme_alias, slugify_theme_id, validate_theme_id,
};

fn assert_copy<T: Copy>() {}

fn parse_spec_theme_tables() -> BTreeMap<String, BTreeMap<String, String>> {
    let spec_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/spec/002-tokens-density-guidelines.md");
    let content = fs::read_to_string(&spec_path).expect("spec 002 should be readable");
    let lines: Vec<&str> = content.lines().collect();
    let mut result: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();

    for (idx, line) in lines.iter().enumerate() {
        if !line.starts_with("| Slot |") {
            continue;
        }
        let cols: Vec<String> = line
            .split('|')
            .map(|c| c.trim().trim_matches('`').to_string())
            .filter(|c| !c.is_empty())
            .collect();
        if cols.len() < 2 || cols[1].contains("idle-sim-craft") {
            continue;
        }
        for id in &cols[1..] {
            result.entry(id.clone()).or_default();
        }
        for row in lines.iter().skip(idx + 2) {
            if !row.starts_with('|') {
                break;
            }
            let vals: Vec<String> = row
                .split('|')
                .map(|c| c.trim().trim_matches('`').to_string())
                .filter(|c| !c.is_empty())
                .collect();
            assert_eq!(vals.len(), cols.len(), "row width mismatch: {row}");
            let slot = &vals[0];
            for (col_idx, theme_id) in cols[1..].iter().enumerate() {
                result
                    .entry(theme_id.clone())
                    .or_default()
                    .insert(slot.clone(), vals[col_idx + 1].to_ascii_lowercase());
            }
        }
    }

    result
}

fn parse_spec_swatches() -> Vec<(String, String, String, String)> {
    let spec_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/spec/002-tokens-density-guidelines.md");
    let content = fs::read_to_string(&spec_path).expect("spec 002 should be readable");
    let mut rows = Vec::new();
    let mut in_table = false;

    for line in content.lines() {
        if line.starts_with("| # | Canonical Swatch ID |") {
            in_table = true;
            continue;
        }
        if in_table {
            if line.starts_with("| :-:") {
                continue;
            }
            if !line.starts_with('|') {
                break;
            }
            let cols: Vec<&str> = line
                .split('|')
                .map(str::trim)
                .filter(|c| !c.is_empty())
                .collect();
            assert!(cols.len() >= 6, "unexpected swatch row: {line}");
            let id = cols[1].trim_matches('*').trim_matches('`').to_string();
            let name = cols[2].trim_matches('`').to_string();
            let dark_hex = cols[3]
                .split(' ')
                .next()
                .unwrap_or("")
                .trim_matches('`')
                .to_ascii_lowercase();
            let light_hex = cols[5]
                .split(' ')
                .next()
                .unwrap_or("")
                .trim_matches('`')
                .to_ascii_lowercase();
            rows.push((id, name, dark_hex, light_hex));
        }
    }

    rows
}

#[test]
fn spec_002_exact_16x20_hex_parity() {
    let spec_themes = parse_spec_theme_tables();
    assert_eq!(DARK_THEMES.len(), 10);
    assert_eq!(LIGHT_THEMES.len(), 6);
    assert_eq!(BUILTIN_THEMES.len(), 16);
    assert_eq!(spec_themes.len(), 16);

    let mut verified_slots = 0usize;
    for theme in &BUILTIN_THEMES {
        let expected_slots = spec_themes
            .get(theme.id.as_str())
            .unwrap_or_else(|| panic!("missing spec theme '{}'", theme.id));
        assert_eq!(expected_slots.len(), 20);
        assert!(theme.is_builtin);

        for (slot_name, color) in theme.palette.slots() {
            let expected_hex = expected_slots
                .get(slot_name)
                .unwrap_or_else(|| panic!("missing slot '{slot_name}' in '{}'", theme.id));
            assert_eq!(
                color.to_hex_string(),
                *expected_hex,
                "hex drift for {}.{}",
                theme.id,
                slot_name
            );
            verified_slots += 1;
        }
    }

    assert_eq!(verified_slots, 320);
}

#[test]
fn display_names_and_global_violet_rename() {
    let royal_dark = find_builtin_theme("kit-violet-dark").expect("kit-violet-dark must exist");
    let royal_light = find_builtin_theme("kit-violet-light").expect("kit-violet-light must exist");
    assert_eq!(royal_dark.name, "Royal Violet");
    assert_eq!(royal_dark.kind, ThemeKind::Dark);
    assert_eq!(royal_light.name, "Royal Violet Daylight");
    assert_eq!(royal_light.kind, ThemeKind::Light);
}

#[test]
fn legacy_theme_aliases_and_sim_craft_defaults() {
    assert_eq!(resolve_theme_alias("dark"), "idle-midnight");
    assert_eq!(resolve_theme_alias("light"), "idle-daylight");
    assert_eq!(resolve_theme_alias(" tokyo-night "), "tokyo-night");

    assert_eq!(
        find_builtin_theme("dark").expect("dark alias").id.as_str(),
        "idle-midnight"
    );
    assert_eq!(
        find_builtin_theme("light")
            .expect("light alias")
            .id
            .as_str(),
        "idle-daylight"
    );

    assert_eq!(IDLE_MARKET_DEFAULTS.glass, GlassIntensity::Liquid);
    const { assert!(IDLE_MARKET_DEFAULTS.supports_dual_profile) };
    assert_eq!(IDLE_MARKET_DEFAULTS.default_accent_swatch_id, None);

    assert_eq!(IDLE_RESOURCE_DEFAULTS.glass, GlassIntensity::Crisp);
    const { assert!(!IDLE_RESOURCE_DEFAULTS.supports_dual_profile) };

    assert_eq!(IDLE_SYNC_DEFAULTS.glass, GlassIntensity::Crisp);
    const { assert!(!IDLE_SYNC_DEFAULTS.supports_dual_profile) };

    assert_eq!(IDLE_SIM_CRAFT_DEFAULTS.glass, GlassIntensity::Crisp);
    assert_eq!(
        IDLE_SIM_CRAFT_DEFAULTS.default_accent_swatch_id,
        Some(AccentSwatchId::CyanPulse)
    );

    assert_eq!(IDLE_ORCHESTRATION_DEFAULTS.glass, GlassIntensity::Crisp);
    assert_eq!(IDLE_ORCHESTRATION_DEFAULTS.glow, AmbientGlowLevel::Subtle);
    const { assert!(!IDLE_ORCHESTRATION_DEFAULTS.supports_dual_profile) };
    assert_eq!(IDLE_ORCHESTRATION_DEFAULTS.default_accent_swatch_id, None);

    let sim_cfg = ThemeConfig::default_for(IDLE_SIM_CRAFT_DEFAULTS);
    assert_eq!(sim_cfg.accent_swatch_id.as_deref(), Some("cyan-pulse"));
    let upgraded = ThemeConfig::from_legacy_mode("light", IDLE_SIM_CRAFT_DEFAULTS);
    assert_eq!(upgraded.appearance, AppearanceMode::Light);
    assert_eq!(upgraded.active_light_theme_id, "idle-daylight");
    assert_eq!(upgraded.accent_swatch_id.as_deref(), Some("cyan-pulse"));
}

#[test]
fn spec_002_swatches_and_all_8_legacy_mappings() {
    let spec_swatches = parse_spec_swatches();
    assert_eq!(BUILTIN_SWATCHES.len(), 11);
    assert_eq!(spec_swatches.len(), 11);

    for (sw, (spec_id, spec_name, spec_dark, spec_light)) in
        BUILTIN_SWATCHES.iter().zip(spec_swatches.iter())
    {
        assert_eq!(sw.id.as_str(), spec_id);
        assert_eq!(sw.name, spec_name);
        assert_eq!(sw.dark_hex.to_hex_string(), *spec_dark);
        assert_eq!(sw.light_hex.to_hex_string(), *spec_light);
    }

    assert!(find_swatch("mint-frost").is_some());
    assert!(find_swatch("lime-spark").is_some());

    let legacy_mappings = [
        ("electric-sky", "#38bdf8", AccentSwatchId::CyanPulse),
        ("emerald", "#10b981", AccentSwatchId::ObsidianEmerald),
        ("violet", "#8b5cf6", AccentSwatchId::SoftLavender),
        ("amber-gold", "#f59e0b", AccentSwatchId::AmberGold),
        ("rose", "#f43f5e", AccentSwatchId::AuroraRose),
        ("cyan", "#06b6d4", AccentSwatchId::ElectricTeal),
        ("tangerine", "#f97316", AccentSwatchId::CoralFlame),
        ("cobalt", "#3b82f6", AccentSwatchId::SapphireIce),
    ];

    for (legacy_id, legacy_hex, expected) in legacy_mappings {
        assert_eq!(resolve_legacy_swatch(legacy_id), Some(expected));
        assert_eq!(
            resolve_legacy_swatch(&legacy_hex.to_ascii_uppercase()),
            Some(expected)
        );
        let parsed = HexColor::parse(legacy_hex).expect("valid legacy hex");
        assert_eq!(resolve_legacy_swatch_hex(parsed), Some(expected));
        assert_eq!(find_swatch(legacy_id).expect("resolved").id, expected);
    }
    assert_eq!(resolve_legacy_swatch("unknown-swatch"), None);
}

#[test]
fn size_of_and_zero_alloc_color_accessors() {
    assert_copy::<Rgb8>();
    assert_copy::<Rgba8>();
    assert_copy::<HexColor>();
    assert_copy::<ThemePalette>();
    assert_copy::<VibeTweaks>();
    assert_copy::<StatusInks>();
    assert_copy::<ResolvedTheme>();

    assert_eq!(size_of::<Rgb8>(), 3);
    assert_eq!(size_of::<Rgba8>(), 4);
    assert_eq!(size_of::<ThemePalette>(), 60);
    assert!(
        size_of::<ResolvedTheme>() <= 256,
        "ResolvedTheme was {} bytes",
        size_of::<ResolvedTheme>()
    );

    const SAMPLE: HexColor = HexColor::from_rgb(0x2d, 0xd4, 0xbf);
    assert_eq!(SAMPLE.as_rgb_array(), [0x2d, 0xd4, 0xbf]);
    assert_eq!(SAMPLE.as_rgba_array(0x80), [0x2d, 0xd4, 0xbf, 0x80]);
    assert_eq!(SAMPLE.as_rgba_tuple(0xff), (0x2d, 0xd4, 0xbf, 0xff));
    assert_eq!(SAMPLE.to_colorref(), 0x00bf_d42d);
    assert_eq!(&SAMPLE.as_hex_array(), b"#2dd4bf");
    assert_eq!(SAMPLE.as_bgra_premul(0xff), [0xbf, 0xd4, 0x2d, 0xff]);

    let half = HexColor::from_rgb(200, 100, 50).as_bgra_premul(128);
    assert_eq!(half, [25, 50, 100, 128]);
}

#[test]
fn vibe_tweaks_propagate_into_resolved_colors() {
    let registry = ThemeRegistry::new();
    let mut cfg = ThemeConfig::default_for(IDLE_RESOURCE_DEFAULTS);
    cfg.appearance = AppearanceMode::Dark;
    cfg.active_dark_theme_id = "idle-midnight".to_string();
    cfg.accent_swatch_id = Some("lime-spark".to_string());
    cfg.vibe.oled_pure_black = true;
    cfg.vibe.chart_color_mode = ChartColorMode::Monochrome;
    cfg.vibe.ui_font_scale_pct = 200;

    let resolved = resolve_theme(&cfg, &registry, IDLE_RESOURCE_DEFAULTS, true);
    assert_eq!(resolved.theme_id(), "idle-midnight");
    assert_eq!(resolved.canvas_rgb_array(), [0, 0, 0]);
    assert_eq!(resolved.canvas_rgba(), [0, 0, 0, 255]);
    assert_eq!(resolved.canvas_rgba_tuple(), (0, 0, 0, 255));
    assert_eq!(
        resolved.effective_palette().accent_primary,
        AccentSwatchId::LimeSpark.swatch().dark_hex
    );
    assert_eq!(resolved.font_scale_pct, 135);
    assert_eq!(resolved.vibe.ui_font_scale_pct, 135);
    assert_eq!(
        resolved.effective_palette().series_1,
        resolved.effective_palette().accent_primary
    );
    assert_ne!(
        resolved.effective_palette().series_2,
        resolved.base_palette().series_2
    );

    // Override takes precedence over swatch; OLED does not alter light canvas.
    let override_hex = HexColor::from_hex_u32(0x035388);
    let mut light_vibe = cfg.vibe;
    light_vibe.accent_override = Some(override_hex);
    light_vibe.set_font_scale_pct(40);
    assert_eq!(light_vibe.effective_font_scale_pct(), 85);

    let light_base = find_builtin_theme("idle-daylight").expect("daylight");
    let tweaked_light = apply_vibe_tweaks(
        light_base.palette,
        ThemeKind::Light,
        Some(AccentSwatchId::LimeSpark),
        light_vibe,
    );
    assert_eq!(tweaked_light.bg_canvas, light_base.palette.bg_canvas);
    assert_eq!(tweaked_light.accent_primary, override_hex);

    // Explicitly clearing accent_swatch_id stays "Theme Default" even on idle-sim-craft.
    let mut sim_cleared = ThemeConfig::default_for(IDLE_SIM_CRAFT_DEFAULTS);
    sim_cleared.accent_swatch_id = None;
    let sim_resolved = resolve_theme(&sim_cleared, &registry, IDLE_SIM_CRAFT_DEFAULTS, true);
    assert_eq!(sim_resolved.accent_swatch, None);
    assert_eq!(
        sim_resolved.effective_palette().accent_primary,
        sim_resolved.base_palette().accent_primary
    );
}

#[test]
fn registry_crud_distinct_profiles_and_id_validation() {
    assert!(validate_theme_id("my-theme_01").is_ok());
    assert!(validate_theme_id("").is_err());
    assert!(validate_theme_id("Upper").is_err());
    assert!(validate_theme_id(&"a".repeat(65)).is_err());

    let slug = slugify_theme_id("Neon Sunset! 2026").expect("slugify");
    assert_eq!(slug.as_str(), "neon-sunset-2026");

    let mut reg = ThemeRegistry::new();
    let custom_id = ThemeId::parse("custom-slate").expect("valid id");
    let dup = reg
        .duplicate_as_custom("idle-midnight", custom_id.clone(), "Custom Slate")
        .expect("duplicate");
    assert!(!dup.is_builtin);
    assert_eq!(reg.custom_themes().len(), 1);
    assert_eq!(reg.all_themes().count(), 17);

    let err = reg.register_custom(ThemeDefinition {
        id: ThemeId::parse("idle-midnight").expect("valid"),
        name: "Overwrite".into(),
        kind: ThemeKind::Dark,
        palette: dup.palette,
        is_builtin: false,
    });
    assert!(matches!(err, Err(ThemeError::BuiltinThemeImmutable { .. })));

    assert!(matches!(
        reg.remove_custom("idle-daylight"),
        Err(ThemeError::BuiltinThemeImmutable { .. })
    ));

    let removed = reg.remove_custom("custom-slate").expect("remove custom");
    assert_eq!(removed.id, custom_id);
    assert!(reg.custom_themes().is_empty());

    let mut kit_id = "idle-midnight".to_string();
    assert!(enforce_distinct_profile_themes(
        "idle-midnight",
        &mut kit_id,
        ThemeKind::Dark
    ));
    assert_eq!(kit_id, "kit-violet-dark");
    assert!(!enforce_distinct_profile_themes(
        "idle-midnight",
        &mut kit_id,
        ThemeKind::Dark
    ));

    let mut kit_same = "kit-violet-light".to_string();
    assert!(enforce_distinct_profile_themes(
        "kit-violet-light",
        &mut kit_same,
        ThemeKind::Light
    ));
    assert_eq!(kit_same, "idle-daylight");

    assert_eq!(CornerStyle::default(), CornerStyle::Modern);
    assert_eq!(Density::default(), Density::Comfortable);
}
