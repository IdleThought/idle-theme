//! Headless `dioxus-ssr` and logic tests for Wave S3 (Views 3 and 5).

use std::collections::BTreeSet;

use dioxus::prelude::*;
use idle_theme_core::GlassIntensity;
use idle_theme_css::DEFINED_IT_CLASSES;
use idle_theme_dioxus::{
    ItAlertTone, ItButtonSize, ItDrawerMode, ItDrawerSide, ItModalSize, ItSortDirection,
    ItThemeProvider,
};
use idle_theme_studio::chrome::StudioOverlays;
use idle_theme_studio::views::density_lab::{DensityLabInit, DensityLabPanel, LabGlassCompare};
use idle_theme_studio::views::gallery::{
    ComponentGalleryPanel, GalleryCategory, GalleryIconSlot, GalleryInit,
};
use idle_theme_studio::views::gallery_data::{build_gallery_table_rows, next_sort_state};
use idle_theme_studio::{
    StudioBootContext, StudioPersistedState, StudioState, StudioView, StudioWorkbench,
    app::StudioWorkbenchProps,
};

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
struct GalleryHarnessProps {
    init: GalleryInit,
    push_sample_toast: bool,
}

#[component]
fn GalleryHarness(props: GalleryHarnessProps) -> Element {
    let state = use_signal(|| {
        let mut s = StudioState::from_boot(StudioBootContext::default());
        if props.push_sample_toast {
            s.push_toast(
                ItAlertTone::Safe,
                "Gallery Toast",
                Some("Toast notification test.".to_string()),
            );
        }
        s
    });
    rsx! {
        ItThemeProvider {
            ComponentGalleryPanel { state, init: props.init }
            StudioOverlays { state }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct LabHarnessProps {
    init: DensityLabInit,
    inspect_spacing: bool,
    global_glass: GlassIntensity,
}

#[component]
fn LabHarness(props: LabHarnessProps) -> Element {
    let state = use_signal(|| {
        let mut boot = StudioBootContext::default();
        boot.initial.inspect_spacing = props.inspect_spacing;
        boot.initial.config.glass = props.global_glass;
        StudioState::from_boot(boot)
    });
    rsx! {
        ItThemeProvider {
            DensityLabPanel { state, init: props.init }
        }
    }
}

fn render_gallery(init: GalleryInit, push_sample_toast: bool) -> String {
    let mut dom = VirtualDom::new_with_props(
        GalleryHarness,
        GalleryHarnessProps {
            init,
            push_sample_toast,
        },
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn render_lab(init: DensityLabInit, inspect_spacing: bool, global_glass: GlassIntensity) -> String {
    let mut dom = VirtualDom::new_with_props(
        LabHarness,
        LabHarnessProps {
            init,
            inspect_spacing,
            global_glass,
        },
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
        if tag.contains("type=\"color\"") {
            if let Some(vp) = tag.find("value=\"") {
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

fn assert_html_contract(label: &str, html: &str) {
    let body = strip_style_blocks(html);
    let body_no_color_input = strip_color_input_values(&body);
    assert!(!body.contains("title="), "{label}: native title= found");
    assert!(!body.contains("<title"), "{label}: native <title> found");
    assert!(!has_external_url(html), "{label}: external URL found");
    assert!(
        !has_inline_style_hex_or_px(&body),
        "{label}: raw #hex or px in inline style found"
    );
    assert!(
        !has_hex_color_literal(&body_no_color_input),
        "{label}: raw #hex found outside <style> and color input"
    );
    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    for cls in extract_it_classes(&body) {
        assert!(
            defined.contains(cls.as_str()),
            "{label}: unregistered class '.{cls}'"
        );
    }
}

#[test]
fn view3_gallery_renders_all_five_categories_and_primitives() {
    let html = render_view(
        StudioView::ComponentGallery,
        StudioPersistedState::default(),
    );
    let body = strip_style_blocks(&html);
    for tab in [
        "All (6)",
        "App Shell",
        "Containers",
        "Actions &#38; Controls",
        "Data &#38; Media",
        "Feedback &#38; Overlays",
        "Agent &#38; Workflows",
    ] {
        assert!(body.contains(tab), "missing tab '{tab}'");
    }
    assert!(!body.contains("Wave 2"), "removed Wave 2 label still found");
    assert!(
        !body.contains(">Orchestration<"),
        "renamed Orchestration tab label still found"
    );
    for marker in [
        "it-topbar",
        "it-sidebar",
        "it-strip",
        "it-split-pane",
        "it-settings-shell",
        "it-card",
        "is-elevated",
        "is-hero",
        "is-dashed",
        "is-accent",
        "it-kpi",
        "it-disclosure",
        "it-tabs",
        "is-underline",
        "is-pill",
        "is-rail",
        "it-btn",
        "it-icon-btn",
        "Switch to light theme",
        "it-segmented",
        "it-switch",
        "it-checkbox",
        "aria-checked=\"mixed\"",
        "it-radio-card",
        "it-input",
        "it-secret-input",
        "it-secret-input-actions",
        "it-textarea",
        "it-select",
        "it-slider",
        "it-slider-detent",
        "it-level-meter",
        "it-avatar",
        "it-chip",
        "is-signal-active",
        "it-hotkey-input",
        "it-slide-confirm",
        "it-color-picker",
        "it-table",
        "it-list",
        "it-dot",
        "it-badge",
        "it-badge-text",
        "AA 5.36:1",
        "it-progress",
        "it-kv-strip",
        "it-chart-frame",
        "data-it-chart=\"true\"",
        "it-media-frame",
        "data-it-glass=\"crisp\"",
        "it-console",
        "it-banner",
        "it-empty",
        "it-error-state",
        "it-spinner",
        "it-skeleton",
    ] {
        assert!(body.contains(marker), "missing marker '{marker}'");
    }
    assert!(html.contains(".studio-gallery-grid"));
    assert_html_contract("view3-default", &html);
}

#[test]
fn view3_gallery_category_filtering_isolates_sections() {
    let cases = [
        (
            GalleryCategory::AppShell,
            "ItContextualStrip (5 Variants)",
            "it-slide-confirm",
        ),
        (
            GalleryCategory::Containers,
            "ItTabBar (Underline, Pill &#38; Rail)",
            "it-console",
        ),
        (
            GalleryCategory::Controls,
            "ItSlideToConfirm &#38; ItColorPicker",
            "it-skeleton",
        ),
        (
            GalleryCategory::DataMedia,
            "ItDataTable (Sortable &#38; Expandable)",
            "it-radio-card",
        ),
        (
            GalleryCategory::Feedback,
            "Live Overlay Triggers &#38; Global Toasts",
            "it-color-picker",
        ),
        (
            GalleryCategory::AgentWorkflows,
            "Agent &#38; Workflows",
            "it-color-picker",
        ),
    ];
    for (cat, must_have, must_not_have) in cases {
        let html = render_gallery(
            GalleryInit {
                category: cat,
                ..GalleryInit::default()
            },
            false,
        );
        let body = strip_style_blocks(&html);
        assert!(body.contains(must_have), "{cat:?}: missing '{must_have}'");
        assert!(
            !body.contains(must_not_have),
            "{cat:?}: unexpectedly rendered '{must_not_have}'"
        );
        assert_html_contract("view3-filtered", &html);
    }
    assert_eq!(
        GalleryCategory::from_str_id("agent-workflows"),
        GalleryCategory::AgentWorkflows
    );
    assert_eq!(GalleryCategory::from_str_id("wave2"), GalleryCategory::All);
    assert_eq!(
        GalleryCategory::from_str_id("orchestration"),
        GalleryCategory::All
    );
}

#[test]
fn view3_gallery_live_toggles_and_overlay_open_states() {
    let toggled_html = render_gallery(
        GalleryInit {
            disabled: true,
            loading: true,
            error: true,
            btn_size: ItButtonSize::Sm,
            icon_slot: GalleryIconSlot::Trailing,
            ..GalleryInit::default()
        },
        false,
    );
    let toggled_body = strip_style_blocks(&toggled_html);
    for marker in [
        "aria-disabled=\"true\"",
        "aria-busy=\"true\"",
        "is-loading",
        "is-sm",
        "is-error",
        "aria-invalid=\"true\"",
        "it-input-error",
    ] {
        assert!(
            toggled_body.contains(marker),
            "missing toggle marker '{marker}'"
        );
    }
    assert_html_contract("view3-toggles", &toggled_html);

    let overlay_html = render_gallery(
        GalleryInit {
            modal_open: true,
            modal_size: ItModalSize::Lg,
            drawer_open: true,
            drawer_mode: ItDrawerMode::Overlay,
            drawer_side: ItDrawerSide::Left,
            popover_open: true,
            context_menu_open: true,
            infotip_open: true,
            tooltip_open: true,
            table_sort_key: Some("latency".to_string()),
            table_sort_dir: ItSortDirection::Ascending,
            table_expanded: true,
            ..GalleryInit::default()
        },
        true,
    );
    let overlay_body = strip_style_blocks(&overlay_html);
    for marker in [
        "role=\"dialog\"",
        "aria-modal=\"true\"",
        "it-modal is-lg",
        "it-drawer is-overlay is-left",
        "it-popover",
        "it-context-menu",
        "role=\"menu\"",
        "User Volume",
        "it-menu-item",
        "it-infotip-popover",
        "it-tooltip",
        "aria-sort=\"ascending\"",
        "it-tr-child",
        "Gallery Toast",
    ] {
        assert!(
            overlay_body.contains(marker),
            "missing overlay/table marker '{marker}'"
        );
    }
    assert_html_contract("view3-overlays", &overlay_html);

    let (k1, d1) = next_sort_state(None, ItSortDirection::None, "latency");
    assert_eq!(k1.as_deref(), Some("latency"));
    assert_eq!(d1, ItSortDirection::Ascending);
    let (k2, d2) = next_sort_state(k1.as_deref(), d1, "latency");
    assert_eq!(k2.as_deref(), Some("latency"));
    assert_eq!(d2, ItSortDirection::Descending);
    let (k3, d3) = next_sort_state(k2.as_deref(), d2, "latency");
    assert_eq!(k3, None);
    assert_eq!(d3, ItSortDirection::None);

    let mut expanded = BTreeSet::new();
    expanded.insert("gw".to_string());
    let rows = build_gallery_table_rows(Some("latency"), ItSortDirection::Ascending, &expanded);
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0].id, "syn");
    assert_eq!(rows[1].id, "gw");
    assert!(rows[2].is_child);
}

#[test]
fn view5_density_lab_zones_specs_and_inspect_overlay() {
    let html = render_view(StudioView::DensityLab, StudioPersistedState::default());
    let body = strip_style_blocks(&html);
    assert!(body.contains("data-it-density=\"comfortable\""));
    assert!(body.contains("data-it-density=\"compact\""));
    assert!(body.contains("it-media-frame"));
    assert!(body.contains("data-it-glass=\"liquid\""));
    assert!(body.contains("data-it-glass=\"crisp\""));
    assert!(body.contains("Measurements &#38; Material Guidelines"));
    assert!(body.contains("Google / Material Spacing Rules"));
    assert!(body.contains("3-Plane Glass &#38; Blur Budget"));
    for spec in [
        "34px",
        "28px",
        "24px",
        "52px",
        "44px",
        "256px",
        "224px",
        "16px",
        "12px",
        "38px",
        "30px",
        "20px 24px",
        "16px 20px",
        "34x34px",
        "28x28px",
        "24x24px",
    ] {
        assert!(body.contains(spec), "missing spec '{spec}'");
    }
    assert_html_contract("view5-default", &html);

    let inspect_state = StudioPersistedState {
        inspect_spacing: true,
        ..StudioPersistedState::default()
    };
    let inspect_html = render_view(StudioView::DensityLab, inspect_state);
    let inspect_body = strip_style_blocks(&inspect_html);
    assert!(inspect_body.contains("data-it-inspect=\"spacing\""));
    assert!(inspect_body.contains("data-it-debug-spacing=\"true\""));
    assert!(inspect_body.contains("zone: comfortable"));
    assert!(inspect_body.contains("zone: compact"));
    assert!(inspect_body.contains("viewport: crisp"));
    assert!(
        inspect_html.contains(".studio-workspace[data-it-inspect=\"spacing\"] .it-density-zone")
    );
    assert_html_contract("view5-inspect", &inspect_html);

    let both_liquid = render_lab(
        DensityLabInit {
            glass_compare: LabGlassCompare::Liquid,
            ..DensityLabInit::default()
        },
        false,
        GlassIntensity::Crisp,
    );
    let bl_body = strip_style_blocks(&both_liquid);
    assert!(bl_body.contains("Both Liquid"));
    assert!(bl_body.contains("data-it-glass=\"liquid\""));
    assert!(bl_body.contains("data-it-glass=\"crisp\""));
    assert_html_contract("view5-both-liquid", &both_liquid);

    let follow = render_lab(
        DensityLabInit {
            glass_compare: LabGlassCompare::FollowGlobal,
            ..DensityLabInit::default()
        },
        true,
        GlassIntensity::Crisp,
    );
    let follow_body = strip_style_blocks(&follow);
    assert!(follow_body.contains("Global (Crisp)"));
    assert!(follow_body.contains("glass: global"));
    assert_html_contract("view5-follow", &follow);
}
