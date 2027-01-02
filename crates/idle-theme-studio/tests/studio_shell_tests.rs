//! Headless persistence, snippet, clipboard, and 7-view `dioxus-ssr` tests for Studio shell.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use dioxus::prelude::*;
use idle_theme_core::{
    AppearanceMode, Density, GlassIntensity, ThemeDefinition, ThemeId, find_builtin_theme,
};
use idle_theme_css::DEFINED_IT_CLASSES;
use idle_theme_icons::{IconId, IconSize};
use idle_theme_studio::{
    ClipboardResult, PersistenceStatus, STUDIO_SCHEMA_VERSION, SeriesLabelPreset,
    StudioBootContext, StudioPersistedState, StudioState, StudioView, StudioWorkbench,
    copy_text_to_clipboard, corrupt_backup_path, format_css_var_ref, format_icon_rust,
    format_icon_ts, format_proposal_template, format_rust_palette_const, format_theme_json,
    load_persisted_state, save_persisted_state, temp_state_path,
};

fn unique_temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    let dir = std::env::temp_dir().join(format!("idle-theme-studio-test-{label}-{pid}-{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn render_with_boot(boot: StudioBootContext) -> String {
    let mut dom = VirtualDom::new_with_props(
        StudioWorkbench,
        idle_theme_studio::app::StudioWorkbenchProps { boot },
    );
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

fn strip_color_input_values(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<input") {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let Some(gt) = after.find('>') else {
            out.push_str(after);
            return out;
        };
        let tag = &after[..=gt];
        if tag.contains("type=\"color\"")
            && let Some(vp) = tag.find("value=\"")
        {
            out.push_str(&tag[..vp]);
            let vtail = &tag[vp + "value=\"".len()..];
            if let Some(ve) = vtail.find('"') {
                out.push_str("value=\"\"");
                out.push_str(&vtail[ve + 1..]);
            } else {
                out.push_str(vtail);
            }
        } else {
            out.push_str(tag);
        }
        rest = &after[gt + 1..];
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

fn extract_it_classes_from_html(html: &str) -> BTreeSet<String> {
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

#[test]
fn persistence_round_trip_and_atomic_overwrite() {
    let dir = unique_temp_dir("roundtrip");
    let path = dir.join("studio_state.json");

    let mut custom = find_builtin_theme("idle-midnight").unwrap().clone();
    custom.id = ThemeId::new("studio-custom").unwrap();
    custom.name = "Studio Custom".into();
    custom.is_builtin = false;
    let initial = StudioPersistedState {
        active_view: StudioView::IconBrowser,
        sidebar_collapsed: true,
        config: idle_theme_core::ThemeConfig {
            appearance: AppearanceMode::Light,
            density: Density::Compact,
            glass: GlassIntensity::Liquid,
            ..idle_theme_core::ThemeConfig::default()
        },
        custom_themes: vec![custom],
        dual_profile_enabled: true,
        series_labels: SeriesLabelPreset::Market,
        inspect_spacing: true,
        simulate_reduced_motion: true,
        ..StudioPersistedState::default()
    };

    save_persisted_state(&path, &initial).unwrap();
    assert!(path.exists());
    assert!(!temp_state_path(&path).exists());

    let loaded = load_persisted_state(Some(&path));
    assert!(!loaded.recovered_from_corrupt);
    assert!(loaded.notice.is_none());
    assert_eq!(loaded.state, initial);

    let mut updated = initial;
    updated.active_view = StudioView::ContractInspector;
    updated.inspect_spacing = false;
    save_persisted_state(&path, &updated).unwrap();
    assert!(!temp_state_path(&path).exists());

    let reloaded = load_persisted_state(Some(&path));
    assert_eq!(reloaded.state.active_view, StudioView::ContractInspector);
    assert!(!reloaded.state.inspect_spacing);
    assert_eq!(reloaded.state.schema_version, STUDIO_SCHEMA_VERSION);

    let legacy_json =
        r#"{"schema_version":1,"simulated_app":"idle-market","active_view":"settings-preview"}"#;
    fs::write(&path, legacy_json).unwrap();
    let legacy = load_persisted_state(Some(&path));
    assert!(!legacy.recovered_from_corrupt);
    assert!(legacy.notice.is_none());
    assert_eq!(legacy.state.active_view, StudioView::SettingsPreview);
    assert!(!legacy.state.dual_profile_enabled);
    assert_eq!(legacy.state.series_labels, SeriesLabelPreset::Generic);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn persistence_corrupt_json_and_bad_schema_quarantine() {
    let dir = unique_temp_dir("corrupt");
    let path = dir.join("studio_state.json");
    let backup = corrupt_backup_path(&path);

    let bad_json = "{ not valid json !!!";
    fs::write(&path, bad_json).unwrap();
    let outcome = load_persisted_state(Some(&path));
    assert!(outcome.recovered_from_corrupt);
    assert!(outcome.notice.is_some());
    assert_eq!(outcome.state, StudioPersistedState::default());
    assert!(!path.exists());
    assert_eq!(fs::read_to_string(&backup).unwrap(), bad_json);

    let bad_schema = "{\"schema_version\": 99}";
    fs::write(&path, bad_schema).unwrap();
    let outcome2 = load_persisted_state(Some(&path));
    assert!(outcome2.recovered_from_corrupt);
    assert!(outcome2.notice.unwrap().contains("99"));
    assert_eq!(fs::read_to_string(&backup).unwrap(), bad_schema);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn persistence_disabled_gate_never_writes() {
    let dir = unique_temp_dir("disabled");
    let path = dir.join("studio_state.json");
    let boot = StudioBootContext {
        initial: StudioPersistedState::default(),
        state_path: Some(path.clone()),
        persist_enabled: false,
        startup_notice: None,
    };

    let mut state = StudioState::from_boot(boot);
    assert_eq!(state.persistence_status, PersistenceStatus::SessionOnly);
    state.set_active_view(StudioView::ThemeEditor);
    state.set_density(Density::Compact);
    state.toggle_inspect_spacing();
    state.toggle_sidebar();

    assert!(!path.exists());
    assert_eq!(state.persistence_status, PersistenceStatus::SessionOnly);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn snippets_and_clipboard_helpers_work_headlessly() {
    let def = find_builtin_theme("idle-midnight").unwrap();
    let json = format_theme_json(def).unwrap();
    let parsed = ThemeDefinition::from_json_str(&json).unwrap();
    assert_eq!(parsed.id, def.id);
    assert_eq!(parsed.palette, def.palette);

    let rust_const = format_rust_palette_const(def);
    assert!(rust_const.contains("pub const IDLE_MIDNIGHT: ThemeDefinition"));
    assert!(rust_const.contains("ThemeId::from_static(\"idle-midnight\")"));
    assert!(rust_const.contains("HexColor::from_hex_u32(0x"));
    assert!(rust_const.contains("series_8:"));

    assert_eq!(format_icon_rust(IconId::Settings), "IconId::Settings");
    assert_eq!(
        format_icon_ts(IconId::ShieldCheck, IconSize::Md),
        "createItIcon('shield-check', 20)"
    );
    assert_eq!(format_css_var_ref("space-4"), "var(--it-space-4)");
    assert_eq!(format_css_var_ref("--it-card-pad"), "var(--it-card-pad)");
    assert_eq!(
        format_css_var_ref("var(--it-radius-md)"),
        "var(--it-radius-md)"
    );

    let proposal = format_proposal_template("idle-sync");
    assert!(proposal.contains("[IDLE-THEME PROPOSAL]"));
    assert!(proposal.contains("idle-sync"));

    assert_eq!(
        copy_text_to_clipboard("hello"),
        ClipboardResult::FallbackInline
    );
}

#[test]
fn ssr_renders_all_seven_views_with_shell_and_active_sidebar() {
    for view in StudioView::ALL {
        let initial = StudioPersistedState {
            active_view: view,
            ..StudioPersistedState::default()
        };
        let boot = StudioBootContext {
            initial,
            state_path: None,
            persist_enabled: false,
            startup_notice: None,
        };
        let html = render_with_boot(boot);

        assert!(html.contains("id=\"studio-ui\""), "missing studio-ui style");
        assert!(html.contains("it-app-shell"));
        assert!(html.contains("it-topbar"));
        assert!(html.contains("it-sidebar"));
        assert!(html.contains("class=\"it-sidebar-nav\""));
        assert!(html.contains("class=\"it-nav-label\""));
        assert!(html.contains("class=\"it-nav-badge\""));
        assert!(html.contains("it-footer"));
        assert!(html.contains("it-toast-stack"));
        assert!(html.contains("aria-current=\"page\""));
        let escaped_label = view.label().replace('&', "&#38;");
        assert!(
            html.contains(&escaped_label),
            "missing label '{escaped_label}'"
        );
        match view {
            StudioView::OverviewTokens => assert!(html.contains("20-Slot Resolved Palette")),
            StudioView::ThemeEditor => assert!(html.contains("20-Slot Color Editor")),
            StudioView::ComponentGallery => {
                assert!(html.contains("Actions &#38; Controls"));
                assert!(html.contains("it-slide-confirm"));
            }
            StudioView::IconBrowser => assert!(html.contains("Canonical Icon Grid")),
            StudioView::DensityLab => {
                assert!(html.contains("Measurements &#38; Material Guidelines"));
                assert!(html.contains("it-density-zone"));
            }
            StudioView::SettingsPreview => {
                assert!(html.contains("it-settings-panel"));
                assert!(html.contains("Reset Preview Settings"));
            }
            StudioView::ContractInspector => {
                assert!(html.contains("IT001"));
                assert!(html.contains("[IDLE-THEME PROPOSAL]"));
            }
        }
        assert!(!html.contains("Wave S1 shell"));
        assert!(!html.contains("studio-placeholder-grid"));
        assert!(html.contains("Idle Theme Studio"));
        assert!(html.contains("Inspect Spacing"));
        assert!(html.contains("Session only"));
        assert!(html.contains("16 themes | 11 swatches | 102 icons"));

        for nav_view in StudioView::ALL {
            let icon_attr = format!("data-it-icon=\"{}\"", nav_view.icon().as_str());
            assert!(
                html.contains(&icon_attr),
                "missing sidebar icon {icon_attr} on view {view:?}"
            );
        }
        assert!(html.contains("data-it-icon=\"settings\""));
    }
}

#[test]
fn ssr_toggles_inspect_spacing_theme_density_and_glass() {
    let default_html = render_with_boot(StudioBootContext::default());
    let default_body = strip_style_blocks(&default_html);
    assert!(!default_body.contains("data-it-inspect=\"spacing\""));
    assert!(default_body.contains("data-it-density=\"comfortable\""));
    assert!(default_body.contains("data-it-glass=\"crisp\""));
    assert!(default_body.contains("data-it-theme=\"idle-midnight\""));
    assert!(default_body.contains("aria-label=\"Switch to light theme\""));
    assert!(default_body.contains("data-it-icon=\"sun\""));

    let active = StudioPersistedState {
        inspect_spacing: true,
        config: idle_theme_core::ThemeConfig {
            appearance: AppearanceMode::Light,
            density: Density::Compact,
            glass: GlassIntensity::Liquid,
            ..idle_theme_core::ThemeConfig::default()
        },
        simulate_reduced_motion: true,
        simulate_reduced_transparency: true,
        ..StudioPersistedState::default()
    };
    let boot = StudioBootContext {
        initial: active,
        state_path: None,
        persist_enabled: false,
        startup_notice: Some("Recovered from corrupt backup.".to_string()),
    };
    let html = render_with_boot(boot);
    let body = strip_style_blocks(&html);
    assert!(body.contains("data-it-inspect=\"spacing\""));
    assert!(body.contains("data-it-debug-spacing=\"true\""));
    assert!(body.contains("data-it-density=\"compact\""));
    assert!(body.contains("data-it-glass=\"liquid\""));
    assert!(body.contains("data-it-kind=\"light\""));
    assert!(body.contains("data-it-theme=\"idle-daylight\""));
    assert!(body.contains("aria-label=\"Switch to dark theme\""));
    assert!(body.contains("data-it-icon=\"moon\""));
    assert!(body.contains("data-it-reduced-motion=\"true\""));
    assert!(body.contains("data-it-reduced-transparency=\"true\""));
    assert!(body.contains("State recovered"));
}

#[test]
fn ssr_contract_audit_across_all_seven_views() {
    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();

    for view in StudioView::ALL {
        for inspect in [false, true] {
            let config = if inspect {
                idle_theme_core::ThemeConfig {
                    appearance: AppearanceMode::Light,
                    density: Density::Compact,
                    glass: GlassIntensity::Liquid,
                    ..idle_theme_core::ThemeConfig::default()
                }
            } else {
                idle_theme_core::ThemeConfig::default()
            };
            let initial = StudioPersistedState {
                active_view: view,
                inspect_spacing: inspect,
                config,
                ..StudioPersistedState::default()
            };
            let html = render_with_boot(StudioBootContext {
                initial,
                state_path: None,
                persist_enabled: false,
                startup_notice: None,
            });
            assert!(
                !html.contains("title="),
                "native title= attribute found on {view:?}"
            );
            assert!(
                !html.contains("<title"),
                "native <title> tag found on {view:?}"
            );
            assert!(!has_external_url(&html), "external URL found on {view:?}");
            let stripped = strip_style_blocks(&html);
            assert!(
                !has_inline_style_hex_or_px(&stripped),
                "raw #hex or px in inline style found on {view:?}"
            );
            if !matches!(view, StudioView::OverviewTokens | StudioView::ThemeEditor) {
                let no_color_input = strip_color_input_values(&stripped);
                assert!(
                    !has_hex_color_literal(&no_color_input),
                    "raw #hex color found outside <style> and color input on {view:?}"
                );
            }
            for cls in extract_it_classes_from_html(&html) {
                assert!(
                    defined.contains(cls.as_str()),
                    "unregistered class '.{cls}' on {view:?}"
                );
            }
        }
    }
}
