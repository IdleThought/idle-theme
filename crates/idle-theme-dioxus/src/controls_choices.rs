//! Category C (Part 1B) — Toggle switch, checkbox, radio group, and radio card controls.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::icon::ItIcon;
use crate::overlays::ItTooltipPlacement;
use crate::tooltip::wrap_optional_tooltip;
use crate::util::{bool_attr, join_classes};

/// Accessible pill toggle switch (`role="switch"`).
#[component]
pub fn ItSwitch(
    #[props(default)] checked: bool,
    #[props(into)] label: String,
    #[props(optional, into)] description: Option<String>,
    #[props(default)] disabled: bool,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional)] on_toggle: Option<EventHandler<bool>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let checked_cls = if checked { "is-checked" } else { "" };
    let classes = join_classes(&["it-switch", checked_cls], class.as_deref());
    let control = rsx! {
        button {
            r#type: "button",
            role: "switch",
            class: "{classes}",
            aria_checked: bool_attr(checked),
            aria_disabled: disabled.then_some("true"),
            disabled: disabled,
            onclick: move |_| {
                if !disabled && let Some(handler) = &on_toggle {
                    handler.call(!checked);
                }
            },
            span { class: "it-switch-track",
                span { class: "it-switch-thumb" }
            }
            span {
                span { class: "it-switch-label", "{label}" }
                if let Some(desc) = description {
                    span { class: "it-switch-desc", "{desc}" }
                }
            }
        }
    };
    wrap_optional_tooltip(
        tooltip,
        tooltip_placement,
        tooltip_multiline,
        false,
        control,
    )
}

/// Skinned native checkbox with checked and indeterminate visual states.
#[component]
pub fn ItCheckbox(
    #[props(into)] label: String,
    #[props(default)] checked: bool,
    #[props(default)] indeterminate: bool,
    #[props(default)] disabled: bool,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional)] onchange: Option<EventHandler<FormEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let disabled_cls = if disabled { "is-disabled" } else { "" };
    let classes = join_classes(&["it-checkbox", disabled_cls], class.as_deref());
    let aria_checked = if indeterminate {
        "mixed"
    } else {
        bool_attr(checked)
    };
    let control = rsx! {
        label { class: "{classes}",
            input {
                r#type: "checkbox",
                class: "it-checkbox-input",
                checked: checked,
                disabled: disabled,
                aria_checked: aria_checked,
                onchange: move |evt| {
                    if let Some(handler) = &onchange {
                        handler.call(evt);
                    }
                },
            }
            span { class: "it-checkbox-box",
                if indeterminate {
                    ItIcon { id: IconId::Minus, size: IconSize::Xs }
                } else if checked {
                    ItIcon { id: IconId::Check, size: IconSize::Xs }
                }
            }
            span { "{label}" }
        }
    };
    wrap_optional_tooltip(
        tooltip,
        tooltip_placement,
        tooltip_multiline,
        false,
        control,
    )
}

/// Vertical radiogroup container for [`ItRadioCard`] choices.
#[component]
pub fn ItRadioGroup(
    #[props(default = "Options".to_string(), into)] aria_label: String,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-radio-group"], class.as_deref());
    rsx! {
        div {
            class: "{classes}",
            role: "radiogroup",
            aria_label: "{aria_label}",
            {children}
        }
    }
}

/// Selectable radio card option used inside [`ItRadioGroup`].
#[component]
pub fn ItRadioCard(
    #[props(default)] selected: bool,
    #[props(into)] heading: String,
    #[props(optional, into)] description: Option<String>,
    #[props(optional)] badge: Option<Element>,
    #[props(default)] disabled: bool,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let selected_cls = if selected { "is-selected" } else { "" };
    let locked_cls = if disabled { "is-locked" } else { "" };
    let classes = join_classes(
        &["it-radio-card", selected_cls, locked_cls],
        class.as_deref(),
    );
    rsx! {
        button {
            r#type: "button",
            role: "radio",
            class: "{classes}",
            aria_checked: bool_attr(selected),
            aria_disabled: disabled.then_some("true"),
            disabled: disabled,
            onclick: move |evt| {
                if !disabled && let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            div { class: "it-card-head",
                span { class: "it-card-title", "{heading}" }
                if let Some(badge_el) = badge {
                    {badge_el}
                }
            }
            if let Some(desc) = description {
                span { class: "it-panel-desc", "{desc}" }
            }
        }
    }
}
