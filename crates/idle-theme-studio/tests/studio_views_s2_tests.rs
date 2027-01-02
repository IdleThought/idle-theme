//! Headless `dioxus-ssr` and logic tests for Wave S2 (Views 1, 2, and 4).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use dioxus::prelude::*;
use idle_theme_core::{
    BUILTIN_SWATCHES, Density, ThemeConfig, ThemeDefinition, ThemeId, ThemeRegistry,
    evaluate_theme_wcag, find_builtin_theme,
};
use idle_theme_css::DEFINED_IT_CLASSES;
use idle_theme_dioxus::{ItAlertTone, ItThemeProvider};
use idle_theme_icons::{IconGroup, IconId, IconSize};
use idle_theme_studio::views::editor::ThemeEditorPanel;
use idle_theme_studio::views::editor_export::validate_import_json;
use idle_theme_studio::views::icons::{IconBrowserInit, IconBrowserPanel};
use idle_theme_studio::{
    StudioBootContext, StudioPersistedState, StudioState, StudioView, StudioWorkbench,
    app::StudioWorkbenchProps, format_rust_palette_const,
};

fn unique_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "idle-theme-studio-s2-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn render_view(view: StudioView, initial: StudioPersistedState) -> String {
    let boot = StudioBootContext {
        initial: StudioPersistedState {
            active_view: view,
            ..initial
        },
        state_path: None,
        persist_enabled: false,
        startup_notice: None,
    };
    let mut dom = VirtualDom::new_with_props(StudioWorkbench, StudioWorkbenchProps { boot });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[derive(Props, Clone, PartialEq)]
struct EditorHarnessProps {
    initial_import_json: Option<String>,
}

#[component]
fn EditorHarness(props: EditorHarnessProps) -> Element {
    let state = use_signal(|| StudioState::from_boot(StudioBootContext::default()));
    rsx! {
        ItThemeProvider {
            ThemeEditorPanel { state, initial_import_json: props.initial_import_json }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct IconHarnessProps {
    init: IconBrowserInit,
}

#[component]
fn IconHarness(props: IconHarnessProps) -> Element {
    let state = use_signal(|| StudioState::from_boot(StudioBootContext::default()));
    rsx! {
        ItThemeProvider {
            IconBrowserPanel { state, init: props.init }
        }
    }
}

fn render_editor_with_import(raw_json: Option<String>) -> String {
    let mut dom = VirtualDom::new_with_props(
        EditorHarness,
        EditorHarnessProps {
            initial_import_json: raw_json,
        },
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn render_icon_browser(init: IconBrowserInit) -> String {
    let mut dom = VirtualDom::new_with_props(IconHarness, IconHarnessProps { init });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn strip_style_blocks(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<style") {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let Some(close_rel) = after.find("</style>") else {
            return out;
        };
        rest = &after[close_rel + "</style>".len()..];
    }
    out.push_str(rest);
    out
}

fn has_hex_color_literal(text: &str) -> bool {
    let bytes = text.as_bytes();
    for (idx, &b) in bytes.iter().enumerate() {
        if b != b'#' {
            continue;
        }
        let hex_len = bytes[idx + 1..]
            .iter()
            .take_while(|c| c.is_ascii_hexdigit())
            .count();
        let after_ok = idx + 1 + hex_len == bytes.len()
            || (!bytes[idx + 1 + hex_len].is_ascii_alphanumeric()
                && bytes[idx + 1 + hex_len] != b'-'
                && bytes[idx + 1 + hex_len] != b'_');
        if after_ok && matches!(hex_len, 3 | 4 | 6 | 8) {
            return true;
        }
    }
    false
}

fn has_inline_style_hex_or_px(html: &str) -> bool {
    let mut rest = html;
    while let Some(pos) = rest.find("style=\"") {
        let after = &rest[pos + "style=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        let val = &after[..end];
        if has_hex_color_literal(val) || val.to_ascii_lowercase().contains("px") {
            return true;
        }
        rest = &after[end + 1..];
    }
    false
}

fn has_external_url(html: &str) -> bool {
    let lower = html.to_ascii_lowercase();
    for scheme in ["http://", "https://"] {
        let mut rest = lower.as_str();
        while let Some(pos) = rest.find(scheme) {
            let tail = &rest[pos..];
            if !tail.starts_with("http://www.w3.org/2000/svg")
                && !tail.starts_with("https://www.w3.org/2000/svg")
            {
                return true;
            }
            rest = &tail[scheme.len()..];
        }
    }
    false
}

fn extract_it_classes(html: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = html;
    while let Some(pos) = rest.find("class=\"") {
        let after = &rest[pos + "class=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        for tok in after[..end].split_whitespace() {
            if tok.starts_with("it-") {
                out.insert(tok.to_string());
            }
        }
        rest = &after[end + 1..];
    }
    out
}

fn assert_html_contract(label: &str, html: &str, forbid_body_hex: bool) {
    let body = strip_style_blocks(html);
    assert!(!body.contains("title="), "{label}: native title= found");
    assert!(!body.contains("<title"), "{label}: native <title> found");
    assert!(!has_external_url(html), "{label}: external URL found");
    assert!(
        !has_inline_style_hex_or_px(&body),
        "{label}: raw #hex or px in inline style found"
    );
    if forbid_body_hex {
        assert!(
            !has_hex_color_literal(&body),
            "{label}: raw #hex found outside <style>"
        );
    }
    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    for cls in extract_it_classes(&body) {
        assert!(
            defined.contains(cls.as_str()),
            "{label}: unregistered class '.{cls}'"
        );
    }
}

fn make_custom_theme(id: &str, name: &str) -> ThemeDefinition {
    let mut custom = find_builtin_theme("idle-midnight").unwrap().clone();
    custom.id = ThemeId::new(id).unwrap();
    custom.name = name.to_string().into();
    custom.is_builtin = false;
    custom
}

#[test]
fn view1_overview_renders_all_20_slots_wcag_type_spacing_radii_and_z_index() {
    let html = render_view(StudioView::OverviewTokens, StudioPersistedState::default());
    let body = strip_style_blocks(&html);
    assert!(html.contains("id=\"studio-overview-swatches\""));
    assert!(html.contains("id=\"studio-spacing-bars\""));
    assert!(html.contains("id=\"studio-radius-demos\""));
    assert!(body.contains("Overview &#38; Tokens"));
    assert!(body.contains("20-Slot Resolved Palette"));
    assert!(body.contains("Typography Scale &#38; Tabular Numerals"));
    assert!(body.contains("it-num"));
    assert!(body.contains("+12,480.50"));
    assert!(body.contains("Material 4px/8px Spacing Ruler"));
    assert!(body.contains("Liquid Plane"));
    assert!(body.contains("Crisp Plane"));
    assert!(body.contains("Z-Index Layer Map (11 Tiers)"));
    assert!(body.contains("AAA") || body.contains("AA"));

    let base = find_builtin_theme("idle-midnight").unwrap();
    for (slot, color) in base.palette.slots() {
        let token = format!("--it-{}", slot.replace('_', "-"));
        assert!(body.contains(&token), "missing palette token {token}");
        assert!(
            body.contains(&color.to_hex_string()),
            "missing hex readout for {slot}"
        );
    }
    for sp in [
        "--it-space-0",
        "--it-space-1",
        "--it-space-2",
        "--it-space-3",
        "--it-space-4",
        "--it-space-5",
        "--it-space-6",
        "--it-space-8",
    ] {
        assert!(body.contains(sp), "missing spacing token {sp}");
    }
    for z in [
        "--it-z-leaf",
        "--it-z-base",
        "--it-z-raised",
        "--it-z-sidebar",
        "--it-z-topbar",
        "--it-z-banner",
        "--it-z-drawer",
        "--it-z-modal",
        "--it-z-popover",
        "--it-z-toast",
        "--it-z-shutdown",
    ] {
        assert!(body.contains(z), "missing z-index tier {z}");
    }
    for r in [
        "--it-radius-xs",
        "--it-radius-sm",
        "--it-radius-md",
        "--it-radius-lg",
        "--it-radius-pill",
    ] {
        assert!(body.contains(r), "missing radius token {r}");
    }
    assert_html_contract("view1", &html, false);
}

#[test]
fn view2_editor_builtin_and_custom_states_wcag_swatches_and_snippets() {
    let builtin_html = render_view(StudioView::ThemeEditor, StudioPersistedState::default());
    let body = strip_style_blocks(&builtin_html);
    assert!(body.contains("Locked Built-In"));
    assert!(body.contains("Built-in theme (read-only)"));
    assert!(body.contains("Duplicate as Custom"));
    assert!(body.contains("it-preview-scope"));
    assert!(body.contains("WCAG 2.1 Contrast Audit (13 Pairs)"));
    assert!(body.contains("11-Swatch Accent Polarity Tester"));
    assert!(builtin_html.contains("id=\"studio-editor-preview-css\""));
    assert!(builtin_html.contains("id=\"studio-editor-swatch-matrix\""));
    assert!(body.contains("mint-frost"));
    assert!(body.contains("lime-spark"));
    assert!(body.contains("Copy Theme JSON"));
    assert!(body.contains("Copy Rust Palette Snippet"));
    assert!(body.contains("Export JSON to AppData"));

    let base = find_builtin_theme("idle-midnight").unwrap();
    for pair in evaluate_theme_wcag(base).pairs() {
        assert!(
            body.contains(pair.label.as_ref()),
            "missing WCAG pair {}",
            pair.label
        );
    }
    for swatch in BUILTIN_SWATCHES {
        assert!(
            body.contains(swatch.id.as_str()),
            "missing swatch {}",
            swatch.id.as_str()
        );
    }
    let rust_snippet = format_rust_palette_const(base);
    assert!(rust_snippet.contains("pub const IDLE_MIDNIGHT: ThemeDefinition"));
    assert!(rust_snippet.contains("HexColor::from_hex_u32(0x"));
    assert_html_contract("view2-builtin", &builtin_html, false);

    let custom = make_custom_theme("s2-custom", "S2 Custom");
    let custom_state = StudioPersistedState {
        config: ThemeConfig {
            active_dark_theme_id: "s2-custom".to_string(),
            density: Density::Compact,
            ..ThemeConfig::default()
        },
        custom_themes: vec![custom.clone()],
        ..StudioPersistedState::default()
    };
    let custom_html = render_view(StudioView::ThemeEditor, custom_state);
    let custom_body = strip_style_blocks(&custom_html);
    assert!(custom_body.contains("Editable Custom"));
    assert!(custom_body.contains("Custom theme display name"));
    assert!(custom_body.contains("Custom theme polarity"));
    for (slot, _) in custom.palette.slots() {
        assert!(custom_body.contains(slot), "missing custom slot {slot}");
    }
    assert_html_contract("view2-custom", &custom_html, false);
}

#[test]
fn view2_json_import_validation_and_appdata_export_gating() {
    let reg = ThemeRegistry::new();
    let custom = make_custom_theme("import-valid", "Import Valid");
    let canonical_json = custom.to_json_pretty().unwrap();
    assert!(validate_import_json(&reg, &canonical_json).is_ok());

    let legacy_market_json = canonical_json
        .replace("\"series_1\"", "\"series_price\"")
        .replace("\"kind\"", "\"polarity\"");
    assert!(validate_import_json(&reg, &legacy_market_json).is_ok());

    let legacy_telemetry_json = canonical_json
        .replace("\"series_1\"", "\"series_cpu\"")
        .replace("\"series_2\"", "\"series_ram\"");
    assert!(validate_import_json(&reg, &legacy_telemetry_json).is_ok());

    let bad_err = validate_import_json(&reg, "{ bad json").unwrap_err();
    assert_eq!(bad_err.tone, ItAlertTone::Danger);
    assert_eq!(bad_err.heading, "Invalid theme JSON");

    let builtin_json = find_builtin_theme("idle-midnight")
        .unwrap()
        .to_json_pretty()
        .unwrap();
    let collision_err = validate_import_json(&reg, &builtin_json).unwrap_err();
    assert_eq!(collision_err.tone, ItAlertTone::Danger);
    assert_eq!(collision_err.heading, "Built-in ID collision");

    let err_html = render_editor_with_import(Some("{ broken".to_string()));
    assert!(err_html.contains("Invalid theme JSON"));
    assert!(err_html.contains("is-danger"));
    let col_html = render_editor_with_import(Some(builtin_json));
    assert!(col_html.contains("Built-in ID collision"));

    let mut session_only = StudioState::from_boot(StudioBootContext::default());
    assert!(session_only.export_theme_to_appdata(&custom).is_err());

    let dir = unique_temp_dir("export");
    let mut persisted = StudioState::from_boot(StudioBootContext {
        initial: StudioPersistedState::default(),
        state_path: Some(dir.join("studio_state.json")),
        persist_enabled: true,
        startup_notice: None,
    });
    let out_path = persisted.export_theme_to_appdata(&custom).unwrap();
    assert!(out_path.exists());
    let exported = fs::read_to_string(&out_path).unwrap();
    assert!(!exported.contains('\r'));
    let reparsed = ThemeDefinition::from_json_str(&exported).unwrap();
    assert_eq!(reparsed.id, custom.id);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn view4_icon_browser_93_icons_search_groups_sizes_and_aria() {
    let html = render_view(StudioView::IconBrowser, StudioPersistedState::default());
    let body = strip_style_blocks(&html);
    assert!(body.contains("102 / 102 icons"));
    assert!(body.contains("37 groups"));
    assert!(body.contains("audio_voice"));
    for audio_slug in [
        "mic",
        "mic-off",
        "headphones",
        "headphones-off",
        "volume",
        "volume-mute",
        "volume-low",
        "phone",
        "phone-call",
        "phone-off",
        "phone-incoming",
        "phone-missed",
        "user-plus",
        "help-circle",
        "eye",
        "eye-off",
        "bell",
        "bell-off",
        "message-square",
        "plug",
    ] {
        let marker = format!("data-it-icon=\"{audio_slug}\"");
        assert!(body.contains(&marker), "missing audio icon {marker}");
    }
    for id in IconId::ALL {
        let marker = format!("data-it-icon=\"{}\"", id.as_str());
        assert!(body.contains(&marker), "missing icon {marker}");
    }
    assert!(body.contains("Copy Rust IconId"));
    assert!(body.contains("Copy ItIcon RSX"));
    assert!(body.contains("Copy Kebab ID"));
    assert!(
        body.contains("createItIcon(&#39;settings&#39;, 16)") || body.contains("Copy TypeScript")
    );
    assert!(body.contains("aria-hidden=\"true\" focusable=\"false\""));
    assert_html_contract("view4-default", &html, true);

    let narrowed = render_icon_browser(IconBrowserInit {
        query: "shield".to_string(),
        ..IconBrowserInit::default()
    });
    assert!(narrowed.contains("data-it-icon=\"shield-check\""));
    assert!(narrowed.contains("5 / 102 icons"));

    let exact = render_icon_browser(IconBrowserInit {
        query: "shield-check".to_string(),
        ..IconBrowserInit::default()
    });
    assert!(exact.contains("data-it-icon=\"shield-check\""));
    assert!(exact.contains("1 / 102 icons"));

    let empty = render_icon_browser(IconBrowserInit {
        query: "zzznomatch".to_string(),
        ..IconBrowserInit::default()
    });
    assert!(empty.contains("it-empty"));
    assert!(empty.contains("No icons match your filter"));

    let g33 = render_icon_browser(IconBrowserInit {
        group: Some(IconGroup::StatusPresenceDot),
        ..IconBrowserInit::default()
    });
    assert!(g33.contains("Group 33: status_presence_dot"));
    assert!(g33.contains("it-dot"));

    let g36 = render_icon_browser(IconBrowserInit {
        group: Some(IconGroup::AppBrandingTray),
        ..IconBrowserInit::default()
    });
    assert!(g36.contains("Group 36: app_branding_tray"));
    assert!(g36.contains("App-Owned Brand Assets"));

    for size in IconSize::ALL {
        let sized = render_icon_browser(IconBrowserInit {
            preview_size: size,
            selected: Some(IconId::ShieldCheck),
            aria_labeled: true,
            ..IconBrowserInit::default()
        });
        let size_badge = format!("{}px ({})", size.px(), size.css_var());
        assert!(sized.contains(&size_badge), "missing {size_badge}");
        assert!(sized.contains("role=\"img\""));
        assert!(sized.contains("aria-label=\""));
        assert_html_contract("view4-sized-labeled", &sized, true);
    }
}
