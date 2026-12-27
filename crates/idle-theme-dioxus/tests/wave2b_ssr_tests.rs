//! Pure unit tests and headless `dioxus-ssr` contract tests for Wave 5B-2 (Wave 2B + Tier 1.1).

use std::collections::BTreeSet;

use dioxus::prelude::*;
use idle_theme_core::{AppearanceMode, ThemeConfig, ThemeKind};
use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES};
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn inline_confirm_state_transitions_and_escape_guards() {
    let mut st = ItInlineConfirmState::default();
    assert!(!st.is_armed());
    assert_eq!(st.on_escape(), InlineConfirmOutcome::NoOp);
    assert_eq!(st.cancel(), InlineConfirmOutcome::NoOp);
    assert_eq!(st.confirm(false), InlineConfirmOutcome::NoOp);

    // Disabled blocks arming.
    assert_eq!(st.arm(true), InlineConfirmOutcome::NoOp);
    assert!(!st.is_armed());

    // Idle -> Armed -> Confirm -> Idle.
    assert_eq!(st.arm(false), InlineConfirmOutcome::Armed);
    assert!(st.is_armed());
    assert_eq!(st.arm(false), InlineConfirmOutcome::NoOp);
    assert_eq!(st.confirm(true), InlineConfirmOutcome::NoOp);
    assert!(st.is_armed());
    assert_eq!(st.confirm(false), InlineConfirmOutcome::Confirmed);
    assert!(!st.is_armed());

    // Idle -> Armed -> Cancel -> Idle.
    assert_eq!(st.arm(false), InlineConfirmOutcome::Armed);
    assert_eq!(st.cancel(), InlineConfirmOutcome::Cancelled);
    assert!(!st.is_armed());
    assert_eq!(st.cancel(), InlineConfirmOutcome::NoOp);

    // Escape cancels only while armed.
    assert_eq!(st.arm(false), InlineConfirmOutcome::Armed);
    assert_eq!(st.on_escape(), InlineConfirmOutcome::Cancelled);
    assert!(!st.is_armed());
    assert_eq!(st.on_escape(), InlineConfirmOutcome::NoOp);

    assert!(ItInlineConfirmState::from_armed(true).is_armed());
    assert!(!ItInlineConfirmState::from_armed(false).is_armed());
}

#[test]
fn nav_item_class_and_tooltip_resolution_helpers() {
    assert_eq!(it_nav_item_class(false, false, None), "it-nav-item");
    assert_eq!(
        it_nav_item_class(true, false, Some("extra")),
        "it-nav-item is-active extra"
    );
    assert_eq!(
        it_nav_item_class(true, true, None),
        "it-nav-item is-active is-disabled"
    );

    assert_eq!(nav_item_tooltip_text("Home", false, None), None);
    assert_eq!(
        nav_item_tooltip_text("Home", true, None),
        Some("Home".to_string())
    );
    assert_eq!(
        nav_item_tooltip_text("Home", false, Some("  Go home  ")),
        Some("Go home".to_string())
    );
    assert_eq!(nav_item_tooltip_text("Home", false, Some("   ")), None);
    assert_eq!(
        nav_item_tooltip_text("Home", true, Some("   ")),
        Some("Home".to_string())
    );
}

#[test]
fn ssr_theme_toggle_tier1_size_placement_and_context_fallback() {
    fn no_provider_app() -> Element {
        rsx! {
            div {
                ItThemeToggle {
                    size: ItButtonSize::Default,
                    tooltip_open: true,
                    tooltip_placement: ItTooltipPlacement::Bottom,
                }
                ItThemeToggle {
                    size: ItButtonSize::Sm,
                    kind: ThemeKind::Light,
                    tooltip_open: true,
                    tooltip_placement: ItTooltipPlacement::Right,
                }
            }
        }
    }

    let standalone = render_ssr(no_provider_app);
    assert!(standalone.contains("class=\"it-icon-btn\""));
    assert!(standalone.contains("class=\"it-icon-btn is-sm\""));
    assert!(standalone.contains("data-it-icon=\"sun\""));
    assert!(standalone.contains("data-it-icon=\"moon\""));
    assert!(standalone.contains("data-it-placement=\"bottom\""));
    assert!(standalone.contains("data-it-placement=\"right\""));
    assert_wave2b_html_contract(&standalone);

    fn light_provider_app() -> Element {
        let cfg = ThemeConfig {
            appearance: AppearanceMode::Light,
            ..ThemeConfig::default()
        };
        rsx! {
            ItThemeProvider { config: cfg,
                ItThemeToggle {
                    size: ItButtonSize::Sm,
                    tooltip_open: true,
                    tooltip_placement: ItTooltipPlacement::Bottom,
                }
            }
        }
    }

    let light_html = render_ssr(light_provider_app);
    let light_body = strip_style_blocks(&light_html);
    assert!(light_body.contains("data-it-icon=\"moon\""));
    assert!(light_body.contains("aria-label=\"Switch to dark theme\""));
    assert!(light_body.contains("data-it-placement=\"bottom\""));
    assert_wave2b_html_contract(&light_html);

    fn dark_provider_app() -> Element {
        let cfg = ThemeConfig {
            appearance: AppearanceMode::Dark,
            ..ThemeConfig::default()
        };
        rsx! {
            ItThemeProvider { config: cfg,
                ItThemeToggle { size: ItButtonSize::Default, tooltip_open: true }
            }
        }
    }

    let dark_html = render_ssr(dark_provider_app);
    let dark_body = strip_style_blocks(&dark_html);
    assert!(dark_body.contains("data-it-icon=\"sun\""));
    assert!(dark_body.contains("aria-label=\"Switch to light theme\""));
    assert_wave2b_html_contract(&dark_html);
}

#[test]
fn ssr_page_header_and_toolbar() {
    fn app() -> Element {
        rsx! {
            div {
                ItPageHeader {
                    eyebrow: "Telemetry",
                    title: "Overview",
                    subtitle: "Live hardware utilization",
                    leading: rsx! { ItIconButton { icon: IconId::ArrowLeft, aria_label: "Back" } },
                    badge: rsx! { ItBadge { tone: ItTone::Safe, "Live" } },
                    actions: rsx! { ItButton { variant: ItButtonVariant::Primary, size: ItButtonSize::Sm, "Snapshot" } },
                    compact: true,
                }
                ItToolbar {
                    start: rsx! { ItSearchInput { value: "gpu", on_clear: move |_| {} } },
                    end: rsx! { ItButton { size: ItButtonSize::Sm, "Export" } },
                    compact: true,
                    wrap: true,
                    ItBadge { tone: ItTone::Neutral, "4 active" }
                }
                ItToolbar {
                    wrap: false,
                    ItButton { size: ItButtonSize::Sm, "Flat item" }
                }
                ItToolbar {
                    start: rsx! { ItBadge { tone: ItTone::Info, "Slot-only start" } },
                    end: rsx! { ItButton { size: ItButtonSize::Sm, "Slot-only end" } },
                }
            }
        }
    }

    let html = render_ssr(app);
    for marker in [
        "class=\"it-page-header is-compact\"",
        "class=\"it-page-header-main\"",
        "class=\"it-page-header-leading\"",
        "class=\"it-page-header-copy\"",
        "class=\"it-page-eyebrow\"",
        "class=\"it-page-title-row\"",
        "class=\"it-page-title\"",
        "class=\"it-page-subtitle\"",
        "class=\"it-page-actions\"",
        "class=\"it-toolbar is-compact is-wrap\" role=\"toolbar\"",
        "class=\"it-toolbar-group is-start\"",
        "class=\"it-toolbar-group is-end\"",
        "class=\"it-toolbar\" role=\"toolbar\"",
        "Slot-only start",
        "Slot-only end",
    ] {
        assert!(html.contains(marker), "missing expected marker: {marker}");
    }
    assert_wave2b_html_contract(&html);
}

#[test]
fn ssr_flexible_shell_primitives_and_router_link_frame() {
    fn two_zone_opaque_app() -> Element {
        rsx! {
            ItAppShell {
                topbar: rsx! {
                    ItTopBar {
                        layout: ItTopBarLayout::TwoZone,
                        glass: false,
                        start: rsx! { span { "Breadcrumbs" } },
                        end: rsx! { ItThemeToggle { size: ItButtonSize::Sm } },
                    }
                },
                strips: rsx! {
                    ItContextualStrip { variant: ItStripVariant::Warn, "Alert 1" }
                    ItContextualStrip { variant: ItStripVariant::Accent, "Alert 2" }
                },
                sidebar: rsx! {
                    ItSidebar {
                        collapsed: true,
                        show_collapse_toggle: false,
                        on_toggle_collapse: move |_| {},
                        header: rsx! { ItIcon { id: IconId::Layers, size: IconSize::Sm } },
                        ItNavGroup { label: "System",
                            ItNavItem {
                                label: "Overview",
                                icon: IconId::Home,
                                active: true,
                                collapsed: true,
                            }
                            ItNavItem {
                                label: "Settings",
                                icon: IconId::Settings,
                                tooltip: "App preferences",
                                disabled: true,
                            }
                            ItNavLinkFrame {
                                label: "CPU Metrics",
                                collapsed: true,
                                tooltip_open: true,
                                a {
                                    href: "/cpu",
                                    class: "{it_nav_item_class(true, false, None)}",
                                    aria_current: "page",
                                    ItNavItemContent {
                                        label: "CPU Metrics",
                                        icon: IconId::Cpu,
                                        collapsed: true,
                                        badge: rsx! { ItBadge { "9" } },
                                    }
                                }
                            }
                        }
                    }
                },
                pre_main: rsx! { div { class: "it-panel-desc", "Pinned metrics bar" } },
                overlays: rsx! { ItToastStack { ItToast { tone: ItAlertTone::Info, heading: "Ready" } } },
                div { "Main view" }
            }
        }
    }

    let html = render_ssr(two_zone_opaque_app);
    for marker in [
        "class=\"it-app-shell-strips\"",
        "class=\"it-app-shell-content\"",
        "class=\"it-app-shell-pre-main\"",
        "class=\"it-app-shell-overlays\"",
        "class=\"it-topbar is-sticky is-two-zone is-opaque\"",
        "class=\"it-sidebar-header\"",
        "class=\"it-sidebar-nav\"",
        "class=\"it-nav-item is-active\"",
        "class=\"it-nav-item is-disabled\"",
        "data-it-placement=\"right\"",
        "href=\"/cpu\"",
        "class=\"it-sr-only\"",
    ] {
        assert!(html.contains(marker), "missing expected marker: {marker}");
    }
    assert!(
        !html.contains("it-topbar-zone is-center"),
        "TwoZone topbar without center must omit dead center zone"
    );
    assert!(
        !html.contains("Toggle sidebar"),
        "show_collapse_toggle: false must hide sidebar collapse button"
    );
    assert!(
        !html.contains("it-nav-badge"),
        "collapsed ItNavItem must omit it-nav-badge"
    );
    assert_no_button_inside_anchor(&html);
    assert_wave2b_html_contract(&html);

    fn compact_and_expanded_nav_app() -> Element {
        rsx! {
            div {
                ItTopBar {
                    layout: ItTopBarLayout::Compact,
                    start: rsx! { span { "Media" } },
                    end: rsx! { span { "Controls" } },
                }
                ItTopBar {
                    layout: ItTopBarLayout::ThreeZone,
                    center: rsx! { span { "Centered" } },
                }
                ItTopBar {
                    layout: ItTopBarLayout::ThreeZone,
                    wrap: true,
                    center: rsx! { span { "Wrapped" } },
                }
                ItNavItem {
                    label: "Expanded",
                    icon: IconId::Home,
                    collapsed: false,
                    badge: rsx! { ItBadge { "12" } },
                }
            }
        }
    }

    let compact_html = render_ssr(compact_and_expanded_nav_app);
    assert!(compact_html.contains("class=\"it-topbar is-sticky is-compact\""));
    assert!(compact_html.contains("data-it-density=\"compact\""));
    assert!(compact_html.contains("class=\"it-topbar is-sticky\""));
    assert!(compact_html.contains("class=\"it-topbar is-sticky is-wrap\""));
    assert!(compact_html.contains("it-topbar-zone is-center"));
    assert!(compact_html.contains("class=\"it-nav-label\""));
    assert!(compact_html.contains("class=\"it-nav-badge\""));
    assert!(
        !compact_html.contains("it-tooltip-wrap"),
        "expanded ItNavItem without tooltip override must not wrap in ItTooltip"
    );
    assert_wave2b_html_contract(&compact_html);
}

#[test]
fn ssr_dialogs_modal_v2_confirm_modal_and_inline_confirm() {
    fn app() -> Element {
        rsx! {
            div {
                ItModal {
                    open: true,
                    heading: "Edit Profile",
                    heading_id: "profile-modal-title",
                    eyebrow: "Workspace",
                    subtitle: "Update display settings",
                    size: ItModalSize::Lg,
                    close_on_backdrop: false,
                    on_close: move |_| {},
                    footer: rsx! { ItButton { variant: ItButtonVariant::Primary, "Save" } },
                    p { "Body" }
                }
                ItModal {
                    open: true,
                    heading: "Plain Modal",
                    size: ItModalSize::Md,
                    p { "Legacy body" }
                }
                ItConfirmModal { open: false, title: "Hidden Confirm", "Nope" }
                ItConfirmModal {
                    open: true,
                    title: "Apply Changes",
                    variant: ItButtonVariant::Primary,
                    confirm_label: "Apply",
                    cancel_label: "Keep editing",
                    on_confirm: move |_| {},
                    on_cancel: move |_| {},
                    p { "Review before applying." }
                }
                ItConfirmModal {
                    open: true,
                    title: "Delete Workspace",
                    variant: ItButtonVariant::Danger,
                    disabled: true,
                    confirm_label: "Delete",
                    cancel_label: "Cancel",
                    on_confirm: move |_| {},
                    on_cancel: move |_| {},
                    p { "This action cannot be undone." }
                }
                ItInlineConfirm {
                    label: "Reset cache",
                    confirm_label: "Confirm",
                    cancel_label: "Cancel",
                }
                ItInlineConfirm {
                    label: "Purge history",
                    armed: true,
                    confirm_label: "Yes, purge",
                    cancel_label: "Keep",
                }
                ItInlineConfirm {
                    label: "Delete item?",
                    armed: true,
                    confirm_label: "Delete",
                    cancel_label: "No",
                }
                ItInlineConfirm {
                    label: "Disabled action",
                    armed: true,
                    disabled: true,
                }
            }
        }
    }

    let html = render_ssr(app);
    for marker in [
        "role=\"dialog\"",
        "aria-modal=\"true\"",
        "aria-labelledby=\"profile-modal-title\"",
        "aria-describedby=\"profile-modal-title-subtitle\"",
        "class=\"it-modal-title-group\"",
        "class=\"it-modal-eyebrow\"",
        "class=\"it-modal-subtitle\"",
        "id=\"profile-modal-title-subtitle\"",
        "class=\"it-modal is-lg\"",
        "class=\"it-modal is-md\"",
        "class=\"it-modal is-sm it-confirm-modal\"",
        "class=\"it-modal is-sm it-confirm-modal is-danger\"",
        "class=\"it-confirm-actions\"",
        "class=\"it-inline-confirm\" role=\"group\" aria-label=\"Reset cache\"",
        "class=\"it-inline-confirm is-armed\" role=\"group\" aria-label=\"Purge history\"",
        "class=\"it-inline-confirm-prompt\" role=\"status\" aria-live=\"polite\"",
        "Purge history?",
        "Delete item?",
        "class=\"it-inline-confirm-actions\"",
        "class=\"it-inline-confirm is-disabled\" role=\"group\" aria-label=\"Disabled action\"",
    ] {
        assert!(html.contains(marker), "missing expected marker: {marker}");
    }
    assert!(!html.contains("Hidden Confirm"));
    assert!(!html.contains("Delete item??"));
    assert!(!html.contains("backdrop-filter"));

    // Confirm button is disabled in the Danger modal while Cancel stays enabled.
    let danger_start = html.find("it-confirm-modal is-danger").unwrap_or(0);
    let danger_slice = &html[danger_start..];
    let cancel_pos = danger_slice.find(">Cancel<").unwrap_or(usize::MAX);
    let cancel_tag_start = danger_slice[..cancel_pos].rfind("<button").unwrap_or(0);
    assert!(
        !danger_slice[cancel_tag_start..cancel_pos].contains("disabled"),
        "Cancel button must remain enabled when Confirm is disabled"
    );
    let delete_pos = danger_slice.find(">Delete<").unwrap_or(usize::MAX);
    let delete_tag_start = danger_slice[..delete_pos].rfind("<button").unwrap_or(0);
    assert!(
        danger_slice[delete_tag_start..delete_pos].contains("aria-disabled=\"true\""),
        "Confirm button must be disabled when disabled: true"
    );

    assert_wave2b_html_contract(&html);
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

fn assert_no_button_inside_anchor(html: &str) {
    let mut rest = html;
    while let Some(start) = rest.find("<a ") {
        let after = &rest[start..];
        let Some(end) = after.find("</a>") else {
            break;
        };
        assert!(
            !after[..end].contains("<button"),
            "must never nest <button> inside <a>: {}",
            &after[..end]
        );
        rest = &after[end + "</a>".len()..];
    }
}

fn assert_wave2b_html_contract(html: &str) {
    let body = strip_style_blocks(html);
    assert!(!body.contains(" title="), "native title= attribute found");
    assert!(!body.contains("<title"), "native <title> element found");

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
                    "unregistered class '.{tok}' missing from DEFINED_IT_CLASSES"
                );
                let sel = format!(".{tok}");
                assert!(
                    BASE_BUNDLE_CSS.contains(&sel),
                    "class '.{tok}' missing from BASE_BUNDLE_CSS"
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
            "inline style contains forbidden 'px': {}",
            &after[..end]
        );
        srest = &after[end + 1..];
    }

    let mut brest = body.as_str();
    while let Some(pos) = brest.find("<button") {
        let after = &brest[pos..];
        let Some(end) = after.find('>') else {
            break;
        };
        assert!(
            after[..end].contains("type=\"button\""),
            "button missing explicit type=\"button\": {}",
            &after[..=end]
        );
        brest = &after[end + 1..];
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
                "raw #hex color literal found in rendered HTML"
            );
        }
    }
}
