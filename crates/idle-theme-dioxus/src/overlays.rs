//! Category E (Part 1) — Modal, drawer, tooltip, InfoTip, and popover overlays.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::icon::ItIcon;
use crate::util::{bool_attr, join_classes};

/// Standardized max-width tiers for [`ItModal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItModalSize {
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
}

impl ItModalSize {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Sm => "is-sm",
            Self::Md => "is-md",
            Self::Lg => "is-lg",
            Self::Xl => "is-xl",
        }
    }
}

/// Positioning behavior for [`ItDrawer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItDrawerMode {
    #[default]
    Push,
    Overlay,
}

impl ItDrawerMode {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Push => "is-push",
            Self::Overlay => "is-overlay",
        }
    }
}

/// Edge alignment for [`ItDrawer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItDrawerSide {
    #[default]
    Right,
    Left,
}

impl ItDrawerSide {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Right => "",
            Self::Left => "is-left",
        }
    }
}

/// Plane 1 opaque modal dialog (`role="dialog"`, `aria-modal="true"`, Escape to close).
#[component]
pub fn ItModal(
    #[props(default)] open: bool,
    #[props(into)] heading: String,
    #[props(default)] size: ItModalSize,
    #[props(default = "it-modal-heading".to_string(), into)] heading_id: String,
    #[props(default = true)] dismiss_on_scrim: bool,
    #[props(optional)] on_close: Option<EventHandler<()>>,
    #[props(optional)] footer: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    if !open {
        return rsx! {};
    }
    let modal_cls = join_classes(&["it-modal", size.class_name()], class.as_deref());
    rsx! {
        div {
            class: "it-modal-backdrop",
            onclick: move |_| {
                if dismiss_on_scrim && let Some(handler) = &on_close {
                    handler.call(());
                }
            },
            div {
                class: "{modal_cls}",
                role: "dialog",
                aria_modal: "true",
                aria_labelledby: "{heading_id}",
                tabindex: "-1",
                onclick: move |evt| evt.stop_propagation(),
                onkeydown: move |evt| {
                    if matches!(evt.key(), Key::Escape) && let Some(handler) = &on_close {
                        handler.call(());
                    }
                },
                div { class: "it-modal-head",
                    h2 { id: "{heading_id}", class: "it-card-title", "{heading}" }
                    if on_close.is_some() {
                        ItIconButton {
                            icon: IconId::Close,
                            aria_label: "Close dialog".to_string(),
                            size: ItButtonSize::Sm,
                            variant: ItIconButtonVariant::Ghost,
                            onclick: move |_| {
                                if let Some(handler) = &on_close {
                                    handler.call(());
                                }
                            },
                        }
                    }
                }
                div { class: "it-modal-body",
                    {children}
                }
                if let Some(foot) = footer {
                    div { class: "it-modal-foot",
                        {foot}
                    }
                }
            }
        }
    }
}

/// Push or overlay slide-over drawer panel.
#[component]
pub fn ItDrawer(
    #[props(default)] open: bool,
    #[props(into)] heading: String,
    #[props(default)] mode: ItDrawerMode,
    #[props(default)] side: ItDrawerSide,
    #[props(optional)] on_close: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    if !open {
        return rsx! {};
    }
    let is_overlay = matches!(mode, ItDrawerMode::Overlay);
    let role = if is_overlay {
        "dialog"
    } else {
        "complementary"
    };
    let drawer_cls = join_classes(
        &["it-drawer", mode.class_name(), side.class_name()],
        class.as_deref(),
    );

    rsx! {
        if is_overlay {
            div {
                class: "it-drawer-backdrop",
                onclick: move |_| {
                    if let Some(handler) = &on_close {
                        handler.call(());
                    }
                },
            }
        }
        aside {
            class: "{drawer_cls}",
            role: "{role}",
            aria_label: "{heading}",
            aria_modal: is_overlay.then_some("true"),
            onkeydown: move |evt| {
                if matches!(evt.key(), Key::Escape) && let Some(handler) = &on_close {
                    handler.call(());
                }
            },
            div { class: "it-drawer-head",
                h2 { class: "it-card-title", "{heading}" }
                if on_close.is_some() {
                    ItIconButton {
                        icon: IconId::Close,
                        aria_label: "Close drawer".to_string(),
                        size: ItButtonSize::Sm,
                        variant: ItIconButtonVariant::Ghost,
                        onclick: move |_| {
                            if let Some(handler) = &on_close {
                                handler.call(());
                            }
                        },
                    }
                }
            }
            div { class: "it-drawer-body",
                {children}
            }
        }
    }
}

/// Single-Tooltip wrapper emitting `.it-tooltip` without any native HTML `title` attribute.
#[component]
pub fn ItTooltip(
    #[props(into)] content: String,
    #[props(default)] open: bool,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let mut hovered = use_signal(|| false);
    let mut focused = use_signal(|| false);
    let show = open || *hovered.read() || *focused.read();
    let classes = join_classes(&["it-tooltip-wrap"], class.as_deref());

    rsx! {
        span {
            class: "{classes}",
            onmouseenter: move |_| hovered.set(true),
            onmouseleave: move |_| hovered.set(false),
            onfocusin: move |_| focused.set(true),
            onfocusout: move |_| focused.set(false),
            {children}
            if show {
                span { class: "it-tooltip", role: "tooltip", "{content}" }
            }
        }
    }
}

/// Inline informational trigger button paired with a Plane 2 `.it-infotip-popover`.
#[component]
pub fn ItInfoTip(
    #[props(into)] content: String,
    #[props(default = "More information".to_string(), into)] aria_label: String,
    #[props(default)] open: bool,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let mut toggled = use_signal(|| false);
    let show = open || *toggled.read();
    let classes = join_classes(&["it-tooltip-wrap"], class.as_deref());

    rsx! {
        span { class: "{classes}",
            button {
                r#type: "button",
                class: "it-infotip-btn",
                aria_label: "{aria_label}",
                aria_expanded: bool_attr(show),
                onclick: move |_| {
                    let next = !*toggled.read();
                    toggled.set(next);
                },
                onkeydown: move |evt| {
                    if matches!(evt.key(), Key::Escape) {
                        toggled.set(false);
                    }
                },
                ItIcon { id: IconId::Info, size: IconSize::Xs }
            }
            if show {
                div { class: "it-infotip-popover", role: "tooltip", "{content}" }
            }
        }
    }
}

/// Plane 2 popover surface anchored next to a caller-supplied trigger element.
#[component]
pub fn ItPopover(
    #[props(default)] open: bool,
    #[props(default = "Popover".to_string(), into)] aria_label: String,
    trigger: Element,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-tooltip-wrap"], class.as_deref());
    rsx! {
        span { class: "{classes}",
            {trigger}
            if open {
                div {
                    class: "it-popover",
                    role: "dialog",
                    aria_label: "{aria_label}",
                    {children}
                }
            }
        }
    }
}
