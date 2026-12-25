//! Headless `dioxus-ssr` and contract tests for `ItAppearanceSettingsPanel` (Wave 4).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use dioxus::prelude::*;
use idle_theme_core::{
    AppearanceMode, BUILTIN_SWATCHES, BUILTIN_THEMES, HexColor, IDLE_MARKET_DEFAULTS,
    IDLE_RESOURCE_DEFAULTS, IDLE_SIM_CRAFT_DEFAULTS, IDLE_SYNC_DEFAULTS, ThemeConfig,
    ThemeDefinition, ThemeError, ThemeRegistry,
};
use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES, SeriesNamespace};
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn sample_custom_theme(id: &str, name: &str) -> ThemeDefinition {
    let reg = ThemeRegistry::new();
    let base = reg
        .get("idle-midnight")
        .cloned()
        .expect("idle-midnight built-in exists");
    let mut def = base;
    def.id = id.parse().expect("valid custom id");
    def.name = name.to_string().into();
    def.is_builtin = false;
    def
}

fn market_panel_with_override() -> Element {
    let mut reg = ThemeRegistry::new();
    let custom = sample_custom_theme("synth-wave-custom", "Synth Wave");
    reg.register_custom(custom).expect("register custom theme");
    let mut overrides = BTreeMap::new();
    overrides.insert(
        "kit-violet-dark".to_string(),
        "KIT Violet (31d)".to_string(),
    );
    let cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
    rsx! {
        ItThemeProvider {
            config: cfg.clone(),
            registry: reg.clone(),
            defaults: IDLE_MARKET_DEFAULTS,
            series_namespace: SeriesNamespace::Market,
            theme_label_overrides: overrides,
            ItAppearanceSettingsPanel { config: cfg, registry: reg }
        }
    }
}

fn market_panel_default_labels() -> Element {
    let cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
    rsx! {
        ItThemeProvider {
            config: cfg.clone(),
            defaults: IDLE_MARKET_DEFAULTS,
            ItAppearanceSettingsPanel { config: cfg }
        }
    }
}

#[test]
fn renders_all_9_sections_16_builtins_custom_and_label_override() {
    let html = render_ssr(market_panel_with_override);
    for section in [
        "Appearance",
        "Theme Profiles",
        "Live Preview",
        "Appearance Mode",
        "Theme Gallery",
        "Accent Swatch",
        "Glass Intensity",
        "Ambient Glow",
        "Corner Style",
        "Spatial Density",
        "UI Font Scale",
        "OLED Vibe Tweaks",
        "Custom Theme Studio",
    ] {
        assert!(html.contains(section), "missing section heading: {section}");
    }
    assert!(html.contains("Standard"));
    assert!(html.contains("KIT (31d)"));
    assert!(html.contains("Swap Themes"));
    assert!(html.contains("Liquid (App default)"));
    assert!(html.contains("Dark Themes"));
    assert!(html.contains("Light Themes"));
    assert!(html.contains("Custom Themes"));
    assert!(html.contains("Synth Wave"));
    assert!(html.contains("data-it-card-theme=\"synth-wave-custom\""));
    assert!(html.contains("CUSTOM"));
    assert!(html.contains("KIT Violet (31d)"));
    assert!(html.contains("data-it-card-theme=\"kit-violet-dark\""));
    for def in &BUILTIN_THEMES {
        let attr = format!("data-it-card-theme=\"{}\"", def.id.as_str());
        assert!(html.contains(&attr), "missing theme card: {attr}");
    }
    assert!(html.contains("17 themes"));
    assert!(html.contains("In use by KIT (31d)"));

    let default_html = render_ssr(market_panel_default_labels);
    assert!(default_html.contains("Royal Violet"));
    assert!(default_html.contains("Royal Violet Daylight"));
    assert!(default_html.contains("16 themes"));
    assert!(!default_html.contains("Custom Themes"));
}

#[test]
fn renders_swatches_wcag_warning_and_app_defaults_matrix() {
    fn low_contrast_sim_craft() -> Element {
        let mut cfg = ThemeConfig::default_for(IDLE_SIM_CRAFT_DEFAULTS);
        cfg.vibe.accent_override = Some(HexColor::from_hex_u32(0x181f2b));
        rsx! {
            ItAppearanceSettingsPanel { config: cfg, defaults: IDLE_SIM_CRAFT_DEFAULTS }
        }
    }

    fn sim_craft_default() -> Element {
        let cfg = ThemeConfig::default_for(IDLE_SIM_CRAFT_DEFAULTS);
        rsx! {
            ItAppearanceSettingsPanel { config: cfg, defaults: IDLE_SIM_CRAFT_DEFAULTS }
        }
    }

    fn resource_follow_windows() -> Element {
        let mut cfg = ThemeConfig::default_for(IDLE_RESOURCE_DEFAULTS);
        cfg.appearance = AppearanceMode::FollowWindows;
        rsx! {
            ItAppearanceSettingsPanel {
                config: cfg,
                defaults: IDLE_RESOURCE_DEFAULTS,
                os_prefers_dark: false,
                series_namespace: SeriesNamespace::Telemetry,
            }
        }
    }

    fn sync_default() -> Element {
        let cfg = ThemeConfig::default_for(IDLE_SYNC_DEFAULTS);
        rsx! {
            ItAppearanceSettingsPanel { config: cfg, defaults: IDLE_SYNC_DEFAULTS }
        }
    }

    let low_html = render_ssr(low_contrast_sim_craft);
    assert!(low_html.contains("aria-label=\"Theme Default\""));
    for swatch in BUILTIN_SWATCHES {
        let marker = format!("data-it-swatch=\"{}\"", swatch.id.as_str());
        assert!(low_html.contains(&marker), "missing swatch: {marker}");
    }
    assert!(low_html.contains("data-it-swatch=\"mint-frost\""));
    assert!(low_html.contains("data-it-swatch=\"lime-spark\""));
    assert!(low_html.contains("class=\"it-banner is-warn\""));
    assert!(low_html.contains("Low Accent Contrast"));
    assert!(low_html.contains("LOW"));
    assert!(low_html.contains("Clear Override"));

    let sim_html = render_ssr(sim_craft_default);
    assert!(sim_html.contains("Crisp (App default)"));
    assert!(!sim_html.contains("Theme Profiles"));
    assert!(
        extract_open_tags(&sim_html, "button")
            .into_iter()
            .any(|tag| tag.contains("data-it-swatch=\"cyan-pulse\"")
                && tag.contains("aria-checked=\"true\"")),
        "expected cyan-pulse swatch to be selected by default for idle-sim-craft"
    );

    let res_html = render_ssr(resource_follow_windows);
    assert!(res_html.contains("Crisp (App default)"));
    assert!(res_html.contains("OS: Light"));
    assert!(res_html.contains("Comfortable"));
    assert!(res_html.contains("Compact"));
    assert!(res_html.contains("min=\"85\""));
    assert!(res_html.contains("max=\"135\""));
    assert!(res_html.contains("OLED Pure Black"));
    assert!(res_html.contains("Multi-Color"));
    assert!(res_html.contains("Monochrome"));
    assert!(res_html.contains("Crisp (1.5px)"));
    assert!(res_html.contains("Bold (2.5px)"));
    assert!(res_html.contains("Off (0%)"));
    assert!(res_html.contains("Subtle (16%)"));
    assert!(res_html.contains("Vibrant (28%)"));
    assert!(res_html.contains("CPU"));

    let sync_html = render_ssr(sync_default);
    assert!(sync_html.contains("Crisp (App default)"));
    assert!(!sync_html.contains("Theme Profiles"));
}

#[test]
fn renders_preview_scope_and_studio_editor_states() {
    fn builtin_locked() -> Element {
        let cfg = ThemeConfig::default_for(IDLE_RESOURCE_DEFAULTS);
        rsx! { ItAppearanceSettingsPanel { config: cfg, defaults: IDLE_RESOURCE_DEFAULTS } }
    }

    fn custom_confirm_states() -> Element {
        let mut reg = ThemeRegistry::new();
        reg.register_custom(sample_custom_theme("night-lab", "Night Lab"))
            .expect("register custom");
        let mut cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
        cfg.active_dark_theme_id = "night-lab".to_string();
        rsx! {
            ItAppearanceSettingsPanel {
                config: cfg,
                registry: reg,
                defaults: IDLE_MARKET_DEFAULTS,
                confirm_reset_open: true,
                confirm_delete_theme_id: "night-lab",
                initial_import_json: Some("{".to_string()),
                status_banner: ItSettingsBanner::new(
                    ItAlertTone::Danger,
                    "Import failed",
                    "Malformed JSON payload",
                ),
            }
        }
    }

    let locked_html = render_ssr(builtin_locked);
    assert!(locked_html.contains("class=\"it-preview-scope\""));
    assert!(locked_html.contains("data-it-chart=\"true\""));
    assert!(locked_html.contains("class=\"it-preview-chart-svg\""));
    assert!(locked_html.contains("Locked Built-In"));
    assert!(locked_html.contains("Built-in themes are locked."));
    for group in [
        "Surfaces (4)",
        "Text (3)",
        "Accents (2)",
        "Status (3)",
        "Chart Series (8)",
    ] {
        assert!(locked_html.contains(group), "missing slot group: {group}");
    }
    let disabled_slots = locked_html.matches("class=\"it-color-input\"").count();
    assert!(disabled_slots >= 20, "expected 20 studio color inputs");

    let custom_html = render_ssr(custom_confirm_states);
    assert!(custom_html.contains("Editable Custom"));
    assert!(custom_html.contains("Reset appearance settings?"));
    assert!(custom_html.contains("Confirm Reset"));
    assert!(custom_html.contains("Delete custom theme?"));
    assert!(custom_html.contains("Confirm Delete"));
    assert!(custom_html.contains("Malformed JSON payload"));
    assert!(custom_html.contains("Apply Import"));
    assert!(custom_html.contains("Custom theme display name"));
    assert!(!custom_html.contains("Built-in themes are locked."));
}

#[test]
fn custom_theme_json_import_export_and_legacy_compat() {
    let mut reg = ThemeRegistry::new();
    let exported = export_theme_to_json(&reg, "idle-midnight").expect("export built-in");
    let canonical_json = exported
        .replace("\"idle-midnight\"", "\"midnight-copy\"")
        .replace("\"Idle Midnight\"", "\"Midnight Copy\"")
        .replace("\"is_builtin\": true", "\"is_builtin\": false");
    let imported =
        import_custom_theme_from_json(&mut reg, &canonical_json).expect("import canonical");
    assert_eq!(imported.id.as_str(), "midnight-copy");
    assert!(!imported.is_builtin);
    let roundtrip = export_theme_to_json(&reg, "midnight-copy").expect("roundtrip export");
    let reparsed = ThemeDefinition::from_json_str(&roundtrip).expect("reparse roundtrip");
    assert_eq!(reparsed.palette, imported.palette);

    let legacy_market = canonical_json
        .replace("\"midnight-copy\"", "\"legacy-market-theme\"")
        .replace("\"series_1\"", "\"series_price\"")
        .replace("\"series_2\"", "\"series_vwap\"")
        .replace("\"series_3\"", "\"series_bull\"")
        .replace("\"series_4\"", "\"series_spy\"")
        .replace("\"series_5\"", "\"series_shadow\"")
        .replace("\"series_6\"", "\"series_volume\"")
        .replace("\"series_7\"", "\"series_bear\"")
        .replace("\"series_8\"", "\"series_signal\"");
    let market_def =
        import_custom_theme_from_json(&mut reg, &legacy_market).expect("import legacy market");
    assert_eq!(market_def.palette.series_1, imported.palette.series_1);
    assert_eq!(market_def.palette.series_8, imported.palette.series_8);

    let legacy_telemetry = canonical_json
        .replace("\"midnight-copy\"", "\"legacy-telemetry-theme\"")
        .replace("\"series_1\"", "\"series_cpu\"")
        .replace("\"series_2\"", "\"series_ram\"")
        .replace("\"series_3\"", "\"series_gpu\"")
        .replace("\"series_4\"", "\"series_net_down\"")
        .replace("\"series_5\"", "\"series_net_up\"")
        .replace("\"series_6\"", "\"series_disk\"")
        .replace("\"series_7\"", "\"series_temp\"")
        .replace("\"series_8\"", "\"series_pinned\"");
    let tel_def =
        import_custom_theme_from_json(&mut reg, &legacy_telemetry).expect("import legacy tel");
    assert_eq!(tel_def.palette.series_1, imported.palette.series_1);
    assert_eq!(tel_def.palette.series_8, imported.palette.series_8);

    assert!(matches!(
        import_custom_theme_from_json(&mut reg, "{ not json"),
        Err(ThemeError::Json { .. })
    ));
    assert!(matches!(
        import_custom_theme_from_json(&mut reg, &exported),
        Err(ThemeError::BuiltinThemeImmutable { .. })
    ));

    let dup = duplicate_theme_for_studio(&mut reg, "idle-midnight", None).expect("duplicate");
    assert!(!dup.is_builtin);
    assert!(dup.id.as_str().contains("custom"));
    assert!(matches!(
        delete_custom_theme(&mut reg, "idle-midnight"),
        Err(ThemeError::BuiltinThemeImmutable { .. })
    ));
    let removed = delete_custom_theme(&mut reg, dup.id.as_str()).expect("delete custom");
    assert_eq!(removed.id, dup.id);

    let mut pal = imported.palette;
    let accent = HexColor::from_hex_u32(0x2dd4bf);
    assert!(update_palette_slot(&mut pal, "series_8", accent));
    assert_eq!(pal.series_8, accent);
    assert!(!update_palette_slot(&mut pal, "unknown_slot", accent));
}

#[test]
fn full_contract_audit_on_rendered_settings_panel() {
    fn audit_app() -> Element {
        let mut reg = ThemeRegistry::new();
        reg.register_custom(sample_custom_theme("audit-custom", "Audit Custom"))
            .expect("register custom");
        let mut cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
        cfg.active_dark_theme_id = "audit-custom".to_string();
        rsx! {
            ItThemeProvider {
                config: cfg.clone(),
                registry: reg.clone(),
                defaults: IDLE_MARKET_DEFAULTS,
                series_namespace: SeriesNamespace::Market,
                ItAppearanceSettingsPanel {
                    config: cfg,
                    registry: reg,
                    confirm_reset_open: true,
                    confirm_delete_theme_id: "audit-custom",
                    initial_import_json: Some("{}".to_string()),
                    status_banner: ItSettingsBanner::new(
                        ItAlertTone::Info,
                        "Ready",
                        "Audit status",
                    ),
                }
            }
        }
    }

    let html = render_ssr(audit_app);
    let lower = html.to_ascii_lowercase();
    assert!(!lower.contains("http://"), "HTML contains http://");
    assert!(!lower.contains("https://"), "HTML contains https://");
    assert!(!lower.contains("<title"), "HTML contains <title>");

    let body = strip_style_blocks(&html);
    for needle in [" title=", "\ntitle=", "\ttitle="] {
        assert!(!body.contains(needle), "HTML contains native title=");
    }

    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    let rendered_classes = extract_rendered_it_classes(&body);
    assert!(rendered_classes.len() >= 45);
    for cls in &rendered_classes {
        assert!(
            defined.contains(cls.as_str()),
            "rendered class '.{cls}' missing from DEFINED_IT_CLASSES"
        );
        let selector = format!(".{cls}");
        assert!(
            BASE_BUNDLE_CSS.contains(&selector),
            "rendered class '.{cls}' missing from BASE_BUNDLE_CSS"
        );
    }

    for style_val in extract_attr_values(&body, "style") {
        assert!(
            !style_val.to_ascii_lowercase().contains("px"),
            "inline style contains forbidden px: {style_val}"
        );
    }

    for tag in extract_open_tags(&body, "button") {
        assert!(
            tag.contains("type=\"button\"")
                || tag.contains("type=\"submit\"")
                || tag.contains("type=\"reset\""),
            "button missing explicit type: {tag}"
        );
        if tag.contains("it-icon-btn") {
            let has_label = extract_attr_values(tag, "aria-label")
                .into_iter()
                .any(|v| !v.trim().is_empty());
            assert!(has_label, "icon button missing aria-label: {tag}");
        }
    }

    for tag in extract_open_tags(&body, "svg") {
        assert!(
            tag.contains("data-it-icon=\"") || tag.contains("data-it-chart=\"true\""),
            "unexpected raw svg tag: {tag}"
        );
    }

    let sanitized = strip_color_input_values(&body);
    let hex_hits = find_hex_contexts(&sanitized);
    assert!(
        hex_hits.is_empty(),
        "raw #hex found outside <style> and <input type=\"color\" value=\"...\">: {hex_hits:?}"
    );
}

#[test]
fn settings_module_source_hygiene() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/settings");
    let entries = fs::read_dir(&dir).expect("read settings dir");
    let mut count = 0usize;
    for entry in entries {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let bytes = fs::read(&path).expect("read file");
        assert!(!bytes.starts_with(&[0xEF, 0xBB, 0xBF]), "BOM in {path:?}");
        let text = std::str::from_utf8(&bytes).expect("utf-8");
        assert!(!text.contains('\r'), "CRLF in {path:?}");
        let cap = if path.file_name().and_then(|s| s.to_str()) == Some("mod.rs") {
            120
        } else {
            400
        };
        let lines = text.lines().count();
        assert!(lines <= cap, "{path:?} exceeds {cap} lines ({lines})");
        for bad in [".unwrap(", ".expect(", "panic!(", "dangerous_inner_html"] {
            assert!(!text.contains(bad), "{path:?} contains {bad}");
        }
        assert!(!contains_hex_color(text), "{path:?} contains raw #hex");
        let lower = text.to_ascii_lowercase();
        assert!(!lower.contains("http://") && !lower.contains("https://"));
        count += 1;
    }
    assert!(count >= 7);
}

fn strip_style_blocks(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<style") {
        out.push_str(&rest[..start]);
        if let Some(end_rel) = rest[start..].find("</style>") {
            rest = &rest[start + end_rel + "</style>".len()..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn strip_color_input_values(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(idx) = rest.find("<input") {
        out.push_str(&rest[..idx]);
        if let Some(end_rel) = rest[idx..].find('>') {
            let tag = &rest[idx..=idx + end_rel];
            if tag.contains("type=\"color\"")
                && let Some(val_start) = tag.find("value=\"")
            {
                let after = &tag[val_start + 7..];
                if let Some(val_end) = after.find('"') {
                    out.push_str(&tag[..val_start + 7]);
                    out.push_str(&after[val_end..]);
                } else {
                    out.push_str(tag);
                }
            } else {
                out.push_str(tag);
            }
            rest = &rest[idx + end_rel + 1..];
        } else {
            out.push_str(&rest[idx..]);
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn extract_rendered_it_classes(html: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for val in extract_attr_values(html, "class") {
        for tok in val.split_whitespace() {
            if tok.starts_with("it-") {
                out.insert(tok.to_string());
            }
        }
    }
    out
}

fn extract_attr_values<'a>(html: &'a str, attr: &str) -> Vec<&'a str> {
    let pattern = format!("{attr}=\"");
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(idx) = rest.find(&pattern) {
        let prev = idx
            .checked_sub(1)
            .and_then(|p| rest.as_bytes().get(p))
            .copied();
        let ok = matches!(prev, None | Some(b' ' | b'\n' | b'\t' | b'<'));
        let after = &rest[idx + pattern.len()..];
        if let Some(end) = after.find('"') {
            if ok {
                out.push(&after[..end]);
            }
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    out
}

fn extract_open_tags<'a>(html: &'a str, tag: &str) -> Vec<&'a str> {
    let pattern = format!("<{tag}");
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(idx) = rest.find(&pattern) {
        let exact = rest.as_bytes()[idx + pattern.len()..]
            .first()
            .is_some_and(|b| matches!(b, b' ' | b'>' | b'/' | b'\n' | b'\t'));
        if let Some(end) = rest[idx..].find('>') {
            if exact {
                out.push(&rest[idx..=idx + end]);
            }
            rest = &rest[idx + end + 1..];
        } else {
            break;
        }
    }
    out
}

fn find_hex_contexts(input: &str) -> Vec<&str> {
    let bytes = input.as_bytes();
    let mut hits = Vec::new();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'#' {
            let hex_len = bytes[i + 1..]
                .iter()
                .take_while(|c| c.is_ascii_hexdigit())
                .count();
            if matches!(hex_len, 3 | 4 | 6 | 8) {
                let start = i.saturating_sub(40);
                let end = (i + 1 + hex_len + 20).min(input.len());
                hits.push(&input[start..end]);
            }
        }
    }
    hits
}

fn contains_hex_color(input: &str) -> bool {
    let bytes = input.as_bytes();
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
