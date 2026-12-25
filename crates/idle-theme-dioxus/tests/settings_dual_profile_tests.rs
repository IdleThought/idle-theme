//! Headless `dioxus-ssr` and logic tests for dual-profile lockout and per-profile overrides.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use idle_theme_core::{
    AppearanceMode, HexColor, IDLE_MARKET_DEFAULTS, ThemeConfig, ThemeDefinition, ThemeKind,
    ThemeRegistry,
};
use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES, SeriesNamespace};
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn sample_custom_theme(id: &str, name: &str, kind: ThemeKind) -> ThemeDefinition {
    let reg = ThemeRegistry::new();
    let base_id = match kind {
        ThemeKind::Dark => "idle-midnight",
        ThemeKind::Light => "idle-daylight",
    };
    let mut def = reg.get(base_id).cloned().expect("built-in base exists");
    def.id = id.parse().expect("valid custom id");
    def.name = name.to_string().into();
    def.is_builtin = false;
    def
}

fn find_theme_card_tag<'a>(html: &'a str, theme_id: &str) -> &'a str {
    let needle = format!("data-it-card-theme=\"{theme_id}\"");
    extract_open_tags(html, "button")
        .into_iter()
        .find(|tag| tag.contains(&needle))
        .unwrap_or_else(|| panic!("missing theme card button for '{theme_id}'"))
}

fn is_disabled_tag(tag: &str) -> bool {
    tag.contains("disabled=\"true\"")
        || tag.contains(" disabled ")
        || tag.contains(" disabled>")
        || tag.ends_with(" disabled")
}

#[test]
fn standard_active_locks_sibling_kit_dark_and_light_cards() {
    fn app() -> Element {
        let cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
        let dp = ItDualProfileState::default();
        rsx! {
            ItThemeProvider {
                config: cfg.clone(),
                defaults: IDLE_MARKET_DEFAULTS,
                series_namespace: SeriesNamespace::Market,
                ItAppearanceSettingsPanel { config: cfg, dual_profile: dp }
            }
        }
    }

    let html = render_ssr(app);
    let body = strip_style_blocks(&html);
    assert!(body.contains("In use by KIT (31d)"));

    let kit_dark = find_theme_card_tag(&body, "kit-violet-dark");
    assert!(
        is_disabled_tag(kit_dark),
        "kit dark should be disabled: {kit_dark}"
    );
    assert!(kit_dark.contains("aria-disabled=\"true\""));

    let kit_light = find_theme_card_tag(&body, "kit-violet-light");
    assert!(
        is_disabled_tag(kit_light),
        "kit light should be disabled: {kit_light}"
    );
    assert!(kit_light.contains("aria-disabled=\"true\""));

    let std_dark = find_theme_card_tag(&body, "idle-midnight");
    assert!(std_dark.contains("aria-pressed=\"true\""));
    assert!(
        !is_disabled_tag(std_dark),
        "active card must not be disabled"
    );
    assert!(!std_dark.contains("aria-disabled=\"true\""));

    for unlocked in ["nord-frost", "idle-daylight"] {
        let tag = find_theme_card_tag(&body, unlocked);
        assert!(
            !is_disabled_tag(tag),
            "{unlocked} must remain clickable: {tag}"
        );
        assert!(!tag.contains("aria-disabled=\"true\""));
    }
}

#[test]
fn kit_active_locks_sibling_standard_and_custom_cards() {
    fn app() -> Element {
        let mut reg = ThemeRegistry::new();
        reg.register_custom(sample_custom_theme(
            "custom-std-dark",
            "Custom Std Dark",
            ThemeKind::Dark,
        ))
        .expect("register custom dark");
        let mut cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
        cfg.active_dark_theme_id = "kit-violet-dark".to_string();
        let dp =
            ItDualProfileState::new(ItProfileKind::Kit31d, "custom-std-dark", "kit-violet-dark")
                .with_light_themes("idle-daylight", "kit-violet-light");
        rsx! {
            ItThemeProvider {
                config: cfg.clone(),
                registry: reg.clone(),
                defaults: IDLE_MARKET_DEFAULTS,
                ItAppearanceSettingsPanel { config: cfg, registry: reg, dual_profile: dp }
            }
        }
    }

    let html = render_ssr(app);
    let body = strip_style_blocks(&html);
    assert!(body.contains("In use by Standard"));

    let custom_std = find_theme_card_tag(&body, "custom-std-dark");
    assert!(
        is_disabled_tag(custom_std),
        "sibling custom dark must be disabled: {custom_std}"
    );
    assert!(custom_std.contains("aria-disabled=\"true\""));

    let std_light = find_theme_card_tag(&body, "idle-daylight");
    assert!(
        is_disabled_tag(std_light),
        "sibling light must be disabled: {std_light}"
    );
    assert!(std_light.contains("aria-disabled=\"true\""));

    let kit_active = find_theme_card_tag(&body, "kit-violet-dark");
    assert!(kit_active.contains("aria-pressed=\"true\""));
    assert!(!is_disabled_tag(kit_active));
}

#[test]
fn enforce_distinct_false_keeps_badge_without_lockout() {
    fn app() -> Element {
        let cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
        let dp = ItDualProfileState::default().with_enforce_distinct(false);
        rsx! {
            ItAppearanceSettingsPanel {
                config: cfg,
                defaults: IDLE_MARKET_DEFAULTS,
                dual_profile: dp,
            }
        }
    }

    let html = render_ssr(app);
    let body = strip_style_blocks(&html);
    assert!(body.contains("In use by KIT (31d)"));

    let kit_dark = find_theme_card_tag(&body, "kit-violet-dark");
    assert!(
        !is_disabled_tag(kit_dark),
        "unlocked card must stay clickable: {kit_dark}"
    );
    assert!(!kit_dark.contains("aria-disabled=\"true\""));
}

#[test]
fn dual_profile_collision_guard_swap_polarity_and_accent_overrides() {
    let std_accent = HexColor::from_hex_u32(0x38bdf8);
    let kit_accent = HexColor::from_hex_u32(0xa78bfa);

    let mut dp =
        ItDualProfileState::default().with_accent_overrides(Some(std_accent), Some(kit_accent));

    assert!(dp.is_distinct_for_kind(ThemeKind::Dark));
    assert!(dp.is_distinct_for_kind(ThemeKind::Light));
    assert!(!dp.set_theme_for_profile(
        ItProfileKind::Standard,
        "kit-violet-dark".to_string(),
        ThemeKind::Dark,
    ));
    assert_eq!(dp.standard_theme_id, "idle-midnight");

    // Legacy alias collision ("dark" resolves to "idle-midnight") must be rejected too.
    assert!(!dp.set_theme_for_profile(ItProfileKind::Kit31d, "dark".to_string(), ThemeKind::Dark,));
    assert_eq!(dp.kit_theme_id, "kit-violet-dark");

    // Distinct dark and light updates succeed independently.
    assert!(dp.set_theme_for_profile(
        ItProfileKind::Standard,
        "nord-frost".to_string(),
        ThemeKind::Dark,
    ));
    assert!(dp.set_theme_for_profile(
        ItProfileKind::Kit31d,
        "warm-paper".to_string(),
        ThemeKind::Light,
    ));
    assert_eq!(
        dp.theme_id_for(ItProfileKind::Standard, ThemeKind::Dark),
        "nord-frost"
    );
    assert_eq!(
        dp.theme_id_for(ItProfileKind::Kit31d, ThemeKind::Light),
        "warm-paper"
    );

    // Swap exchanges dark pair, light pair, and per-profile accent overrides.
    let swapped = dp.swapped();
    assert_eq!(swapped.active_profile, ItProfileKind::Standard);
    assert!(swapped.enforce_distinct_profile_themes);
    assert_eq!(swapped.standard_theme_id, "kit-violet-dark");
    assert_eq!(swapped.kit_theme_id, "nord-frost");
    assert_eq!(
        swapped.standard_light_theme_id.as_deref(),
        Some("warm-paper")
    );
    assert_eq!(swapped.kit_light_theme_id.as_deref(), Some("idle-daylight"));
    assert_eq!(swapped.standard_accent_override, Some(kit_accent));
    assert_eq!(swapped.kit_accent_override, Some(std_accent));

    // apply_to_config updates active dark/light themes and accent override for the active profile.
    let mut cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
    cfg.appearance = AppearanceMode::Light;
    swapped.apply_to_config(&mut cfg);
    assert_eq!(cfg.active_dark_theme_id, "kit-violet-dark");
    assert_eq!(cfg.active_light_theme_id, "warm-paper");
    assert_eq!(cfg.vibe.accent_override, Some(kit_accent));

    let mut kit_active = swapped.clone();
    kit_active.active_profile = ItProfileKind::Kit31d;
    kit_active.set_accent_override(ItProfileKind::Kit31d, Some(std_accent));
    kit_active.apply_to_config(&mut cfg);
    assert_eq!(cfg.active_dark_theme_id, "nord-frost");
    assert_eq!(cfg.active_light_theme_id, "idle-daylight");
    assert_eq!(cfg.vibe.accent_override, Some(std_accent));

    // Opting out of enforcement allows colliding assignments.
    let mut relaxed = ItDualProfileState::default().with_enforce_distinct(false);
    assert!(relaxed.set_theme_for_profile(
        ItProfileKind::Standard,
        "kit-violet-dark".to_string(),
        ThemeKind::Dark,
    ));
    assert!(!relaxed.is_distinct_for_kind(ThemeKind::Dark));
    assert_eq!(
        relaxed.in_use_by_other_profile("kit-violet-dark", ThemeKind::Dark),
        Some("KIT (31d)")
    );
    assert_eq!(
        relaxed.locked_by_other_profile("kit-violet-dark", ThemeKind::Dark),
        None
    );
}

#[test]
fn dual_profile_rendered_html_passes_full_it_contract_audit() {
    fn app() -> Element {
        let cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
        let dp = ItDualProfileState::default()
            .with_accent_overrides(Some(HexColor::from_hex_u32(0x2dd4bf)), None);
        rsx! {
            ItThemeProvider {
                config: cfg.clone(),
                defaults: IDLE_MARKET_DEFAULTS,
                series_namespace: SeriesNamespace::Market,
                ItAppearanceSettingsPanel { config: cfg, dual_profile: dp }
            }
        }
    }

    let html = render_ssr(app);
    let lower = html.to_ascii_lowercase();
    assert!(!lower.contains("http://"), "HTML contains http://");
    assert!(!lower.contains("https://"), "HTML contains https://");
    assert!(!lower.contains("<title"), "HTML contains <title>");

    let body = strip_style_blocks(&html);
    for needle in [" title=", "\ntitle=", "\ttitle="] {
        assert!(!body.contains(needle), "HTML contains native title=");
    }

    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    for cls in extract_rendered_it_classes(&body) {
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
    assert!(
        !contains_hex_color(&sanitized),
        "raw #hex found outside <style> and <input type=\"color\">"
    );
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
