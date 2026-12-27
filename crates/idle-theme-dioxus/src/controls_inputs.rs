//! Category C (Part 2) — Inputs, search input, textarea, select, and range slider.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::icon::ItIcon;
use crate::util::{fmt_pct, join_classes};

/// Supported HTML input types for [`ItInput`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItInputType {
    #[default]
    Text,
    Search,
    Number,
    Password,
    Email,
}

impl ItInputType {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Search => "search",
            Self::Number => "number",
            Self::Password => "password",
            Self::Email => "email",
        }
    }
}

/// Option item rendered inside [`ItSelect`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItSelectOption {
    /// Underlying option value attribute.
    pub value: String,
    /// Visible option label.
    pub label: String,
    /// Disables selection when `true`.
    pub disabled: bool,
}

impl ItSelectOption {
    /// Creates an enabled select option.
    #[must_use]
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    /// Marks the option disabled when `true`.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Canonical text/search/number/password/email input with height parity to `.it-btn`.
#[component]
pub fn ItInput(
    #[props(default)] input_type: ItInputType,
    #[props(default, into)] value: String,
    #[props(optional, into)] placeholder: Option<String>,
    #[props(optional, into)] id: Option<String>,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional)] leading_icon: Option<IconId>,
    #[props(optional)] trailing: Option<Element>,
    #[props(optional, into)] error: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] readonly: bool,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let has_leading = leading_icon.is_some();
    let has_trailing = trailing.is_some();
    let wrap_cls = join_classes(
        &[
            "it-input-wrap",
            if has_leading { "has-leading" } else { "" },
            if has_trailing { "has-trailing" } else { "" },
        ],
        None,
    );
    let err_cls = if error.is_some() { "is-error" } else { "" };
    let input_cls = join_classes(&["it-input", err_cls], class.as_deref());
    let err_id = id
        .as_deref()
        .filter(|_| error.is_some())
        .map(|s| format!("{s}-error"));
    let err_id_attr = err_id.clone();
    let aria_invalid = error.is_some().then_some("true");

    let wrap = rsx! {
        div { class: "{wrap_cls}",
            if let Some(icon_id) = leading_icon {
                span { class: "it-input-icon",
                    ItIcon { id: icon_id, size: IconSize::Sm }
                }
            }
            input {
                r#type: input_type.as_str(),
                id: id,
                class: "{input_cls}",
                value: "{value}",
                placeholder: placeholder,
                aria_label: aria_label,
                aria_invalid: aria_invalid,
                aria_describedby: err_id_attr,
                disabled: disabled,
                readonly: readonly,
                oninput: move |evt| {
                    if let Some(handler) = &oninput {
                        handler.call(evt);
                    }
                },
            }
            if let Some(trailing_el) = trailing {
                span { class: "it-input-trailing",
                    {trailing_el}
                }
            }
        }
    };

    if error.is_none() {
        return wrap;
    }

    rsx! {
        div {
            {wrap}
            if let Some(err_msg) = error {
                p { id: err_id, class: "it-input-error", "{err_msg}" }
            }
        }
    }
}

/// Canonical search input with leading `IconId::Search` and optional clear button.
#[component]
pub fn ItSearchInput(
    #[props(default, into)] value: String,
    #[props(default = "Search...".to_string(), into)] placeholder: String,
    #[props(default = "Search".to_string(), into)] aria_label: String,
    #[props(default)] disabled: bool,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
    #[props(optional)] on_clear: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let show_clear = !value.is_empty() && on_clear.is_some() && !disabled;
    let trailing = if show_clear {
        Some(rsx! {
            ItIconButton {
                icon: IconId::Close,
                aria_label: "Clear search".to_string(),
                size: ItButtonSize::Sm,
                variant: ItIconButtonVariant::Ghost,
                onclick: move |_| {
                    if let Some(handler) = &on_clear {
                        handler.call(());
                    }
                },
            }
        })
    } else {
        None
    };

    rsx! {
        ItInput {
            input_type: ItInputType::Search,
            value: value,
            placeholder: placeholder,
            aria_label: aria_label,
            leading_icon: IconId::Search,
            trailing: trailing,
            disabled: disabled,
            oninput: oninput,
            class: class,
        }
    }
}

/// Canonical multiline textarea control matching `.it-input` borders and error states.
#[component]
pub fn ItTextarea(
    #[props(default, into)] value: String,
    #[props(optional, into)] placeholder: Option<String>,
    #[props(optional, into)] id: Option<String>,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional, into)] error: Option<String>,
    #[props(optional)] rows: Option<usize>,
    #[props(default)] disabled: bool,
    #[props(default)] readonly: bool,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let err_cls = if error.is_some() { "is-error" } else { "" };
    let classes = join_classes(&["it-textarea", err_cls], class.as_deref());
    let err_id = id
        .as_deref()
        .filter(|_| error.is_some())
        .map(|s| format!("{s}-error"));
    let err_id_attr = err_id.clone();
    let aria_invalid = error.is_some().then_some("true");

    let field = rsx! {
        textarea {
            id: id,
            class: "{classes}",
            value: "{value}",
            placeholder: placeholder,
            aria_label: aria_label,
            aria_invalid: aria_invalid,
            aria_describedby: err_id_attr,
            rows: rows,
            disabled: disabled,
            readonly: readonly,
            oninput: move |evt| {
                if let Some(handler) = &oninput {
                    handler.call(evt);
                }
            },
        }
    };

    if error.is_none() {
        return field;
    }

    rsx! {
        div {
            {field}
            if let Some(err_msg) = error {
                p { id: err_id, class: "it-input-error", "{err_msg}" }
            }
        }
    }
}

/// Canonical styled `<select>` paired with a reserved custom `IconId::ChevronDown` SVG.
#[component]
pub fn ItSelect(
    options: Vec<ItSelectOption>,
    #[props(default, into)] value: String,
    #[props(default)] size: ItButtonSize,
    #[props(default)] inline: bool,
    #[props(optional, into)] id: Option<String>,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional, into)] error: Option<String>,
    #[props(default)] disabled: bool,
    #[props(optional)] onchange: Option<EventHandler<FormEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let err_cls = if error.is_some() { "is-error" } else { "" };
    let classes = join_classes(&["it-select", size.class_name(), err_cls], class.as_deref());
    let wrap_cls = if inline {
        "it-select-wrap is-inline"
    } else {
        "it-select-wrap"
    };
    let err_id = id
        .as_deref()
        .filter(|_| error.is_some())
        .map(|s| format!("{s}-error"));
    let err_id_attr = err_id.clone();
    let aria_invalid = error.is_some().then_some("true");

    let control = rsx! {
        div { class: "{wrap_cls}",
            select {
                id: id,
                class: "{classes}",
                value: "{value}",
                aria_label: aria_label,
                aria_invalid: aria_invalid,
                aria_describedby: err_id_attr,
                disabled: disabled,
                onchange: move |evt| {
                    if let Some(handler) = &onchange {
                        handler.call(evt);
                    }
                },
                for opt in options {
                    option {
                        key: "{opt.value}",
                        value: "{opt.value}",
                        selected: opt.value == value,
                        disabled: opt.disabled,
                        "{opt.label}"
                    }
                }
            }
            ItIcon {
                id: IconId::ChevronDown,
                size: size.icon_size(),
                class: "it-select-chevron",
            }
        }
    };

    if error.is_none() {
        return control;
    }

    rsx! {
        div {
            {control}
            if let Some(err_msg) = error {
                p { id: err_id, class: "it-input-error", "{err_msg}" }
            }
        }
    }
}

/// Formats the filled-track percentage for [`ItSlider`] clamped to `0..=100`.
#[must_use]
pub fn slider_fill_pct(value: f64, min: f64, max: f64) -> String {
    let span = max - min;
    if !span.is_finite() || span <= 0.0 || !value.is_finite() {
        return "0".to_string();
    }
    fmt_pct((value - min) / span * 100.0)
}

/// Canonical styled `<input type="range">` slider with optional tabular readout.
#[component]
pub fn ItSlider(
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    #[props(default = 50.0)] value: f64,
    #[props(optional, into)] unit_label: Option<String>,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(default)] disabled: bool,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-slider"], class.as_deref());
    let min_s = min.to_string();
    let max_s = max.to_string();
    let step_s = step.to_string();
    let val_s = value.to_string();
    let pct_s = slider_fill_pct(value, min, max);
    let track_style = format!("--it-slider-pct: {pct_s}%;");
    let unit = unit_label.unwrap_or_default();

    rsx! {
        div { class: "it-slider-row",
            input {
                r#type: "range",
                class: "{classes}",
                style: "{track_style}",
                min: "{min_s}",
                max: "{max_s}",
                step: "{step_s}",
                value: "{val_s}",
                aria_label: aria_label,
                aria_valuemin: "{min_s}",
                aria_valuemax: "{max_s}",
                aria_valuenow: "{val_s}",
                disabled: disabled,
                oninput: move |evt| {
                    if let Some(handler) = &oninput {
                        handler.call(evt);
                    }
                },
            }
            if !unit.is_empty() {
                span { class: "it-num", "{val_s}{unit}" }
            }
        }
    }
}
