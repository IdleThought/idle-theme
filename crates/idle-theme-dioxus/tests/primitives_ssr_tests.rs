//! Headless `dioxus-ssr` render tests covering all Wave 3 `idle-theme-dioxus` primitives.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use idle_theme_core::{
    AmbientGlowLevel, AppearanceMode, CornerStyle, Density, GlassIntensity, HexColor,
    IDLE_MARKET_DEFAULTS, ThemeConfig, ThemeKind,
};
use idle_theme_css::SeriesNamespace;
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn theme_provider_styles_attributes_and_overrides() {
    #[component]
    fn LabelProbe() -> Element {
        let ctx = use_it_theme();
        let label = ctx.display_name_for("kit-violet-dark", "Royal Violet");
        rsx! { span { class: "it-badge", "{label}" } }
    }

    fn default_app() -> Element {
        let mut cfg = ThemeConfig::default_for(IDLE_MARKET_DEFAULTS);
        cfg.appearance = AppearanceMode::Light;
        cfg.glass = GlassIntensity::Liquid;
        cfg.glow = AmbientGlowLevel::Vivid;
        cfg.corners = CornerStyle::Soft;
        cfg.density = Density::Compact;
        let mut overrides = BTreeMap::new();
        overrides.insert(
            "kit-violet-dark".to_string(),
            "KIT Violet (31d Compliance)".to_string(),
        );
        rsx! {
            ItThemeProvider {
                config: cfg,
                defaults: IDLE_MARKET_DEFAULTS,
                series_namespace: SeriesNamespace::Market,
                theme_label_overrides: overrides,
                reduced_motion: true,
                reduced_transparency: true,
                debug_spacing: true,
                LabelProbe {}
            }
        }
    }

    let html = render_ssr(default_app);
    let tokens_pos = html.find("id=\"it-tokens\"").unwrap_or(usize::MAX);
    let theme_vars_pos = html.find("id=\"it-theme-vars\"").unwrap_or(0);
    assert!(tokens_pos < theme_vars_pos);
    assert!(html.contains("class=\"it-tooltip-layer\""));
    assert!(html.contains("id=\"it-theme-vars\""));
    assert!(html.contains("id=\"it-tokens\""));
    assert!(html.contains("id=\"it-components\""));
    assert!(html.contains("id=\"it-settings-panel\""));
    assert_eq!(
        html.contains("id=\"it-legacy-aliases\""),
        cfg!(feature = "legacy-aliases")
    );
    assert!(html.contains("data-it-theme=\"idle-daylight\""));
    assert!(html.contains("data-it-kind=\"light\""));
    assert!(html.contains("data-it-glass=\"liquid\""));
    assert!(html.contains("data-it-glow=\"vivid\""));
    assert!(html.contains("data-it-corners=\"soft\""));
    assert!(html.contains("data-it-density=\"compact\""));
    assert!(html.contains("data-it-reduced-motion=\"true\""));
    assert!(html.contains("data-it-reduced-transparency=\"true\""));
    assert!(html.contains("data-it-debug-spacing=\"true\""));
    assert!(html.contains("--series-price:"));
    assert!(html.contains("KIT Violet (31d Compliance)"));

    fn no_base_no_legacy() -> Element {
        rsx! {
            ItThemeProvider {
                inject_base_css: false,
                legacy_aliases: false,
                series_namespace: SeriesNamespace::Telemetry,
                div { "content" }
            }
        }
    }
    let slim = render_ssr(no_base_no_legacy);
    assert!(slim.contains("id=\"it-theme-vars\""));
    assert!(slim.contains("--series-cpu:"));
    assert!(!slim.contains("id=\"it-tokens\""));
    assert!(!slim.contains("id=\"it-components\""));
    assert!(!slim.contains("id=\"it-settings-panel\""));
    assert!(!slim.contains("id=\"it-legacy-aliases\""));

    fn with_legacy() -> Element {
        rsx! {
            ItThemeProvider {
                legacy_aliases: true,
                div { "legacy" }
            }
        }
    }
    let legacy = render_ssr(with_legacy);
    assert!(legacy.contains("id=\"it-legacy-aliases\""));
    assert!(legacy.contains("--shadow-md: var(--it-shadow-popover);"));
    assert!(!legacy.contains("--status-cliff"));
}

#[test]
fn density_zone_nested_overrides() {
    fn app() -> Element {
        rsx! {
            ItThemeProvider {
                ItDensityZone { density: Density::Compact,
                    span { "compact-area" }
                    ItDensityZone { density: Density::Comfortable,
                        span { "comfortable-inner" }
                    }
                }
            }
        }
    }

    let html = render_ssr(app);
    let root_pos = html
        .find("data-it-density=\"comfortable\"")
        .unwrap_or(usize::MAX);
    let compact_pos = html
        .find("class=\"it-density-zone\" data-it-density=\"compact\"")
        .unwrap_or(usize::MAX);
    let inner_pos = html
        .rfind("class=\"it-density-zone\" data-it-density=\"comfortable\"")
        .unwrap_or(0);
    assert!(root_pos < compact_pos);
    assert!(compact_pos < inner_pos);
}

#[test]
fn icon_decorative_and_labeled_modes() {
    fn app() -> Element {
        rsx! {
            div {
                ItIcon { id: IconId::Settings, size: IconSize::Xs }
                ItIcon { id: IconId::AlertTriangle, size: IconSize::Sm, aria_label: "Warning status" }
                ItIcon { id: IconId::Play, size: IconSize::Md, aria_label: "   " }
                ItIcon { id: IconId::Info, size: IconSize::Lg, aria_label: "Details" }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("data-it-icon=\"settings\""));
    assert!(html.contains("width=\"14\" height=\"14\""));
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(html.contains("focusable=\"false\""));
    assert!(html.contains("role=\"img\""));
    assert!(html.contains("aria-label=\"Warning status\""));
    assert!(html.contains("aria-label=\"Details\""));
    assert!(html.contains("width=\"24\" height=\"24\""));
    assert!(html.contains("fill=\"currentColor\""));
    assert!(!html.contains("<title"));
    assert!(!html.contains("title="));
    assert!(!html.contains("dangerous_inner_html"));
}

#[test]
fn app_shell_components_render_with_aria() {
    fn app() -> Element {
        rsx! {
            ItAppShell {
                topbar: rsx! {
                    ItTopBar {
                        sticky: true,
                        compact: true,
                        start: rsx! { span { "Brand" } },
                        center: rsx! { span { "Center" } },
                        end: rsx! { span { "End" } },
                    }
                },
                strip: rsx! {
                    ItContextualStrip {
                        variant: ItStripVariant::Warn,
                        leading_icon: IconId::AlertTriangle,
                        live: true,
                        actions: rsx! { ItButton { size: ItButtonSize::Sm, "Fix" } },
                        "Pairing active"
                    }
                },
                sidebar: rsx! {
                    ItSidebar {
                        collapsed: true,
                        on_toggle_collapse: move |_| {},
                        footer: rsx! { span { "v0.1" } },
                        ItNavGroup { label: "Main", divider: true,
                            ItNavItem { label: "Overview", icon: IconId::LayoutGrid, active: true, collapsed: true }
                            ItNavItem { label: "Disabled", icon: IconId::Lock, disabled: true }
                        }
                    }
                },
                footer: rsx! {
                    ItStatusFooter {
                        start: rsx! { span { "Connected" } },
                        center: rsx! { span { "Idle" } },
                        end: rsx! { span { class: "it-num", "12ms" } },
                    }
                },
                ItSplitPane {
                    layout: ItSplitLayout::AsideRight,
                    primary: rsx! { div { "Primary" } },
                    secondary: rsx! { div { "Aside" } },
                }
                ItSettingsShell {
                    layout: ItSettingsLayout::VerticalRail,
                    rail: rsx! { span { "Rail" } },
                    div { "Settings body" }
                }
                ItSettingsShell {
                    layout: ItSettingsLayout::HorizontalTabs,
                    rail: rsx! { span { "Tabs" } },
                    div { "Tabbed body" }
                }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("class=\"it-app-shell\""));
    assert!(html.contains("class=\"it-topbar is-sticky\""));
    assert!(html.contains("role=\"banner\""));
    assert!(html.contains("data-it-density=\"compact\""));
    assert!(html.contains("class=\"it-sidebar is-collapsed\""));
    assert!(html.contains("aria-label=\"Toggle sidebar\""));
    assert!(html.contains("aria-expanded=\"false\""));
    assert!(html.contains("aria-current=\"page\""));
    assert!(html.contains("class=\"it-sr-only\""));
    assert!(html.contains("role=\"contentinfo\""));
    assert!(html.contains("class=\"it-strip is-warn\""));
    assert!(html.contains("role=\"status\""));
    assert!(html.contains("class=\"it-split-pane is-aside-right\""));
    assert!(html.contains("class=\"it-settings-shell\""));
    assert!(html.contains("class=\"it-settings-shell is-tabs\""));
    assert!(html.contains("data-it-orientation=\"vertical\""));
    assert!(html.contains("data-it-orientation=\"horizontal\""));
}

#[test]
fn container_components_render_variants() {
    fn app() -> Element {
        let tabs = vec![
            ItTabItem {
                id: "a".to_string(),
                label: "Overview".to_string(),
                icon: Some(IconId::LayoutGrid),
                count: Some(3),
                disabled: false,
            },
            ItTabItem {
                id: "b".to_string(),
                label: "Locked".to_string(),
                icon: None,
                count: None,
                disabled: true,
            },
        ];
        rsx! {
            div {
                ItCard {
                    variant: ItCardVariant::Hero,
                    heading: "Hero Card",
                    interactive: true,
                    dragging: true,
                    actions: rsx! { ItButton { size: ItButtonSize::Sm, "Act" } },
                    footer: rsx! { span { "Footer" } },
                    "Body"
                }
                ItCard { variant: ItCardVariant::Elevated, "Elev" }
                ItCard { variant: ItCardVariant::Dashed, "Dash" }
                ItCard { variant: ItCardVariant::Accent, "Acc" }
                ItPanel { heading: "Section", description: "Desc", "Content" }
                ItKpiTile {
                    label: "Latency",
                    value: "14.2ms",
                    delta: "-2.1ms",
                    variant: ItKpiVariant::Safe,
                    info_tip: "Round-trip time",
                }
                ItDisclosure { summary: "More details", open: true, variant: ItDisclosureVariant::Card,
                    "Hidden body"
                }
                ItTabBar { items: tabs.clone(), active_id: "a", variant: ItTabVariant::Underline }
                ItTabBar { items: tabs.clone(), active_id: "a", variant: ItTabVariant::Pill }
                ItTabBar { items: tabs, active_id: "a", variant: ItTabVariant::Rail }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("it-card is-hero is-interactive is-dragging"));
    assert!(html.contains("tabindex=\"0\""));
    assert!(html.contains("it-card is-elevated"));
    assert!(html.contains("it-card is-dashed"));
    assert!(html.contains("it-card is-accent"));
    assert!(html.contains("class=\"it-panel\""));
    assert!(html.contains("class=\"it-kpi is-safe\""));
    assert!(html.contains("it-kpi-value it-num"));
    assert!(html.contains("class=\"it-infotip-btn\""));
    assert!(html.contains("class=\"it-disclosure is-card\""));
    assert!(html.contains("class=\"it-tabs is-underline\""));
    assert!(html.contains("class=\"it-tabs is-pill\""));
    assert!(html.contains("class=\"it-tabs is-rail\""));
    assert!(html.contains("aria-selected=\"true\""));
    assert!(html.contains("aria-selected=\"false\""));
}

#[test]
fn action_and_input_controls_render_states() {
    fn app() -> Element {
        let segs = vec![
            ItSegmentedOption {
                value: "dark".to_string(),
                label: "Dark".to_string(),
                icon: Some(IconId::Moon),
                disabled: false,
            },
            ItSegmentedOption {
                value: "light".to_string(),
                label: "Light".to_string(),
                icon: Some(IconId::Sun),
                disabled: true,
            },
        ];
        let opts = vec![
            ItSelectOption {
                value: "a".to_string(),
                label: "Alpha".to_string(),
                disabled: false,
            },
            ItSelectOption {
                value: "b".to_string(),
                label: "Beta".to_string(),
                disabled: true,
            },
        ];
        rsx! {
            div {
                ItButtonGroup { aria_label: "Actions",
                    ItButton { variant: ItButtonVariant::Primary, leading_icon: IconId::Save, trailing_icon: IconId::Check, active: true, pressed: Some(true), "Save" }
                    ItButton { variant: ItButtonVariant::Danger, size: ItButtonSize::Sm, loading: true, "Deleting" }
                    ItButton { variant: ItButtonVariant::Warn, button_type: ItButtonType::Submit, "Warn" }
                    ItButton { variant: ItButtonVariant::Safe, disabled: true, "Safe" }
                    ItButton { variant: ItButtonVariant::Ghost, "Ghost" }
                    ItIconButton { icon: IconId::Settings, aria_label: "Settings", variant: ItIconButtonVariant::Ghost, tooltip: "Open settings", tooltip_open: true, tooltip_placement: ItTooltipPlacement::Bottom }
                }
                ItSegmented { options: segs, value: "dark", full_width: true }
                ItSwitch { checked: true, label: "OLED Black", description: "Pure black canvas" }
                ItCheckbox { label: "Indeterminate", indeterminate: true }
                ItCheckbox { label: "Checked", checked: true }
                ItRadioGroup { aria_label: "Profile",
                    ItRadioCard { selected: true, heading: "Standard", description: "Default profile" }
                    ItRadioCard { disabled: true, heading: "Locked", description: "Unavailable" }
                }
                ItInput { id: "email", input_type: ItInputType::Email, value: "bad", error: "Invalid email" }
                ItSearchInput { value: "cpu", on_clear: move |_| {} }
                ItTextarea { id: "notes", value: "hello", rows: 4, error: "Required" }
                ItSelect { id: "mode", options: opts, value: "a", error: "Check value" }
                ItSlider { min: 85.0, max: 135.0, step: 1.0, value: 100.0, unit_label: "%" }
                ItSlideToConfirm { label: "Slide to arm", variant: ItSlideConfirmVariant::Danger, confirmed: false }
                ItSlideToConfirm { label: "Confirmed", confirmed: true }
                ItColorPicker {
                    selected_swatch_id: "cyan-pulse",
                    custom_hex: Some(HexColor::from_hex_u32(0x38bdf8)),
                    kind: ThemeKind::Dark,
                    surface_bg: HexColor::from_hex_u32(0x141a24),
                    compact: true,
                }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("class=\"it-btn is-primary is-active\""));
    assert!(html.contains("aria-pressed=\"true\""));
    assert!(html.contains("class=\"it-btn is-danger is-sm is-loading\""));
    assert!(html.contains("aria-busy=\"true\""));
    assert!(html.contains("class=\"it-spinner is-sm\""));
    assert!(html.contains("type=\"submit\""));
    assert!(html.contains("aria-label=\"Settings\""));
    assert!(html.contains("class=\"it-tooltip\""));
    assert!(html.contains("class=\"it-segmented is-full\""));
    assert!(html.contains("role=\"switch\""));
    assert!(html.contains("aria-checked=\"mixed\""));
    assert!(html.contains("it-radio-card is-selected"));
    assert!(html.contains("it-radio-card is-locked"));
    assert!(html.contains("aria-invalid=\"true\""));
    assert!(html.contains("aria-describedby=\"email-error\""));
    assert!(html.contains("aria-label=\"Clear search\""));
    assert!(html.contains("it-select-chevron"));
    assert!(html.contains("data-it-icon=\"chevron-down\""));
    assert!(html.contains("aria-valuenow=\"100\""));
    assert!(html.contains("it-slide-confirm is-danger"));
    assert!(html.contains("it-slide-confirm is-confirmed"));
    assert!(html.contains("data-it-swatch=\"mint-frost\""));
    assert!(html.contains("data-it-swatch=\"lime-spark\""));
    assert!(html.contains("Surface vs Accent"));
    assert!(html.contains("Ink vs Accent"));
}

#[test]
fn data_media_and_feedback_overlays_render_states() {
    fn app() -> Element {
        let cols = vec![
            ItTableColumn {
                key: "name".to_string(),
                label: "Name".to_string(),
                sortable: true,
                numeric: false,
            },
            ItTableColumn {
                key: "val".to_string(),
                label: "Value".to_string(),
                sortable: true,
                numeric: true,
            },
        ];
        let rows = vec![
            ItTableRow {
                id: "p1".to_string(),
                cells: vec!["Parent".to_string(), "12.5".to_string()],
                is_child: false,
                expandable: true,
                expanded: true,
            },
            ItTableRow {
                id: "c1".to_string(),
                cells: vec!["Child".to_string(), "4.2".to_string()],
                is_child: true,
                expandable: false,
                expanded: false,
            },
        ];
        let kv = vec![ItKeyValueItem {
            key: "FPS".to_string(),
            value: "60".to_string(),
            numeric: true,
        }];
        let legend = vec![ItChartLegendItem {
            label: "CPU".to_string(),
            series_slot: 1,
        }];
        let logs = vec![ItLogEntry {
            timestamp: "12:00:01".to_string(),
            severity: ItTone::Danger,
            source: "core".to_string(),
            message: "Fault".to_string(),
        }];
        let segs = vec![
            ItProgressSegment {
                pct: 30.0,
                tone: ItTone::Safe,
            },
            ItProgressSegment {
                pct: 20.0,
                tone: ItTone::Warn,
            },
        ];

        rsx! {
            div {
                ItDataTable { columns: cols, rows: rows, sort_key: "name", sort_dir: ItSortDirection::Ascending, sticky_header: true }
                ItList {
                    ItListRow { primary: "Row 1", secondary: "Detail", interactive: true, active: true, meta: rsx! { ItBadge { tone: ItTone::Safe, leading_dot: true, uppercase: true, pulse: true, live: true, "OK" } } }
                }
                ItStatusDot { tone: ItTone::Warn, aria_label: "Pending" }
                ItProgressBar { value_pct: 140.0, size: ItProgressSize::Sm, tone: ItTone::Accent, aria_label: "Single" }
                ItProgressBar { segments: segs, size: ItProgressSize::Lg, aria_label: "Multi" }
                ItKeyValueStrip { items: kv }
                ItChartFrame { heading: "Load", legend: legend, yaxis_label: "100%", hover_readout: "42%", div { "chart" } }
                ItMediaFrame { heading: "Viewport", status: rsx! { ItBadge { tone: ItTone::Info, "LIVE" } }, div { "frame" } }
                ItLogConsole { entries: logs, live: true, toolbar: rsx! { span { "Filter" } } }
                ItModal { open: false, heading: "Hidden Modal", "Nope" }
                ItModal { open: true, heading: "Visible Modal", size: ItModalSize::Lg, on_close: move |_| {}, footer: rsx! { ItButton { "Done" } }, "Modal body" }
                ItDrawer { open: true, heading: "Push Drawer", mode: ItDrawerMode::Push, side: ItDrawerSide::Right, "Push body" }
                ItDrawer { open: true, heading: "Overlay Drawer", mode: ItDrawerMode::Overlay, side: ItDrawerSide::Left, on_close: move |_| {}, "Overlay body" }
                ItTooltip { content: "Help text", open: true, placement: ItTooltipPlacement::Right, span { "Target" } }
                ItInfoTip { content: "Info text", open: true, placement: ItTooltipPlacement::Bottom }
                ItPopover { open: true, trigger: rsx! { ItButton { "Open" } }, "Popover body" }
                ItToastStack {
                    ItToast { tone: ItAlertTone::Danger, heading: "Failed", body: "Retry later", progress_pct: 65.0, on_dismiss: move |_| {} }
                    ItToast { tone: ItAlertTone::Info, heading: "Saved" }
                }
                ItBanner { tone: ItAlertTone::Warn, heading: "Notice", on_dismiss: move |_| {}, "Check contrast" }
                ItEmptyState { icon: IconId::Search, heading: "No results", description: "Try again" }
                ItErrorState { heading: "Load failed", description: "Offline", on_retry: move |_| {} }
                ItSpinner { size: ItSpinnerSize::Lg, aria_label: "Syncing" }
                ItSkeleton { shape: ItSkeletonShape::Title, width_pct: 75.0 }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("aria-sort=\"ascending\""));
    assert!(html.contains("aria-sort=\"none\""));
    assert!(html.contains("class=\"it-tr-child\""));
    assert!(html.contains("aria-expanded=\"true\""));
    assert!(html.contains("class=\"it-table is-sticky-head\""));
    assert!(html.contains("class=\"it-list-row is-interactive is-active\""));
    assert!(html.contains("class=\"it-badge is-safe is-uppercase is-pulse\""));
    assert!(html.contains("<span class=\"it-badge-text\">OK</span>"));
    assert!(
        html.contains(
            "class=\"it-badge is-info\"><span class=\"it-badge-text\">LIVE</span></span>"
        )
    );
    assert!(html.contains("aria-label=\"Pending\""));
    assert!(html.contains("aria-valuenow=\"100\""));
    assert!(html.contains("style=\"width: 30%;\""));
    assert!(html.contains("class=\"it-kv-strip\""));
    assert!(html.contains("data-it-chart=\"true\""));
    assert!(html.contains("data-it-series=\"1\""));
    assert!(html.contains("data-it-glass=\"crisp\""));
    assert!(html.contains("role=\"log\""));
    assert!(!html.contains("Hidden Modal"));
    assert!(html.contains("Visible Modal"));
    assert!(html.contains("class=\"it-modal is-lg\""));
    assert!(html.contains("aria-modal=\"true\""));
    assert!(html.contains("class=\"it-drawer is-push\""));
    assert!(html.contains("class=\"it-drawer is-overlay is-left\""));
    assert!(html.contains("role=\"complementary\""));
    assert!(html.contains("class=\"it-infotip-popover\""));
    assert!(html.contains("class=\"it-popover\""));
    assert!(html.contains("class=\"it-toast-stack\""));
    assert!(html.contains("class=\"it-toast is-danger\""));
    assert!(html.contains("class=\"it-banner is-warn\""));
    assert!(html.contains("class=\"it-empty\""));
    assert!(html.contains("class=\"it-error-state\""));
    assert!(html.contains("class=\"it-spinner is-lg\""));
    assert!(html.contains("class=\"it-skeleton is-title\""));
    assert!(html.contains("style=\"width: 75%;\""));
}
