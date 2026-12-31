//! Category A — App Shell primitives: layout, topbar, sidebar, footer, strip, split, settings.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::icon::ItIcon;
use crate::util::join_classes;

pub use crate::context_menu_guard::{ItSmartContextMenuGuard, SMART_CONTEXT_MENU_GUARD_JS};
pub use crate::shell_nav::{
    ItNavGroup, ItNavItem, ItNavItemContent, ItNavLinkFrame, ItSidebar, it_nav_item_class,
    nav_item_tooltip_text,
};

/// Layout modes for [`ItTopBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItTopBarLayout {
    /// Default 3-zone flex bar (start / centered / end).
    #[default]
    ThreeZone,
    /// Two-zone flex bar (start / end) with no empty center track.
    TwoZone,
    /// Compact utility chrome bar enforcing compact density height and spacing.
    Compact,
}

impl ItTopBarLayout {
    const fn class_name(self) -> &'static str {
        match self {
            Self::ThreeZone => "",
            Self::TwoZone => "is-two-zone",
            Self::Compact => "is-compact",
        }
    }
}

/// Semantic tone variants for [`ItContextualStrip`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItStripVariant {
    #[default]
    Default,
    Accent,
    Safe,
    Warn,
    Danger,
}

impl ItStripVariant {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Accent => "is-accent",
            Self::Safe => "is-safe",
            Self::Warn => "is-warn",
            Self::Danger => "is-danger",
        }
    }
}

/// Column proportions for [`ItSplitPane`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItSplitLayout {
    #[default]
    MasterDetail,
    Equal,
    AsideRight,
}

impl ItSplitLayout {
    const fn class_name(self) -> &'static str {
        match self {
            Self::MasterDetail => "is-master-detail",
            Self::Equal => "is-equal",
            Self::AsideRight => "is-aside-right",
        }
    }
}

/// Navigation orientation for [`ItSettingsShell`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItSettingsLayout {
    #[default]
    VerticalRail,
    HorizontalTabs,
}

/// Top-level application shell composing topbar, strips, sidebar, pre-main, main, footer, and overlays.
#[component]
pub fn ItAppShell(
    #[props(optional)] topbar: Option<Element>,
    #[props(optional)] strip: Option<Element>,
    #[props(optional)] strips: Option<Element>,
    #[props(optional)] sidebar: Option<Element>,
    #[props(optional)] pre_main: Option<Element>,
    #[props(optional)] footer: Option<Element>,
    #[props(optional)] overlays: Option<Element>,
    #[props(default = "it-main-content".to_string(), into)] main_id: String,
    #[props(default = true)] show_skip_link: bool,
    #[props(default = true)] smart_context_menu_guard: bool,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-app-shell"], class.as_deref());
    let skip_href = format!("#{main_id}");
    rsx! {
        div { class: "{classes}",
            if smart_context_menu_guard {
                ItSmartContextMenuGuard {}
            }
            if show_skip_link {
                a { class: "it-skip-link", href: "{skip_href}", "Skip to main content" }
            }
            if let Some(bar) = topbar {
                {bar}
            }
            if let Some(banner) = strip {
                {banner}
            }
            if let Some(strip_stack) = strips {
                div { class: "it-app-shell-strips",
                    {strip_stack}
                }
            }
            div { class: "it-app-shell-body",
                if let Some(nav) = sidebar {
                    {nav}
                }
                if let Some(pre) = pre_main {
                    div { class: "it-app-shell-content",
                        div { class: "it-app-shell-pre-main",
                            {pre}
                        }
                        main { id: "{main_id}", class: "it-app-shell-main", tabindex: "-1",
                            {children}
                        }
                    }
                } else {
                    main { id: "{main_id}", class: "it-app-shell-main", tabindex: "-1",
                        {children}
                    }
                }
            }
            if let Some(foot) = footer {
                {foot}
            }
            if let Some(overlay_nodes) = overlays {
                div { class: "it-app-shell-overlays",
                    {overlay_nodes}
                }
            }
        }
    }
}

/// Plane 2 chrome header bar with configurable layout modes and optional opaque override.
#[component]
pub fn ItTopBar(
    #[props(default = true)] sticky: bool,
    #[props(default)] compact: bool,
    #[props(default)] layout: ItTopBarLayout,
    #[props(default = true)] glass: bool,
    #[props(default)] wrap: bool,
    #[props(optional)] start: Option<Element>,
    #[props(optional)] center: Option<Element>,
    #[props(optional)] end: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let sticky_cls = if sticky { "is-sticky" } else { "" };
    let opaque_cls = if glass { "" } else { "is-opaque" };
    let wrap_cls = if wrap { "is-wrap" } else { "" };
    let is_compact = compact || matches!(layout, ItTopBarLayout::Compact);
    let classes = join_classes(
        &[
            "it-topbar",
            sticky_cls,
            layout.class_name(),
            opaque_cls,
            wrap_cls,
        ],
        class.as_deref(),
    );
    rsx! {
        header {
            class: "{classes}",
            role: "banner",
            "data-it-density": is_compact.then_some("compact"),
            if matches!(layout, ItTopBarLayout::TwoZone) {
                div { class: "it-topbar-zone",
                    if let Some(node) = start {
                        {node}
                    }
                    {children}
                }
                if let Some(node) = center {
                    div { class: "it-topbar-zone is-center",
                        {node}
                    }
                }
                div { class: "it-topbar-zone is-end",
                    if let Some(node) = end {
                        {node}
                    }
                }
            } else {
                div { class: "it-topbar-zone",
                    if let Some(node) = start {
                        {node}
                    }
                }
                div { class: "it-topbar-zone is-center",
                    if let Some(node) = center {
                        {node}
                    } else {
                        {children}
                    }
                }
                div { class: "it-topbar-zone is-end",
                    if let Some(node) = end {
                        {node}
                    }
                }
            }
        }
    }
}

/// Bottom status bar displaying telemetry items with start/center/end slots.
#[component]
pub fn ItStatusFooter(
    #[props(optional)] start: Option<Element>,
    #[props(optional)] center: Option<Element>,
    #[props(optional)] end: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-footer"], class.as_deref());
    rsx! {
        footer { class: "{classes}", role: "contentinfo",
            div { class: "it-footer-item",
                if let Some(node) = start {
                    {node}
                }
            }
            div { class: "it-footer-item",
                if let Some(node) = center {
                    {node}
                } else {
                    {children}
                }
            }
            div { class: "it-footer-item",
                if let Some(node) = end {
                    {node}
                }
            }
        }
    }
}

/// Full-width contextual strip (pairing, waiting, browse, or active mode banner).
#[component]
pub fn ItContextualStrip(
    #[props(default)] variant: ItStripVariant,
    #[props(optional)] leading_icon: Option<IconId>,
    #[props(default)] live: bool,
    #[props(optional)] actions: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-strip", variant.class_name()], class.as_deref());
    let role = if live { "status" } else { "region" };
    rsx! {
        div {
            class: "{classes}",
            role: "{role}",
            aria_live: live.then_some("polite"),
            div { class: "it-topbar-zone",
                if let Some(icon_id) = leading_icon {
                    ItIcon { id: icon_id, size: IconSize::Sm }
                }
                {children}
            }
            if let Some(action_nodes) = actions {
                div { class: "it-strip-actions",
                    {action_nodes}
                }
            }
        }
    }
}

/// Responsive two-pane layout supporting master-detail, equal, and aside-right proportions.
#[component]
pub fn ItSplitPane(
    #[props(default)] layout: ItSplitLayout,
    primary: Element,
    secondary: Element,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-split-pane", layout.class_name()], class.as_deref());
    rsx! {
        div { class: "{classes}",
            div { {primary} }
            div { {secondary} }
        }
    }
}

/// Two-region settings layout supporting vertical rail or horizontal tab headers.
#[component]
pub fn ItSettingsShell(
    #[props(default)] layout: ItSettingsLayout,
    rail: Element,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let tabs_cls = if matches!(layout, ItSettingsLayout::HorizontalTabs) {
        "is-tabs"
    } else {
        ""
    };
    let orientation = match layout {
        ItSettingsLayout::VerticalRail => "vertical",
        ItSettingsLayout::HorizontalTabs => "horizontal",
    };
    let classes = join_classes(&["it-settings-shell", tabs_cls], class.as_deref());
    rsx! {
        div { class: "{classes}",
            nav {
                class: "it-settings-rail",
                aria_label: "Settings sections",
                "data-it-orientation": "{orientation}",
                {rail}
            }
            div { class: "it-settings-stack",
                {children}
            }
        }
    }
}
