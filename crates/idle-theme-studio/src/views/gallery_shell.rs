//! View 3 specimens for Category A (`App Shell` — all 14 canonical manifest components).

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItAppShell, ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItCard, ItCardVariant,
    ItContextualStrip, ItNavGroup, ItNavItem, ItNavItemContent, ItNavLinkFrame, ItPageHeader,
    ItSettingsLayout, ItSettingsShell, ItSidebar, ItSplitLayout, ItSplitPane, ItStatusFooter,
    ItStripVariant, ItTone, ItToolbar, ItTopBar, it_nav_item_class,
};
use idle_theme_icons::IconId;

use crate::views::gallery::GalleryControls;

/// Category A — App Shell mini-previews covering all 14 canonical App Shell primitives.
#[component]
pub fn AppShellSection(controls: GalleryControls) -> Element {
    rsx! {
        div { class: "studio-stack-md",
            ItCard {
                variant: ItCardVariant::Plain,
                heading: "App Shell".to_string(),
                subtitle: "App shell frame (with smart context-menu guard), topbars, sidebar nav, footer, strips, split pane, settings shell, page header, and toolbar.".to_string(),
                MiniShellPreviewCard { controls }
                StripsAndSettingsCard { controls }
                PageHeaderToolbarCard { controls }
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
    let is_collapsed = *collapsed.read();

    rsx! {
        ItCard { heading: "ItAppShell, ItTopBar, ItSidebar, ItSplitPane & ItStatusFooter".to_string(),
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
                    ItAppShell {
                        class: "studio-mini-app-shell".to_string(),
                        topbar: rsx! {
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
                        },
                        sidebar: rsx! {
                            ItSidebar {
                                collapsed: is_collapsed,
                                aria_label: "Gallery mini navigation".to_string(),
                                on_toggle_collapse: move |_| collapsed.set(!is_collapsed),
                                ItNavGroup { label: "Workspace".to_string(),
                                    ItNavItem {
                                        label: "Overview".to_string(),
                                        icon: IconId::LayoutGrid,
                                        active: nav_now == "overview",
                                        collapsed: is_collapsed,
                                        disabled: controls.disabled,
                                        onclick: move |_| active_nav.set("overview".to_string()),
                                    }
                                    ItNavLinkFrame {
                                        label: "Router Link".to_string(),
                                        collapsed: is_collapsed,
                                        tooltip: "Router-friendly nav link frame".to_string(),
                                        a {
                                            class: "{it_nav_item_class(nav_now == \"router\", controls.disabled, None)}",
                                            href: "#gallery-router-demo",
                                            onclick: move |evt| {
                                                evt.prevent_default();
                                                if !controls.disabled {
                                                    active_nav.set("router".to_string());
                                                }
                                            },
                                            ItNavItemContent {
                                                label: "Router Link".to_string(),
                                                icon: IconId::ExternalLink,
                                                collapsed: is_collapsed,
                                                badge: rsx! { ItBadge { tone: ItTone::Info, "Link" } },
                                            }
                                        }
                                    }
                                }
                                ItNavGroup { label: "System".to_string(), divider: true,
                                    ItNavItem {
                                        label: "Settings".to_string(),
                                        icon: IconId::Settings,
                                        active: nav_now == "settings",
                                        collapsed: is_collapsed,
                                        disabled: controls.disabled,
                                        badge: rsx! { ItBadge { tone: ItTone::Accent, "3" } },
                                        onclick: move |_| active_nav.set("settings".to_string()),
                                    }
                                }
                            }
                        },
                        footer: rsx! {
                            ItStatusFooter {
                                start: rsx! { span { "Ready" } },
                                center: rsx! { span { class: "it-num", "Active: {nav_now}" } },
                                end: rsx! { span { class: "it-num", "100% healthy" } },
                            }
                        },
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

#[component]
fn PageHeaderToolbarCard(controls: GalleryControls) -> Element {
    rsx! {
        ItCard { heading: "ItPageHeader & ItToolbar".to_string(),
            div { class: "studio-stack-md",
                ItPageHeader {
                    eyebrow: "App Chrome".to_string(),
                    title: "Composable Workspace".to_string(),
                    subtitle: "Unified page chrome replacing app-local screen and page headers.".to_string(),
                    badge: rsx! { ItBadge { tone: ItTone::Safe, numeric: true, "RC" } },
                    actions: rsx! {
                        ItButton {
                            variant: ItButtonVariant::Primary,
                            size: controls.btn_size,
                            disabled: controls.disabled,
                            "Primary Action"
                        }
                    },
                }
                ItToolbar {
                    compact: true,
                    start: rsx! { ItBadge { tone: ItTone::Neutral, "Filter Bar" } },
                    end: rsx! {
                        ItButton {
                            variant: ItButtonVariant::Ghost,
                            size: ItButtonSize::Sm,
                            disabled: controls.disabled,
                            "Reset"
                        }
                    },
                    span { class: "it-settings-meta", "Responsive wrapping toolbar with start/end zones." }
                }
            }
        }
    }
}
