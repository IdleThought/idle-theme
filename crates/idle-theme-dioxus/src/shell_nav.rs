//! Sidebar rail, navigation groups, router-link-friendly frames, and `ItNavItem`.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::{ItIconButton, ItIconButtonVariant};
use crate::icon::ItIcon;
use crate::overlays::{ItTooltip, ItTooltipPlacement};
use crate::util::{bool_attr, join_classes};

/// Returns the canonical `.it-nav-item` class list for custom router `<Link>` wrappers.
#[must_use]
pub fn it_nav_item_class(active: bool, disabled: bool, extra: Option<&str>) -> String {
    join_classes(
        &[
            "it-nav-item",
            if active { "is-active" } else { "" },
            if disabled { "is-disabled" } else { "" },
        ],
        extra,
    )
}

/// Resolves the tooltip text for a nav item: explicit non-blank override, or `label` when collapsed.
#[must_use]
pub fn nav_item_tooltip_text(
    label: &str,
    collapsed: bool,
    tooltip: Option<&str>,
) -> Option<String> {
    if let Some(trimmed) = tooltip.map(str::trim).filter(|s| !s.is_empty()) {
        return Some(trimmed.to_string());
    }
    collapsed.then(|| label.to_string())
}

/// Collapsible Plane 2 navigation sidebar rail with optional header slot and toggle control.
#[component]
pub fn ItSidebar(
    #[props(default)] collapsed: bool,
    #[props(default)] wide: bool,
    #[props(default = true)] show_collapse_toggle: bool,
    #[props(default = "Primary".to_string(), into)] aria_label: String,
    #[props(optional)] on_toggle_collapse: Option<EventHandler<()>>,
    #[props(optional)] header: Option<Element>,
    #[props(optional)] footer: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let collapsed_cls = if collapsed { "is-collapsed" } else { "" };
    let wide_cls = if wide && !collapsed { "is-wide" } else { "" };
    let classes = join_classes(&["it-sidebar", collapsed_cls, wide_cls], class.as_deref());
    let toggle_btn = show_collapse_toggle.then_some(on_toggle_collapse).flatten();

    rsx! {
        aside { class: "{classes}", aria_label: "Sidebar",
            if let Some(head) = header {
                div { class: "it-sidebar-header",
                    {head}
                    if let Some(on_toggle) = toggle_btn {
                        ItIconButton {
                            icon: IconId::PanelLeft,
                            aria_label: "Toggle sidebar".to_string(),
                            variant: ItIconButtonVariant::Ghost,
                            expanded: Some(!collapsed),
                            onclick: move |_| on_toggle.call(()),
                        }
                    }
                }
            } else if let Some(on_toggle) = toggle_btn {
                ItIconButton {
                    icon: IconId::PanelLeft,
                    aria_label: "Toggle sidebar".to_string(),
                    variant: ItIconButtonVariant::Ghost,
                    expanded: Some(!collapsed),
                    onclick: move |_| on_toggle.call(()),
                }
            }
            nav { id: "it-sidebar-nav", class: "it-sidebar-nav", aria_label: "{aria_label}",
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

/// Shared icon, screen-reader-safe label, and optional badge body for buttons and router links.
#[component]
pub fn ItNavItemContent(
    #[props(into)] label: String,
    #[props(optional)] icon: Option<IconId>,
    #[props(default)] collapsed: bool,
    #[props(optional)] badge: Option<Element>,
) -> Element {
    let text_cls = if collapsed {
        "it-sr-only"
    } else {
        "it-nav-label"
    };
    rsx! {
        if let Some(icon_id) = icon {
            ItIcon { id: icon_id, size: IconSize::Sm }
        }
        span { class: "{text_cls}", "{label}" }
        if !collapsed {
            if let Some(badge_el) = badge {
                span { class: "it-nav-badge",
                    {badge_el}
                }
            }
        }
    }
}

/// Router-link-friendly frame adding a right-placed [`ItTooltip`] when collapsed or overridden.
#[component]
pub fn ItNavLinkFrame(
    #[props(into)] label: String,
    #[props(default)] collapsed: bool,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_open: bool,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    if let Some(tip) = nav_item_tooltip_text(&label, collapsed, tooltip.as_deref()) {
        rsx! {
            ItTooltip {
                content: tip,
                open: tooltip_open,
                placement: ItTooltipPlacement::Right,
                class: class,
                {children}
            }
        }
    } else {
        children
    }
}

/// Individual navigation button inside [`ItNavGroup`] with automatic collapsed tooltips.
#[component]
pub fn ItNavItem(
    #[props(into)] label: String,
    #[props(optional)] icon: Option<IconId>,
    #[props(default)] active: bool,
    #[props(default)] disabled: bool,
    #[props(default)] collapsed: bool,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(optional)] badge: Option<Element>,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let active_cls = if active { "is-active" } else { "" };
    let disabled_cls = if disabled { "is-disabled" } else { "" };
    let classes = join_classes(&["it-nav-item", active_cls, disabled_cls], class.as_deref());
    let btn = rsx! {
        button {
            r#type: "button",
            class: "{classes}",
            aria_current: active.then_some("page"),
            aria_label: collapsed.then_some(label.clone()),
            aria_disabled: disabled.then_some(bool_attr(true)),
            disabled: disabled,
            onclick: move |evt| {
                if !disabled && let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            ItNavItemContent {
                label: label.clone(),
                icon: icon,
                collapsed: collapsed,
                badge: badge,
            }
        }
    };

    rsx! {
        ItNavLinkFrame {
            label: label,
            collapsed: collapsed,
            tooltip: tooltip,
            {btn}
        }
    }
}
