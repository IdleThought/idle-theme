//! Category C (Part 1) — Buttons, icon buttons, segmented control, switch, checkbox, radio.

use dioxus::prelude::*;
use idle_theme_core::ThemeKind;
use idle_theme_icons::{IconId, IconSize};

use crate::feedback::{ItSpinner, ItSpinnerSize};
use crate::icon::ItIcon;
use crate::overlays::{ItTooltip, ItTooltipPlacement};
use crate::provider::try_use_it_theme;
use crate::util::{bool_attr, join_classes};

pub use crate::controls_choices::{ItCheckbox, ItRadioCard, ItRadioGroup, ItSwitch};

/// Canonical `.it-btn` visual variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItButtonVariant {
    #[default]
    Default,
    Primary,
    Danger,
    Warn,
    Safe,
    Ghost,
}

impl ItButtonVariant {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Primary => "is-primary",
            Self::Danger => "is-danger",
            Self::Warn => "is-warn",
            Self::Safe => "is-safe",
            Self::Ghost => "is-ghost",
        }
    }
}

/// Canonical button size tokens aligned with density control heights.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItButtonSize {
    #[default]
    Default,
    Sm,
}

impl ItButtonSize {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Sm => "is-sm",
        }
    }

    const fn icon_size(self) -> IconSize {
        match self {
            Self::Default => IconSize::Sm,
            Self::Sm => IconSize::Xs,
        }
    }
}

/// HTML button `type` attribute (defaults to `"button"` for non-submit safety).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItButtonType {
    #[default]
    Button,
    Submit,
    Reset,
}

impl ItButtonType {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Submit => "submit",
            Self::Reset => "reset",
        }
    }
}

/// Canonical `.it-icon-btn` visual variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItIconButtonVariant {
    #[default]
    Default,
    Ghost,
    Danger,
}

impl ItIconButtonVariant {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Ghost => "is-ghost",
            Self::Danger => "is-danger",
        }
    }
}

/// One selectable option inside [`ItSegmented`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItSegmentedOption {
    /// Stable option value.
    pub value: String,
    /// Visible option label.
    pub label: String,
    /// Optional leading icon.
    pub icon: Option<IconId>,
    /// Disables selection when `true`.
    pub disabled: bool,
}

/// Canonical `.it-btn` control enforcing design-system variants, sizes, and `IconId` slots.
#[component]
pub fn ItButton(
    #[props(default)] variant: ItButtonVariant,
    #[props(default)] size: ItButtonSize,
    #[props(default)] button_type: ItButtonType,
    #[props(optional)] leading_icon: Option<IconId>,
    #[props(optional)] trailing_icon: Option<IconId>,
    #[props(default)] active: bool,
    #[props(default)] loading: bool,
    #[props(default)] disabled: bool,
    #[props(optional)] pressed: Option<bool>,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let is_disabled = disabled || loading;
    let active_cls = if active { "is-active" } else { "" };
    let loading_cls = if loading { "is-loading" } else { "" };
    let classes = join_classes(
        &[
            "it-btn",
            variant.class_name(),
            size.class_name(),
            active_cls,
            loading_cls,
        ],
        class.as_deref(),
    );
    let icon_size = size.icon_size();

    rsx! {
        button {
            r#type: button_type.as_str(),
            class: "{classes}",
            disabled: is_disabled,
            aria_disabled: is_disabled.then_some("true"),
            aria_busy: loading.then_some("true"),
            aria_pressed: pressed.map(bool_attr),
            onclick: move |evt| {
                if !is_disabled && let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            if loading {
                ItSpinner { size: ItSpinnerSize::Sm }
            } else if let Some(icon_id) = leading_icon {
                ItIcon { id: icon_id, size: icon_size }
            }
            {children}
            if let Some(icon_id) = trailing_icon {
                ItIcon { id: icon_id, size: icon_size }
            }
        }
    }
}

/// Square `1:1` icon-only button requiring a non-optional `aria_label` (zero HTML `title`).
#[component]
pub fn ItIconButton(
    /// Canonical glyph identifier.
    icon: IconId,
    /// Required accessible label enforced at compile time.
    #[props(into)]
    aria_label: String,
    #[props(default)] variant: ItIconButtonVariant,
    #[props(default)] size: ItButtonSize,
    #[props(default)] active: bool,
    #[props(default)] disabled: bool,
    #[props(optional)] pressed: Option<bool>,
    #[props(optional)] expanded: Option<bool>,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_open: bool,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let active_cls = if active { "is-active" } else { "" };
    let classes = join_classes(
        &[
            "it-icon-btn",
            variant.class_name(),
            size.class_name(),
            active_cls,
        ],
        class.as_deref(),
    );
    let btn = rsx! {
        button {
            r#type: "button",
            class: "{classes}",
            aria_label: "{aria_label}",
            disabled: disabled,
            aria_disabled: disabled.then_some("true"),
            aria_pressed: pressed.map(bool_attr),
            aria_expanded: expanded.map(bool_attr),
            onclick: move |evt| {
                if !disabled && let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            ItIcon { id: icon, size: size.icon_size() }
        }
    };

    if let Some(tip) = tooltip {
        rsx! {
            ItTooltip { content: tip, open: tooltip_open, placement: tooltip_placement,
                {btn}
            }
        }
    } else {
        btn
    }
}

/// Returns the canonical toggle icon representing the theme polarity to switch to.
#[must_use]
pub const fn theme_toggle_icon(kind: ThemeKind) -> IconId {
    match kind {
        ThemeKind::Dark => IconId::Sun,
        ThemeKind::Light => IconId::Moon,
    }
}

/// Returns the canonical accessible label and tooltip text for the theme toggle.
#[must_use]
pub const fn theme_toggle_label(kind: ThemeKind) -> &'static str {
    match kind {
        ThemeKind::Dark => "Switch to light theme",
        ThemeKind::Light => "Switch to dark theme",
    }
}

/// Returns the opposite [`ThemeKind`] polarity.
#[must_use]
pub const fn toggled_theme_kind(kind: ThemeKind) -> ThemeKind {
    match kind {
        ThemeKind::Dark => ThemeKind::Light,
        ThemeKind::Light => ThemeKind::Dark,
    }
}

/// Canonical icon-only light/dark theme toggle button using `IconId::Sun` / `IconId::Moon`.
#[component]
pub fn ItThemeToggle(
    #[props(optional)] kind: Option<ThemeKind>,
    #[props(default)] variant: ItIconButtonVariant,
    #[props(default)] size: ItButtonSize,
    #[props(default)] disabled: bool,
    #[props(default = true)] show_tooltip: bool,
    #[props(default)] tooltip_open: bool,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(optional)] on_toggle: Option<EventHandler<ThemeKind>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let active_kind = kind
        .or_else(|| try_use_it_theme().map(|c| c.resolved.kind))
        .unwrap_or(ThemeKind::Dark);
    let icon = theme_toggle_icon(active_kind);
    let label = theme_toggle_label(active_kind);
    let next_kind = toggled_theme_kind(active_kind);
    let tooltip = show_tooltip.then(|| label.to_string());

    rsx! {
        ItIconButton {
            icon: icon,
            aria_label: label.to_string(),
            variant: variant,
            size: size,
            disabled: disabled,
            tooltip: tooltip,
            tooltip_open: tooltip_open,
            tooltip_placement: tooltip_placement,
            class: class,
            onclick: move |_| {
                if !disabled && let Some(handler) = &on_toggle {
                    handler.call(next_kind);
                }
            },
        }
    }
}

/// Horizontal button group container with consistent tokenized spacing.
#[component]
pub fn ItButtonGroup(
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-btn-group"], class.as_deref());
    rsx! {
        div {
            class: "{classes}",
            role: "group",
            aria_label: aria_label,
            {children}
        }
    }
}

/// Pill segmented radio group control.
#[component]
pub fn ItSegmented(
    options: Vec<ItSegmentedOption>,
    #[props(into)] value: String,
    #[props(default)] full_width: bool,
    #[props(default = "Options".to_string(), into)] aria_label: String,
    #[props(optional)] on_change: Option<EventHandler<String>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let full_cls = if full_width { "is-full" } else { "" };
    let classes = join_classes(&["it-segmented", full_cls], class.as_deref());
    rsx! {
        div {
            class: "{classes}",
            role: "radiogroup",
            aria_label: "{aria_label}",
            for opt in options {
                {
                    let is_active = opt.value == value;
                    let active_cls = if is_active { "is-active" } else { "" };
                    let btn_cls = join_classes(&["it-segmented-btn", active_cls], None);
                    let val_for_cb = opt.value.clone();
                    rsx! {
                        button {
                            key: "{opt.value}",
                            r#type: "button",
                            role: "radio",
                            class: "{btn_cls}",
                            aria_checked: bool_attr(is_active),
                            aria_disabled: opt.disabled.then_some("true"),
                            disabled: opt.disabled,
                            onclick: move |_| {
                                if !opt.disabled && let Some(handler) = &on_change {
                                    handler.call(val_for_cb.clone());
                                }
                            },
                            if let Some(icon_id) = opt.icon {
                                ItIcon { id: icon_id, size: IconSize::Xs }
                            }
                            span { "{opt.label}" }
                        }
                    }
                }
            }
        }
    }
}
