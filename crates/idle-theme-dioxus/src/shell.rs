//! Category A — App Shell primitives: layout, topbar, sidebar, footer, strip, split, settings.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::{ItIconButton, ItIconButtonVariant};
use crate::icon::ItIcon;
use crate::util::{bool_attr, join_classes};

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

/// Top-level application shell composing topbar, optional strip, sidebar, main area, and footer.
#[component]
pub fn ItAppShell(
    #[props(optional)] topbar: Option<Element>,
    #[props(optional)] strip: Option<Element>,
    #[props(optional)] sidebar: Option<Element>,
    #[props(optional)] footer: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-app-shell"], class.as_deref());
    rsx! {
        div { class: "{classes}",
            if let Some(bar) = topbar {
                {bar}
            }
            if let Some(banner) = strip {
                {banner}
            }
            div { class: "it-app-shell-body",
                if let Some(nav) = sidebar {
                    {nav}
                }
                main { class: "it-app-shell-main",
                    {children}
                }
            }
            if let Some(foot) = footer {
                {foot}
            }
        }
    }
}

/// Plane 2 chrome header bar with start/center/end zones and optional `Compact` override.
#[component]
pub fn ItTopBar(
    #[props(default = true)] sticky: bool,
    #[props(default)] compact: bool,
    #[props(optional)] start: Option<Element>,
    #[props(optional)] center: Option<Element>,
    #[props(optional)] end: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let sticky_cls = if sticky { "is-sticky" } else { "" };
    let classes = join_classes(&["it-topbar", sticky_cls], class.as_deref());
    rsx! {
        header {
            class: "{classes}",
            role: "banner",
            "data-it-density": compact.then_some("compact"),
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

/// Collapsible Plane 2 navigation sidebar rail.
#[component]
pub fn ItSidebar(
    #[props(default)] collapsed: bool,
    #[props(default = "Primary".to_string(), into)] aria_label: String,
    #[props(optional)] on_toggle_collapse: Option<EventHandler<()>>,
    #[props(optional)] footer: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let collapsed_cls = if collapsed { "is-collapsed" } else { "" };
    let classes = join_classes(&["it-sidebar", collapsed_cls], class.as_deref());
    rsx! {
        aside { class: "{classes}",
            if let Some(on_toggle) = on_toggle_collapse {
                ItIconButton {
                    icon: IconId::PanelLeft,
                    aria_label: "Toggle sidebar".to_string(),
                    variant: ItIconButtonVariant::Ghost,
                    expanded: Some(!collapsed),
                    onclick: move |_| on_toggle.call(()),
                }
            }
            nav { aria_label: "{aria_label}",
                {children}
            }
            if let Some(foot) = footer {
                div { class: "it-sidebar-footer",
                    {foot}
                }
            }
        }
    }
}

/// Grouped section inside [`ItSidebar`] with optional divider and uppercase label.
#[component]
pub fn ItNavGroup(
    #[props(optional, into)] label: Option<String>,
    #[props(default)] divider: bool,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-nav-group"], class.as_deref());
    rsx! {
        if divider {
            div { class: "it-nav-divider", role: "separator" }
        }
        div { class: "{classes}", role: "group",
            if let Some(text) = label {
                span { class: "it-nav-group-label", "{text}" }
            }
            {children}
        }
    }
}

/// Individual navigation button inside [`ItNavGroup`].
#[component]
pub fn ItNavItem(
    #[props(into)] label: String,
    #[props(optional)] icon: Option<IconId>,
    #[props(default)] active: bool,
    #[props(default)] disabled: bool,
    #[props(default)] collapsed: bool,
    #[props(optional)] badge: Option<Element>,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let active_cls = if active { "is-active" } else { "" };
    let classes = join_classes(&["it-nav-item", active_cls], class.as_deref());
    let text_cls = if collapsed { "it-sr-only" } else { "" };
    rsx! {
        button {
            r#type: "button",
            class: "{classes}",
            aria_current: active.then_some("page"),
            aria_label: collapsed.then_some(label.clone()),
            aria_disabled: disabled.then_some(bool_attr(true)),
            disabled: disabled,
            onclick: move |evt| {
                if let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            if let Some(icon_id) = icon {
                ItIcon { id: icon_id, size: IconSize::Sm }
            }
            span { class: "{text_cls}", "{label}" }
            if !collapsed {
                if let Some(badge_el) = badge {
                    {badge_el}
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
            div {
                class: "it-settings-rail",
                role: "tablist",
                aria_orientation: "{orientation}",
                {rail}
            }
            div { class: "it-settings-stack",
                {children}
            }
        }
    }
}
