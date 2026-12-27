//! View 3 specimens for Categories A (`App Shell`) and B (`Containers`).

use dioxus::prelude::*;
use idle_theme_css::DEFINED_IT_VARS;
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItCard, ItCardVariant, ItContextualStrip,
    ItDisclosure, ItDisclosureVariant, ItKpiTile, ItKpiVariant, ItNavGroup, ItNavItem, ItPanel,
    ItSettingsLayout, ItSettingsShell, ItSidebar, ItSplitLayout, ItSplitPane, ItStatusFooter,
    ItStripVariant, ItTabBar, ItTabItem, ItTabVariant, ItTone, ItTopBar,
};
use idle_theme_icons::IconId;

use crate::views::gallery::GalleryControls;

/// Category A — App Shell mini-previews (topbars, sidebar, footer, strips, split, settings shell).
#[component]
pub fn AppShellSection(controls: GalleryControls) -> Element {
    rsx! {
        div { class: "studio-stack-md",
            ItPanel {
                heading: "App Shell".to_string(),
                description: "Topbar sticky/compact modes, collapsible sidebar navigation, status footer, contextual strips, split pane, and settings shell.".to_string(),
                MiniShellPreviewCard { controls }
                StripsAndSettingsCard { controls }
            }
        }
    }
}

#[component]
fn MiniShellPreviewCard(controls: GalleryControls) -> Element {
    let mut collapsed = use_signal(|| false);
    let mut active_nav = use_signal(|| "overview".to_string());
    let (lead, trail) = controls.icon_slot.slots_for(IconId::Plus);
    let nav_now = active_nav.read().clone();

    rsx! {
        ItCard { heading: "ItTopBar, ItSidebar, ItSplitPane & ItStatusFooter".to_string(),
            div { class: "studio-stack-sm",
                div { class: "studio-sticky-preview",
                    ItTopBar {
                        sticky: true,
                        start: rsx! {
                            ItBadge { tone: ItTone::Accent, "Sticky TopBar" }
                        },
                        end: rsx! {
                            ItButton {
                                variant: ItButtonVariant::Primary,
                                size: controls.btn_size,
                                leading_icon: lead,
                                trailing_icon: trail,
                                loading: controls.loading,
                                disabled: controls.disabled,
                                "Action"
                            }
                        },
                    }
                    div { class: "studio-sticky-filler",
                        span { class: "it-settings-meta", "Scroll container verifying sticky Plane 2 header behavior." }
                        span { class: "it-settings-meta", "TopBar uses zero nested blur inside cards below it." }
                        span { class: "it-settings-meta", "Use the Inspect Spacing toggle to outline hit targets." }
                    }
                }
                div { class: "studio-shell-preview",
                    ItTopBar {
                        sticky: false,
                        compact: true,
                        start: rsx! {
                            ItBadge { tone: ItTone::Safe, leading_dot: true, "Compact TopBar (44px)" }
                        },
                        end: rsx! {
                            span { class: "studio-mono", "data-it-density=compact" }
                        },
                    }
                    div { class: "studio-shell-preview-body",
                        ItSidebar {
                            collapsed: *collapsed.read(),
                            aria_label: "Gallery mini navigation".to_string(),
                            on_toggle_collapse: move |_| {
                                let next = !*collapsed.read();
                                collapsed.set(next);
                            },
                            ItNavGroup { label: "Workspace".to_string(),
                                ItNavItem {
                                    label: "Overview".to_string(),
                                    icon: IconId::LayoutGrid,
                                    active: nav_now == "overview",
                                    collapsed: *collapsed.read(),
                                    disabled: controls.disabled,
                                    onclick: move |_| active_nav.set("overview".to_string()),
                                }
                                ItNavItem {
                                    label: "Activity".to_string(),
                                    icon: IconId::Activity,
                                    active: nav_now == "activity",
                                    collapsed: *collapsed.read(),
                                    disabled: controls.disabled,
                                    badge: rsx! { ItBadge { tone: ItTone::Accent, "3" } },
                                    onclick: move |_| active_nav.set("activity".to_string()),
                                }
                            }
                            ItNavGroup { label: "System".to_string(), divider: true,
                                ItNavItem {
                                    label: "Settings".to_string(),
                                    icon: IconId::Settings,
                                    active: nav_now == "settings",
                                    collapsed: *collapsed.read(),
                                    disabled: controls.disabled,
                                    onclick: move |_| active_nav.set("settings".to_string()),
                                }
                            }
                        }
                        div { class: "studio-shell-preview-main",
                            ItSplitPane {
                                layout: ItSplitLayout::MasterDetail,
                                primary: rsx! {
                                    ItCard { heading: "Master".to_string(),
                                        span { class: "it-settings-meta", "Selected nav: {nav_now}" }
                                    }
                                },
                                secondary: rsx! {
                                    ItCard { variant: ItCardVariant::Elevated, heading: "Detail".to_string(),
                                        span { class: "it-settings-meta", "ItSplitPane adapts cleanly to narrower containers." }
                                    }
                                },
                            }
                        }
                    }
                    ItStatusFooter {
                        start: rsx! { span { "Ready" } },
                        center: rsx! { span { class: "it-num", "Active: {nav_now}" } },
                        end: rsx! { span { class: "it-num", "100% healthy" } },
                    }
                }
            }
        }
    }
}

#[component]
fn StripsAndSettingsCard(controls: GalleryControls) -> Element {
    let mut horizontal = use_signal(|| false);
    let layout = if *horizontal.read() {
        ItSettingsLayout::HorizontalTabs
    } else {
        ItSettingsLayout::VerticalRail
    };
    let strips = [
        (
            ItStripVariant::Default,
            IconId::Info,
            "Default contextual strip",
            false,
        ),
        (
            ItStripVariant::Accent,
            IconId::Layers,
            "Accent mode active",
            false,
        ),
        (
            ItStripVariant::Safe,
            IconId::Check,
            "All peers synchronized",
            true,
        ),
        (
            ItStripVariant::Warn,
            IconId::AlertTriangle,
            "High latency detected",
            false,
        ),
        (
            ItStripVariant::Danger,
            IconId::AlertCircle,
            "Connection interrupted",
            false,
        ),
    ];

    rsx! {
        div { class: "studio-gallery-grid-wide",
            ItCard { heading: "ItContextualStrip (5 Variants)".to_string(),
                div { class: "studio-stack-sm",
                    for (variant, icon, text, live) in strips {
                        ItContextualStrip {
                            key: "{text}",
                            variant,
                            leading_icon: icon,
                            live,
                            actions: rsx! {
                                ItButton {
                                    variant: ItButtonVariant::Ghost,
                                    size: ItButtonSize::Sm,
                                    disabled: controls.disabled,
                                    "Inspect"
                                }
                            },
                            span { "{text}" }
                        }
                    }
                }
            }
            ItCard {
                heading: "ItSettingsShell".to_string(),
                actions: rsx! {
                    ItButton {
                        variant: ItButtonVariant::Default,
                        size: ItButtonSize::Sm,
                        disabled: controls.disabled,
                        onclick: move |_| {
                            let next = !*horizontal.read();
                            horizontal.set(next);
                        },
                        if *horizontal.read() { "Use Rail" } else { "Use Tabs" }
                    }
                },
                ItSettingsShell {
                    layout,
                    rail: rsx! {
                        ItBadge { tone: ItTone::Accent, "Appearance" }
                        ItBadge { tone: ItTone::Neutral, "Shortcuts" }
                    },
                    ItCard { variant: ItCardVariant::Dashed,
                        span { class: "it-settings-meta", "Settings content region stacked beside rail or beneath tabs." }
                    }
                }
            }
        }
    }
}

/// Category B — Containers (5 cards, panel, 5 KPI tiles, 3 disclosures, 3 tab styles).
#[component]
pub fn ContainersSection(controls: GalleryControls) -> Element {
    let cards = [
        (ItCardVariant::Default, "Default Card", false),
        (ItCardVariant::Elevated, "Elevated Card", false),
        (ItCardVariant::Hero, "Hero Card", false),
        (ItCardVariant::Dashed, "Dashed Card", false),
        (ItCardVariant::Accent, "Accent Card (Interactive)", true),
    ];

    rsx! {
        div { class: "studio-stack-md",
            ItPanel {
                heading: "Containers".to_string(),
                description: "All 5 ItCard variants, nested ItPanel, 5 ItKpiTile tones, 3 ItDisclosure styles, and all 3 ItTabBar variants.".to_string(),
                actions: rsx! {
                    ItButton {
                        variant: ItButtonVariant::Ghost,
                        size: controls.btn_size,
                        disabled: controls.disabled,
                        loading: controls.loading,
                        "Panel Action"
                    }
                },
                div { class: "studio-gallery-grid",
                    for (variant, title, interactive) in cards {
                        ItCard {
                            key: "{title}",
                            variant,
                            heading: title.to_string(),
                            interactive,
                            footer: if matches!(variant, ItCardVariant::Hero) {
                                Some(rsx! { ItBadge { tone: ItTone::Accent, "Plane 1 (0px blur)" } })
                            } else {
                                None
                            },
                            span { class: "it-settings-meta", "Zero backdrop-filter inside data containers." }
                        }
                    }
                }
                KpiAndDisclosureGrid {}
                TabBarVariantsCard { controls }
            }
        }
    }
}

#[component]
fn KpiAndDisclosureGrid() -> Element {
    let kpis = [
        (ItKpiVariant::Default, "Active Themes", "16", "+2 built-in"),
        (
            ItKpiVariant::Bordered,
            "Token Vars",
            &DEFINED_IT_VARS.len().to_string(),
            "Sorted catalog",
        ),
        (ItKpiVariant::Safe, "WCAG Min", "7.42:1", "AAA pass"),
        (ItKpiVariant::Warn, "Pending Sync", "3", "Retry queued"),
        (ItKpiVariant::Danger, "Failed Audits", "0", "Clean gate"),
    ];

    rsx! {
        div { class: "studio-stack-md",
            div { class: "studio-kpi-grid",
                for (variant, label, value, delta) in kpis {
                    ItKpiTile {
                        key: "{label}",
                        label: label.to_string(),
                        value: value.to_string(),
                        delta: delta.to_string(),
                        variant,
                        info_tip: format!("Specimen KPI metric for {label}."),
                    }
                }
            }
            div { class: "studio-gallery-grid",
                ItDisclosure {
                    summary: "Subtle Disclosure (open)".to_string(),
                    open: true,
                    variant: ItDisclosureVariant::Subtle,
                    span { class: "it-settings-meta", "Native details/summary disclosure with tokenized chevron." }
                }
                ItDisclosure {
                    summary: "Card Disclosure".to_string(),
                    variant: ItDisclosureVariant::Card,
                    span { class: "it-settings-meta", "Framed surface disclosure variant." }
                }
                ItDisclosure {
                    summary: "Inline Row Disclosure".to_string(),
                    variant: ItDisclosureVariant::InlineRow,
                    span { class: "it-settings-meta", "Bottom-bordered compact disclosure row." }
                }
            }
        }
    }
}

#[component]
fn TabBarVariantsCard(controls: GalleryControls) -> Element {
    let mut active_tab = use_signal(|| "overview".to_string());
    let tab_now = active_tab.read().clone();
    let items = vec![
        ItTabItem {
            id: "overview".to_string(),
            label: "Overview".to_string(),
            icon: Some(IconId::LayoutGrid),
            count: None,
            disabled: controls.disabled,
        },
        ItTabItem {
            id: "metrics".to_string(),
            label: "Metrics".to_string(),
            icon: Some(IconId::BarChart),
            count: Some(12),
            disabled: controls.disabled,
        },
        ItTabItem {
            id: "logs".to_string(),
            label: "Logs".to_string(),
            icon: Some(IconId::ScrollText),
            count: Some(4),
            disabled: controls.disabled,
        },
    ];

    rsx! {
        ItCard { heading: "ItTabBar (Underline, Pill & Rail)".to_string(),
            div { class: "studio-gallery-grid",
                div { class: "studio-stack-sm",
                    span { class: "studio-popover-title", "Underline" }
                    ItTabBar {
                        items: items.clone(),
                        active_id: tab_now.clone(),
                        variant: ItTabVariant::Underline,
                        aria_label: "Underline tabs demo".to_string(),
                        on_select: move |id| active_tab.set(id),
                    }
                }
                div { class: "studio-stack-sm",
                    span { class: "studio-popover-title", "Pill" }
                    ItTabBar {
                        items: items.clone(),
                        active_id: tab_now.clone(),
                        variant: ItTabVariant::Pill,
                        aria_label: "Pill tabs demo".to_string(),
                        on_select: move |id| active_tab.set(id),
                    }
                }
                div { class: "studio-stack-sm",
                    span { class: "studio-popover-title", "Rail" }
                    ItTabBar {
                        items,
                        active_id: tab_now,
                        variant: ItTabVariant::Rail,
                        aria_label: "Rail tabs demo".to_string(),
                        on_select: move |id| active_tab.set(id),
                    }
                }
            }
        }
    }
}
