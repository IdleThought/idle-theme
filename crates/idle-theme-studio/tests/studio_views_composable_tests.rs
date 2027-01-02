//! Headless `dioxus-ssr` tests for composable Gallery specimens, Agent & Workflows, and TS bridge.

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
struct GalleryHarnessProps {
    category: GalleryCategory,
    config: ThemeConfig,
}

#[component]
fn GalleryHarness(props: GalleryHarnessProps) -> Element {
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

fn render_gallery_cat(category: GalleryCategory, config: ThemeConfig) -> String {
    let mut dom =
        VirtualDom::new_with_props(GalleryHarness, GalleryHarnessProps { category, config });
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

fn assert_gallery_html_contract(label: &str, html: &str) {
    let body = strip_style_blocks(html);
    let body_no_color = strip_color_input_values(&body);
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

    let bytes = body_no_color.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'#' {
            let hex_len = bytes[i + 1..]
                .iter()
                .take_while(|c| c.is_ascii_hexdigit())
                .count();
            let after_ok = i + 1 + hex_len == bytes.len()
                || (!bytes[i + 1 + hex_len].is_ascii_alphanumeric()
                    && bytes[i + 1 + hex_len] != b'-'
                    && bytes[i + 1 + hex_len] != b'_');
            assert!(
                !(after_ok && matches!(hex_len, 3 | 4 | 6 | 8)),
                "{label}: raw #hex color literal found"
            );
        }
    }
}

#[test]
fn composable_specimens_render_under_semantic_categories_dark_and_light() {
    let dark_cfg = ThemeConfig {
        appearance: AppearanceMode::Dark,
        density: Density::Comfortable,
        ..ThemeConfig::default()
    };
    let light_cfg = ThemeConfig {
        appearance: AppearanceMode::Light,
        density: Density::Compact,
        ..ThemeConfig::default()
    };

    let cases: &[(GalleryCategory, &[&str])] = &[
        (GalleryCategory::AppShell, &["it-page-header", "it-toolbar"]),
        (
            GalleryCategory::Containers,
            &["it-tile", "it-tile-head", "it-kpi"],
        ),
        (
            GalleryCategory::Controls,
            &[
                "it-form-grid",
                "it-field",
                "it-setting-row",
                "it-slide-confirm",
            ],
        ),
        (
            GalleryCategory::Feedback,
            &["it-infotip-trigger", "it-inline-confirm"],
        ),
        (
            GalleryCategory::DataMedia,
            &[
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
                "Composable console mounted.",
            ],
        ),
    ];

    for (cat, markers) in cases {
        let html = render_gallery_cat(*cat, dark_cfg.clone());
        let body = strip_style_blocks(&html);
        for marker in *markers {
            assert!(body.contains(marker), "{cat:?}: missing marker: {marker}");
        }
        assert_gallery_html_contract(&format!("{cat:?}-dark"), &html);
    }

    let all_dark = render_gallery_cat(GalleryCategory::All, dark_cfg);
    let all_dark_body = strip_style_blocks(&all_dark);
    assert!(all_dark_body.contains("All (6)"));
    assert!(all_dark_body.contains("Agent &#38; Workflows"));
    for banned in [
        "Wave 2",
        "Wave 2 (v0.2.0)",
        "Wave 2 Composable Suite",
        "Orchestration &#38; Conversation",
    ] {
        assert!(
            !all_dark_body.contains(banned),
            "gallery all-dark must not contain '{banned}'"
        );
    }
    assert_gallery_html_contract("gallery-all-dark", &all_dark);

    let all_light = render_gallery_cat(GalleryCategory::All, light_cfg);
    assert!(all_light.contains("data-it-kind=\"light\""));
    assert!(all_light.contains("data-it-density=\"compact\""));
    assert!(all_light.contains("All (6)"));
    assert!(all_light.contains("Agent &#38; Workflows"));
    assert_gallery_html_contract("gallery-all-light", &all_light);
}

#[test]
fn agent_workflows_gallery_renders_all_eight_primitives_app_agnostically() {
    let html = render_gallery_cat(GalleryCategory::AgentWorkflows, ThemeConfig::default());
    let body = strip_style_blocks(&html);
    assert!(body.contains("Agent &#38; Workflows"));
    assert!(!body.contains("Orchestration &#38; Conversation"));
    for marker in [
        "it-turn-bar",
        "it-pipeline",
        "it-blocking-notice",
        "it-repo-sidebar",
        "it-clip-preview",
        "Capture Storyboard",
        "studio-media-viewport",
        "Offline preview",
        "data-it-icon=\"video\"",
        "it-dot",
        "it-timeline",
        "it-msg is-role-assistant",
        "it-msg is-role-worker",
        "it-composer",
    ] {
        assert!(
            body.contains(marker),
            "missing agent/workflow marker: {marker}"
        );
    }
    for banned in ["CloudGemini", "Antigravity", "idle-orchestration"] {
        assert!(
            !body.contains(banned),
            "gallery must stay app-agnostic: {banned}"
        );
    }
    assert_gallery_html_contract("gallery-agent-workflows", &html);
}

#[test]
fn agent_workflows_workspace_showcase_renders_dark_and_light() {
    let dark_html = render_gallery_cat(GalleryCategory::AgentWorkflows, ThemeConfig::default());
    let dark_body = strip_style_blocks(&dark_html);
    assert!(dark_body.contains("Agent &#38; Workflows"));
    assert!(!dark_body.contains("Orchestration &#38; Conversation"));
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
    assert_gallery_html_contract("gallery-agent-workflows-workspace-dark", &dark_html);

    let light_cfg = ThemeConfig {
        appearance: AppearanceMode::Light,
        density: Density::Compact,
        ..ThemeConfig::default()
    };
    let light_html = render_gallery_cat(GalleryCategory::AgentWorkflows, light_cfg);
    assert!(light_html.contains("data-it-kind=\"light\""));
    assert!(light_html.contains("data-it-density=\"compact\""));
    assert_gallery_html_contract("gallery-agent-workflows-workspace-light", &light_html);

    let mut oled_cfg = ThemeConfig {
        appearance: AppearanceMode::Dark,
        active_dark_theme_id: "oled-stealth".to_string(),
        glass: idle_theme_core::GlassIntensity::Liquid,
        ..ThemeConfig::default()
    };
    oled_cfg.vibe.oled_pure_black = true;
    let oled_html = render_gallery_cat(GalleryCategory::AgentWorkflows, oled_cfg);
    let oled_body = strip_style_blocks(&oled_html);
    assert!(oled_body.contains("data-it-theme=\"oled-stealth\""));
    assert!(oled_body.contains("data-it-glass=\"liquid\""));
    assert!(oled_body.contains("it-workspace-status-bar"));
    assert!(oled_body.contains("it-delivery-receipt"));
    assert!(oled_body.contains("Sent to Reasoning Model"));
    assert!(oled_body.contains("data-it-icon=\"sparkles\""));
    assert!(!oled_body.contains("data-it-icon=\"brain\""));
    assert_gallery_html_contract("gallery-agent-workflows-liquid-oled", &oled_html);
    assert!(light_html.contains("it-workspace-status-bar"));
    assert!(light_html.contains("it-delivery-receipt"));
    assert!(!strip_style_blocks(&light_html).contains("data-it-icon=\"brain\""));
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
    assert_gallery_html_contract("contract-inspector-11", &html);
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
    assert_gallery_html_contract("gallery-context-menu", &html);
}

#[test]
fn agent_workflows_rich_showcase_renders_dark_and_light() {
    let dark_html = render_gallery_cat(GalleryCategory::AgentWorkflows, ThemeConfig::default());
    let dark_body = strip_style_blocks(&dark_html);
    assert!(dark_body.contains("Agent &#38; Workflows"));
    assert!(!dark_body.contains("Orchestration &#38; Conversation"));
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
    assert_gallery_html_contract("gallery-agent-workflows-rich-dark", &dark_html);

    let light_cfg = ThemeConfig {
        appearance: AppearanceMode::Light,
        density: Density::Compact,
        ..ThemeConfig::default()
    };
    let light_html = render_gallery_cat(GalleryCategory::AgentWorkflows, light_cfg);
    assert!(light_html.contains("data-it-kind=\"light\""));
    assert!(light_html.contains("data-it-density=\"compact\""));
    assert_gallery_html_contract("gallery-agent-workflows-rich-light", &light_html);
}

fn assert_no_broken_gallery_media_refs(label: &str, html: &str) {
    let body = strip_style_blocks(html);
    let lower = body.to_ascii_lowercase();
    assert!(
        !lower.contains("capture-demo.mp4"),
        "{label}: removed capture-demo.mp4 reference still present"
    );
    assert!(
        !lower.contains("<video"),
        "{label}: unexpected <video> tag in rendered Gallery HTML"
    );
    assert!(
        !lower.contains("<source"),
        "{label}: unexpected <source> tag in rendered Gallery HTML"
    );

    let mut rest = lower.as_str();
    while let Some(pos) = rest.find("<img") {
        let after = &rest[pos..];
        let Some(gt) = after.find('>') else {
            panic!("{label}: unterminated <img> tag");
        };
        let tag = &after[..=gt];
        let src_start = tag
            .find("src=\"")
            .map(|idx| idx + "src=\"".len())
            .unwrap_or_else(|| panic!("{label}: <img> missing src attribute: {tag}"));
        let src_tail = &tag[src_start..];
        let src_end = src_tail
            .find('"')
            .unwrap_or_else(|| panic!("{label}: unterminated <img> src attribute: {tag}"));
        let src_val = &src_tail[..src_end];
        assert!(
            src_val.starts_with("data:"),
            "{label}: non-data: <img src=\"{src_val}\"> in rendered Gallery HTML"
        );
        rest = &after[gt + 1..];
    }
}

#[derive(Props, Clone, PartialEq)]
struct GalleryInitHarnessProps {
    init: GalleryInit,
    config: ThemeConfig,
}

#[component]
fn GalleryInitHarness(props: GalleryInitHarnessProps) -> Element {
    let state = use_signal(|| StudioState::from_boot(StudioBootContext::default()));
    rsx! {
        ItThemeProvider { config: props.config,
            ComponentGalleryPanel { state, init: props.init }
        }
    }
}

#[test]
fn gallery_renders_zero_broken_local_media_or_video_src_requests() {
    let boot = StudioBootContext {
        initial: StudioPersistedState {
            active_view: StudioView::ComponentGallery,
            ..StudioPersistedState::default()
        },
        state_path: None,
        persist_enabled: false,
        startup_notice: None,
    };
    let mut workbench = VirtualDom::new_with_props(StudioWorkbench, StudioWorkbenchProps { boot });
    workbench.rebuild_in_place();
    let workbench_html = dioxus_ssr::render(&workbench);
    assert_no_broken_gallery_media_refs("workbench-gallery-default", &workbench_html);
    assert_gallery_html_contract("workbench-gallery-default", &workbench_html);

    let light_cfg = ThemeConfig {
        appearance: AppearanceMode::Light,
        density: Density::Compact,
        ..ThemeConfig::default()
    };
    let all_dark = render_gallery_cat(GalleryCategory::All, ThemeConfig::default());
    assert_no_broken_gallery_media_refs("gallery-all-dark", &all_dark);
    assert_gallery_html_contract("gallery-all-dark-media", &all_dark);

    let all_light = render_gallery_cat(GalleryCategory::All, light_cfg);
    assert_no_broken_gallery_media_refs("gallery-all-light", &all_light);
    assert_gallery_html_contract("gallery-all-light-media", &all_light);

    let agent_default = render_gallery_cat(GalleryCategory::AgentWorkflows, ThemeConfig::default());
    assert_no_broken_gallery_media_refs("gallery-agent-default", &agent_default);
    assert_gallery_html_contract("gallery-agent-default-media", &agent_default);

    let mut err_dom = VirtualDom::new_with_props(
        GalleryInitHarness,
        GalleryInitHarnessProps {
            init: GalleryInit {
                category: GalleryCategory::AgentWorkflows,
                error: true,
                ..GalleryInit::default()
            },
            config: ThemeConfig::default(),
        },
    );
    err_dom.rebuild_in_place();
    let agent_error = dioxus_ssr::render(&err_dom);
    assert_no_broken_gallery_media_refs("gallery-agent-error", &agent_error);
    assert_gallery_html_contract("gallery-agent-error-media", &agent_error);
}
