//! Segmented pill radio group control extracted from `controls_buttons.rs`.

use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::ItButtonSize;
use crate::icon::ItIcon;
use crate::overlays::ItTooltipPlacement;
use crate::tooltip::wrap_optional_tooltip;
use crate::util::{RovingMove, bool_attr, focus_mounted, join_classes, roving_next_index};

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
#[deprecated(since = "0.3.0", note = "Use `ItSegmentedOption` instead.")]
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
    #[props(default)] tooltips: BTreeMap<String, String>,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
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
    let group = rsx! {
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
                    let opt_tip = tooltips.get(&opt.value).cloned();
                    let val_for_cb = opt.value.clone();
                    let val_for_mount = opt.value.clone();
                    let val_for_key = opt.value.clone();
                    let nav_opts = options_nav.clone();
                    let btn = rsx! {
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
                    };
                    wrap_optional_tooltip(opt_tip, tooltip_placement, tooltip_multiline, false, btn)
                }
            }
        }
    };
    wrap_optional_tooltip(
        tooltip,
        tooltip_placement,
        tooltip_multiline,
        full_width,
        group,
    )
}
