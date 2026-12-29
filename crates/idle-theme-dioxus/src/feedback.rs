//! Category E (Part 2) — Toast, toast stack, banner, empty, error, spinner, and skeleton.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::{
    ItButton, ItButtonSize, ItButtonVariant, ItIconButton, ItIconButtonVariant,
};
use crate::icon::ItIcon;
use crate::util::{fmt_pct, join_classes};

/// Semantic tone variants for [`ItBanner`] and [`ItToast`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItAlertTone {
    #[default]
    Info,
    Safe,
    Warn,
    Danger,
}

impl ItAlertTone {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Info => "is-info",
            Self::Safe => "is-safe",
            Self::Warn => "is-warn",
            Self::Danger => "is-danger",
        }
    }

    const fn icon(self) -> IconId {
        match self {
            Self::Info => IconId::Info,
            Self::Safe => IconId::Check,
            Self::Warn => IconId::AlertTriangle,
            Self::Danger => IconId::AlertCircle,
        }
    }

    const fn role(self) -> &'static str {
        match self {
            Self::Danger => "alert",
            Self::Info | Self::Safe | Self::Warn => "status",
        }
    }

    const fn aria_live(self) -> &'static str {
        match self {
            Self::Danger => "assertive",
            Self::Info | Self::Safe | Self::Warn => "polite",
        }
    }
}

/// Standardized optical size tiers for [`ItSpinner`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItSpinnerSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ItSpinnerSize {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Sm => "is-sm",
            Self::Md => "is-md",
            Self::Lg => "is-lg",
        }
    }
}

/// Preset shapes for [`ItSkeleton`] placeholders (avoids inline pixel styles).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItSkeletonShape {
    #[default]
    Line,
    Title,
    Block,
    Circle,
}

impl ItSkeletonShape {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Line => "is-line",
            Self::Title => "is-title",
            Self::Block => "is-block",
            Self::Circle => "is-circle",
        }
    }
}

/// Fixed bottom-right stack hosting transient [`ItToast`] notifications (live region lives on each toast body).
#[component]
pub fn ItToastStack(#[props(optional, into)] class: Option<String>, children: Element) -> Element {
    let classes = join_classes(&["it-toast-stack"], class.as_deref());
    rsx! {
        div {
            class: "{classes}",
            role: "region",
            aria_label: "Notifications",
            {children}
        }
    }
}

/// Transient notification card with optional thumbnail, actions, dismiss button, and countdown.
#[component]
pub fn ItToast(
    #[props(default)] tone: ItAlertTone,
    #[props(into)] heading: String,
    #[props(optional, into)] body: Option<String>,
    #[props(optional)] thumb: Option<Element>,
    #[props(optional)] actions: Option<Element>,
    #[props(optional)] progress_pct: Option<f64>,
    #[props(optional)] on_dismiss: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-toast", tone.class_name()], class.as_deref());
    rsx! {
        div {
            class: "{classes}",
            if let Some(thumb_el) = thumb {
                div { class: "it-toast-thumb",
                    {thumb_el}
                }
            }
            div { class: "it-toast-content",
                div {
                    role: tone.role(),
                    aria_live: tone.aria_live(),
                    p { class: "it-toast-title", "{heading}" }
                    if let Some(text) = body {
                        p { class: "it-toast-body", "{text}" }
                    }
                }
                if let Some(action_nodes) = actions {
                    div { class: "it-toast-actions",
                        {action_nodes}
                    }
                }
            }
            if on_dismiss.is_some() {
                ItIconButton {
                    icon: IconId::Close,
                    aria_label: "Dismiss notification".to_string(),
                    size: ItButtonSize::Sm,
                    variant: ItIconButtonVariant::Ghost,
                    onclick: move |_| {
                        if let Some(handler) = &on_dismiss {
                            handler.call(());
                        }
                    },
                }
            }
            if let Some(pct) = progress_pct {
                {
                    let pct_str = fmt_pct(pct);
                    rsx! {
                        div {
                            class: "it-toast-progress",
                            style: "width: {pct_str}%;",
                        }
                    }
                }
            }
        }
    }
}

/// Inline semantic alert banner with icon, body, optional actions, and optional dismiss control.
#[component]
pub fn ItBanner(
    #[props(default)] tone: ItAlertTone,
    #[props(optional)] icon: Option<IconId>,
    #[props(optional, into)] heading: Option<String>,
    #[props(default)] live: bool,
    #[props(optional)] actions: Option<Element>,
    #[props(optional)] on_dismiss: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-banner", tone.class_name()], class.as_deref());
    let icon_id = icon.unwrap_or_else(|| tone.icon());
    let region_label = heading.clone().unwrap_or_else(|| "Notice".to_string());

    rsx! {
        div {
            class: "{classes}",
            role: if live { tone.role() } else { "region" },
            aria_label: (!live).then_some(region_label),
            aria_live: live.then_some(tone.aria_live()),
            ItIcon { id: icon_id, size: IconSize::Sm }
            div { class: "it-banner-body",
                if let Some(text) = heading {
                    strong { "{text}" }
                }
                {children}
            }
            if actions.is_some() || on_dismiss.is_some() {
                div { class: "it-banner-actions",
                    if let Some(action_nodes) = actions {
                        {action_nodes}
                    }
                    if on_dismiss.is_some() {
                        ItIconButton {
                            icon: IconId::Close,
                            aria_label: "Dismiss banner".to_string(),
                            size: ItButtonSize::Sm,
                            variant: ItIconButtonVariant::Ghost,
                            onclick: move |_| {
                                if let Some(handler) = &on_dismiss {
                                    handler.call(());
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

/// Empty state placeholder displaying a `Lg` icon, heading, description, and optional action.
#[component]
pub fn ItEmptyState(
    #[props(default = IconId::LayoutGrid)] icon: IconId,
    #[props(into)] heading: String,
    #[props(optional, into)] description: Option<String>,
    #[props(optional)] action: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-empty"], class.as_deref());
    rsx! {
        div { class: "{classes}",
            ItIcon { id: icon, size: IconSize::Lg }
            h3 { class: "it-empty-title", "{heading}" }
            if let Some(desc) = description {
                p { class: "it-empty-desc", "{desc}" }
            }
            if let Some(act) = action {
                {act}
            }
        }
    }
}

/// Semantic error state with icon, message, and optional retry action (opt-in `live` for `role="alert"`).
#[component]
pub fn ItErrorState(
    #[props(default = IconId::AlertCircle)] icon: IconId,
    #[props(into)] heading: String,
    #[props(optional, into)] description: Option<String>,
    #[props(default = "Retry".to_string(), into)] retry_label: String,
    #[props(default)] live: bool,
    #[props(optional)] on_retry: Option<EventHandler<()>>,
    #[props(optional)] action: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-error-state"], class.as_deref());
    rsx! {
        div {
            class: "{classes}",
            role: if live { "alert" } else { "region" },
            aria_label: (!live).then_some(heading.clone()),
            ItIcon { id: icon, size: IconSize::Lg }
            h3 { class: "it-error-title", "{heading}" }
            if let Some(desc) = description {
                p { class: "it-error-desc", "{desc}" }
            }
            if let Some(retry_cb) = on_retry {
                ItButton {
                    variant: ItButtonVariant::Danger,
                    leading_icon: IconId::Refresh,
                    onclick: move |_| retry_cb.call(()),
                    "{retry_label}"
                }
            }
            if let Some(act) = action {
                {act}
            }
        }
    }
}

/// Standardized CSS spinner (`Sm = 14px`, `Md = 20px`, `Lg = 32px`).
#[component]
pub fn ItSpinner(
    #[props(default)] size: ItSpinnerSize,
    #[props(default = "Loading".to_string(), into)] aria_label: String,
    #[props(default)] decorative: bool,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-spinner", size.class_name()], class.as_deref());
    rsx! {
        span {
            class: "{classes}",
            role: (!decorative).then_some("status"),
            aria_label: (!decorative).then_some(aria_label),
            aria_hidden: decorative.then_some("true"),
        }
    }
}

/// Opt-in loading skeleton placeholder (`aria-hidden="true"`).
#[component]
pub fn ItSkeleton(
    #[props(default)] shape: ItSkeletonShape,
    #[props(optional)] width_pct: Option<f64>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-skeleton", shape.class_name()], class.as_deref());
    let style_attr = width_pct.map(|pct| format!("width: {}%;", fmt_pct(pct)));
    rsx! {
        span {
            class: "{classes}",
            aria_hidden: "true",
            style: style_attr,
        }
    }
}
