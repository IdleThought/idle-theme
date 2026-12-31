//! Headless `dioxus-ssr` tests for Wave 5B-3 (`idle-theme-studio` Wave 2 showcase & TS bridge).

use std::collections::BTreeSet;

use dioxus::prelude::*;
use idle_theme_core::{AppearanceMode, Density, ThemeConfig};
use idle_theme_css::DEFINED_IT_CLASSES;
use idle_theme_dioxus::ItThemeProvider;
use idle_theme_studio::views::contract_data::build_live_contract_snapshot;
use idle_theme_studio::views::gallery::{ComponentGalleryPanel, GalleryCategory, GalleryInit};
use idle_theme_studio::{
    StudioBootContext, StudioPersistedState, StudioState, StudioView, StudioWorkbench,
    app::StudioWorkbenchProps,
};

#[derive(Props, Clone, PartialEq)]
struct Wave2HarnessProps {
    category: GalleryCategory,
    config: ThemeConfig,
}

#[component]
fn Wave2Harness(props: Wave2HarnessProps) -> Element {
    let state = use_signal(|| StudioState::from_boot(StudioBootContext::default()));
    rsx! {
        ItThemeProvider { config: props.config,
            ComponentGalleryPanel {
                state,
                init: GalleryInit {
                    category: props.category,
                    ..GalleryInit::default()
                },
            }
        }
    }
}

fn render_wave2(category: GalleryCategory, config: ThemeConfig) -> String {
    let mut dom = VirtualDom::new_with_props(Wave2Harness, Wave2HarnessProps { category, config });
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

fn assert_wave2_html_contract(label: &str, html: &str) {
    let body = strip_style_blocks(html);
    assert!(!body.contains(" title="), "{label}: native title= found");
    assert!(!body.contains("<title"), "{label}: native <title> found");

    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    let mut rest = body.as_str();
    while let Some(pos) = rest.find("class=\"") {
        let after = &rest[pos + "class=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        for tok in after[..end].split_whitespace() {
            if tok.starts_with("it-") {
                assert!(
                    defined.contains(tok),
                    "{label}: unregistered class '.{tok}'"
                );
            }
        }
        rest = &after[end + 1..];
    }

    let mut srest = body.as_str();
    while let Some(pos) = srest.find("style=\"") {
        let after = &srest[pos + "style=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        assert!(
            !after[..end].to_ascii_lowercase().contains("px"),
            "{label}: inline px style found: {}",
            &after[..end]
        );
        srest = &after[end + 1..];
    }

    let bytes = body.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'#' {
            let hex_len = bytes[i + 1..]
                .iter()
                .take_while(|c| c.is_ascii_hexdigit())
                .count();
            assert!(
                !matches!(hex_len, 3 | 4 | 6 | 8),
                "{label}: raw #hex color literal found"
            );
        }
    }
}

#[test]
fn wave2_showcase_renders_all_v020_primitives_dark_and_light() {
    let dark_cfg = ThemeConfig {
        appearance: AppearanceMode::Dark,
        density: Density::Comfortable,
        ..ThemeConfig::default()
    };
    let dark_html = render_wave2(GalleryCategory::Wave2, dark_cfg);
    let body = strip_style_blocks(&dark_html);

    for marker in [
        "Wave 2 Composable Suite (v0.2.0)",
        "it-page-header",
        "it-toolbar",
        "it-tile",
        "it-tile-head",
        "it-kpi",
        "it-form-grid",
        "it-field",
        "it-setting-row",
        "it-infotip-trigger",
        "it-slide-confirm",
        "it-inline-confirm",
        "it-table is-sticky-head is-compact is-striped",
        "it-th-btn",
        "it-th-sort-icon",
        "it-chart-frame",
        "it-chart-legend",
        "it-chart-yaxis is-column",
        "it-chart-svg",
        "it-chart-gridline",
        "it-chart-line",
        "it-chart-area",
        "it-chart-crosshair",
        "it-chart-hover-card",
        "data-it-auto-scroll=\"true\"",
        "Wave 2 showcase mounted.",
    ] {
        assert!(body.contains(marker), "missing Wave 2 marker: {marker}");
    }
    assert_wave2_html_contract("wave2-dark-comfortable", &dark_html);

    let light_cfg = ThemeConfig {
        appearance: AppearanceMode::Light,
        density: Density::Compact,
        ..ThemeConfig::default()
    };
    let light_html = render_wave2(GalleryCategory::Wave2, light_cfg);
    assert!(light_html.contains("data-it-kind=\"light\""));
    assert!(light_html.contains("data-it-density=\"compact\""));
    assert_wave2_html_contract("wave2-light-compact", &light_html);

    let all_html = render_wave2(GalleryCategory::All, ThemeConfig::default());
    assert!(all_html.contains("All (7)"));
    assert!(all_html.contains("Wave 2 (v0.2.0)"));
    assert!(all_html.contains("Wave 2 Composable Suite (v0.2.0)"));
    assert!(all_html.contains("Orchestration &#38; Conversation (v0.2.0)"));
    assert_wave2_html_contract("wave2-all", &all_html);
}

#[test]
fn orchestration_gallery_renders_all_eight_primitives_app_agnostically() {
    let html = render_wave2(GalleryCategory::Orchestration, ThemeConfig::default());
    let body = strip_style_blocks(&html);
    for marker in [
        "it-turn-bar",
        "it-pipeline",
        "it-blocking-notice",
        "it-repo-sidebar",
        "it-clip-preview",
        "it-timeline",
        "it-msg is-role-assistant",
        "it-msg is-role-worker",
        "it-composer",
    ] {
        assert!(
            body.contains(marker),
            "missing orchestration marker: {marker}"
        );
    }
    for banned in ["CloudGemini", "Antigravity", "idle-orchestration"] {
        assert!(
            !body.contains(banned),
            "gallery must stay app-agnostic: {banned}"
        );
    }
    assert_wave2_html_contract("gallery-orchestration", &html);
}

#[test]
fn orchestration_workspace_showcase_renders_dark_and_light() {
    let dark_html = render_wave2(GalleryCategory::Orchestration, ThemeConfig::default());
    let dark_body = strip_style_blocks(&dark_html);
    for marker in [
        "it-repo-nav-item",
        "it-repo-nav-meta",
        "autonomous-orchestrator",
        "design-system-primitives-workspace",
        "it-dual-workspace",
        "it-agent-pane-head",
        "it-composer-target-bar",
        "it-target-pill",
        "it-auto-scroll",
        "it-activity-stream",
        "it-thinking",
        "it-plan-checklist",
        "it-tool-row",
        "it-heartbeat-strip",
        "11m 42s",
        "Last activity 3s ago",
    ] {
        assert!(dark_body.contains(marker), "missing dark marker: {marker}");
    }
    assert_wave2_html_contract("gallery-orchestration-workspace-dark", &dark_html);

    let light_cfg = ThemeConfig {
        appearance: AppearanceMode::Light,
        density: Density::Compact,
        ..ThemeConfig::default()
    };
    let light_html = render_wave2(GalleryCategory::Orchestration, light_cfg);
    assert!(light_html.contains("data-it-kind=\"light\""));
    assert!(light_html.contains("data-it-density=\"compact\""));
    assert_wave2_html_contract("gallery-orchestration-workspace-light", &light_html);
}

#[test]
fn contract_inspector_lists_all_11_artifacts_including_ts_context_menu() {
    let snapshot = build_live_contract_snapshot();
    assert_eq!(snapshot.artifacts.len(), 11);
    let paths: BTreeSet<&str> = snapshot.artifacts.iter().map(|e| e.path.as_str()).collect();
    assert!(paths.contains("ts/tooltip.ts"));
    assert!(paths.contains("ts/primitives.ts"));
    assert!(paths.contains("ts/context_menu.ts"));

    let boot = StudioBootContext {
        initial: StudioPersistedState {
            active_view: StudioView::ContractInspector,
            ..StudioPersistedState::default()
        },
        state_path: None,
        persist_enabled: false,
        startup_notice: None,
    };
    let mut dom = VirtualDom::new_with_props(StudioWorkbench, StudioWorkbenchProps { boot });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let body = strip_style_blocks(&html);
    assert!(body.contains("Deterministic Artifacts &#38; SHA-256 Digests (11)"));
    assert!(body.contains("ts/tooltip.ts"));
    assert!(body.contains("ts/primitives.ts"));
    assert!(body.contains("ts/context_menu.ts"));
    assert_wave2_html_contract("contract-inspector-11", &html);
}

#[derive(Props, Clone, PartialEq)]
struct ContextMenuHarnessProps {
    config: ThemeConfig,
}

#[component]
fn ContextMenuHarness(props: ContextMenuHarnessProps) -> Element {
    let state = use_signal(|| StudioState::from_boot(StudioBootContext::default()));
    rsx! {
        ItThemeProvider { config: props.config,
            ComponentGalleryPanel {
                state,
                init: GalleryInit {
                    category: GalleryCategory::Controls,
                    context_menu_open: true,
                    ..GalleryInit::default()
                },
            }
        }
    }
}

#[test]
fn gallery_context_menu_specimen_renders_slider_detent_and_voice_items() {
    let mut dom = VirtualDom::new_with_props(
        ContextMenuHarness,
        ContextMenuHarnessProps {
            config: ThemeConfig::default(),
        },
    );
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let body = strip_style_blocks(&html);
    for marker in [
        "it-context-menu",
        "role=\"menu\"",
        "it-context-menu-section",
        "Speaker One",
        "User Volume",
        "min=\"0\" max=\"200\" step=\"5\" value=\"100\"",
        "it-slider-detent is-at-detent",
        "--it-slider-detent-pct: 50%;",
        "100%",
        "role=\"menuitemcheckbox\"",
        "Local Mute",
        "it-context-menu-divider",
        "it-menu-item is-danger",
        "Disconnect Call",
    ] {
        assert!(
            body.contains(marker),
            "missing context menu marker: {marker}"
        );
    }
    assert_wave2_html_contract("gallery-context-menu", &html);
}

#[test]
fn orchestration_rich_showcase_renders_dark_and_light() {
    let dark_html = render_wave2(GalleryCategory::Orchestration, ThemeConfig::default());
    let dark_body = strip_style_blocks(&dark_html);
    for marker in [
        "it-tool-group is-running",
        "Explored 15 files",
        "Reading lint_advisory_suppress.rs",
        "Verified 4 checks",
        "it-expandable-preview",
        "Implementation Plan",
        "Short Response",
        "it-md",
        "it-md-code-block",
        "it-md-table",
        "it-dropzone",
        "it-attachment-strip",
        "it-attachment-chip",
        "it-attachment-chip-thumb",
        "capture-dark.png",
        "smoke-walkthrough.mp4",
        "release-notes-long-filename.md",
        "spellcheck=\"true\"",
    ] {
        assert!(dark_body.contains(marker), "missing rich marker: {marker}");
    }
    let lower_dark = dark_body.to_ascii_lowercase();
    assert!(!lower_dark.contains("http://"));
    assert!(!lower_dark.contains("https://"));
    assert_wave2_html_contract("gallery-orchestration-rich-dark", &dark_html);

    let light_cfg = ThemeConfig {
        appearance: AppearanceMode::Light,
        density: Density::Compact,
        ..ThemeConfig::default()
    };
    let light_html = render_wave2(GalleryCategory::Orchestration, light_cfg);
    assert!(light_html.contains("data-it-kind=\"light\""));
    assert!(light_html.contains("data-it-density=\"compact\""));
    assert_wave2_html_contract("gallery-orchestration-rich-light", &light_html);
}
