//! Category C (Part 1) — Buttons, icon buttons, segmented control, switch, checkbox, radio.

use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::feedback::{ItSpinner, ItSpinnerSize};
use crate::icon::ItIcon;
use crate::overlays::{ItTooltip, ItTooltipPlacement};
use crate::util::{RovingMove, bool_attr, focus_mounted, join_classes, roving_next_index};

pub use crate::controls_choices::{ItCheckbox, ItRadioCard, ItRadioGroup, ItSwitch};
pub use crate::theme_toggle::{
    ItThemeToggle, theme_toggle_icon, theme_toggle_label, toggled_theme_kind,
};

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
    pub(crate) const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Sm => "is-sm",
        }
    }

    pub(crate) const fn icon_size(self) -> IconSize {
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

/// Concise alias for [`ItSegmentedOption`].
pub type ItSegmentOption = ItSegmentedOption;

impl ItSegmentedOption {
    /// Creates an enabled segmented option without an icon.
    #[must_use]
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }

    /// Attaches a leading [`IconId`].
    #[must_use]
    pub const fn icon(mut self, icon: IconId) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Marks the option disabled when `true`.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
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

/// Computes the next enabled segmented option value for Arrow/Home/End keyboard navigation.
#[must_use]
pub fn next_enabled_segment_value(
    options: &[ItSegmentedOption],
    current_value: &str,
    key: &Key,
) -> Option<String> {
    let mv = match key {
        Key::ArrowRight | Key::ArrowDown => RovingMove::Next,
        Key::ArrowLeft | Key::ArrowUp => RovingMove::Prev,
        Key::Home => RovingMove::First,
        Key::End => RovingMove::Last,
        _ => return None,
    };
    let current_idx = options.iter().position(|o| o.value == current_value);
    let next_idx = roving_next_index(options, current_idx, mv, |o| o.disabled)?;
    options.get(next_idx).map(|o| o.value.clone())
}

/// Pill segmented radio group control with roving keyboard navigation.
#[component]
pub fn ItSegmented(
    options: Vec<ItSegmentedOption>,
    #[props(into)] value: String,
    #[props(default)] size: ItButtonSize,
    #[props(default)] full_width: bool,
    #[props(default = "Options".to_string(), into)] aria_label: String,
    #[props(optional)] on_change: Option<EventHandler<String>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let full_cls = if full_width { "is-full" } else { "" };
    let classes = join_classes(
        &["it-segmented", size.class_name(), full_cls],
        class.as_deref(),
    );
    let active_idx = options
        .iter()
        .position(|o| o.value == value && !o.disabled)
        .or_else(|| options.iter().position(|o| !o.disabled));
    let options_nav = options.clone();
    let mut mounted = use_signal(BTreeMap::<String, Rc<MountedData>>::new);
    rsx! {
        div {
            class: "{classes}",
            role: "radiogroup",
            aria_label: "{aria_label}",
            for (idx, opt) in options.into_iter().enumerate() {
                {
                    let is_active = opt.value == value;
                    let is_tab_stop = active_idx == Some(idx);
                    let active_cls = if is_active { "is-active" } else { "" };
                    let btn_cls = join_classes(&["it-segmented-btn", active_cls], None);
                    let val_for_cb = opt.value.clone();
                    let val_for_mount = opt.value.clone();
                    let val_for_key = opt.value.clone();
                    let nav_opts = options_nav.clone();
                    rsx! {
                        button {
                            key: "{opt.value}",
                            r#type: "button",
                            role: "radio",
                            class: "{btn_cls}",
                            aria_checked: bool_attr(is_active),
                            aria_disabled: opt.disabled.then_some("true"),
                            tabindex: if is_tab_stop { "0" } else { "-1" },
                            disabled: opt.disabled,
                            onmounted: move |evt| {
                                if let Ok(mut map) = mounted.try_write() {
                                    map.insert(val_for_mount.clone(), evt.data());
                                }
                            },
                            onkeydown: move |evt| {
                                if let Some(next_val) =
                                    next_enabled_segment_value(&nav_opts, &val_for_key, &evt.key())
                                {
                                    evt.prevent_default();
                                    if let Some(handler) = &on_change {
                                        handler.call(next_val.clone());
                                    }
                                    if let Some(el) =
                                        mounted.try_peek().ok().and_then(|m| m.get(&next_val).cloned())
                                    {
                                        focus_mounted(el);
                                    }
                                }
                            },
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
