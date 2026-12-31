//! Category C (Part 2) — Inputs, search input, textarea, select, and range slider.

use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::forms::ItFieldContext;
use crate::icon::ItIcon;
use crate::util::{bool_attr, focus_mounted, join_classes};

pub use crate::slider::{ItSlider, slider_fill_pct};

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
    #[props(optional, into)] aria_describedby: Option<String>,
    #[props(optional, into)] autocomplete: Option<String>,
    #[props(default, into)] spellcheck: Option<bool>,
    #[props(default)] required: bool,
    #[props(optional)] leading_icon: Option<IconId>,
    #[props(optional)] trailing: Option<Element>,
    #[props(optional, into)] error: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] readonly: bool,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
    #[props(optional)] on_mount: Option<EventHandler<MountedEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let field_ctx = try_use_context::<ItFieldContext>();
    let resolved_id = id.or_else(|| field_ctx.as_ref().map(|c| c.control_id.clone()));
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
    let is_invalid = error.is_some() || field_ctx.as_ref().is_some_and(|c| c.invalid);
    let is_required = required || field_ctx.as_ref().is_some_and(|c| c.required);
    let err_cls = if is_invalid { "is-error" } else { "" };
    let input_cls = join_classes(&["it-input", err_cls], class.as_deref());
    let err_id = resolved_id
        .as_deref()
        .filter(|_| error.is_some())
        .map(|s| format!("{s}-error"));
    let described_by = aria_describedby
        .or_else(|| err_id.clone())
        .or_else(|| field_ctx.as_ref().and_then(|c| c.described_by.clone()));
    let aria_invalid = is_invalid.then_some("true");

    let wrap = rsx! {
        div { class: "{wrap_cls}",
            if let Some(icon_id) = leading_icon {
                span { class: "it-input-icon",
                    ItIcon { id: icon_id, size: IconSize::Sm }
                }
            }
            input {
                r#type: input_type.as_str(),
                id: resolved_id,
                class: "{input_cls}",
                value: "{value}",
                placeholder: placeholder,
                autocomplete: autocomplete,
                spellcheck: spellcheck.map(bool_attr),
                required: is_required,
                aria_label: aria_label,
                aria_required: is_required.then_some("true"),
                aria_invalid: aria_invalid,
                aria_describedby: described_by,
                disabled: disabled,
                readonly: readonly,
                onmounted: move |evt| {
                    if let Some(handler) = &on_mount {
                        handler.call(evt);
                    }
                },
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
    let mut input_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let show_clear = !value.is_empty() && on_clear.is_some() && !disabled;
    let trailing = if show_clear {
        Some(rsx! {
            ItIconButton {
                icon: IconId::Close,
                aria_label: "Clear search".to_string(),
                size: ItButtonSize::Sm,
                variant: ItIconButtonVariant::Ghost,
                onclick: move |_| {
                    if let Some(el) = input_el.try_peek().ok().and_then(|g| g.clone()) {
                        focus_mounted(el);
                    }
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
            on_mount: move |evt: MountedEvent| input_el.set(Some(evt.data())),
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
    #[props(optional, into)] aria_describedby: Option<String>,
    #[props(default)] required: bool,
    #[props(optional, into)] error: Option<String>,
    #[props(optional)] rows: Option<usize>,
    #[props(default = Some(true), into)] spellcheck: Option<bool>,
    #[props(default)] disabled: bool,
    #[props(default)] readonly: bool,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
    #[props(optional)] onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let field_ctx = try_use_context::<ItFieldContext>();
    let resolved_id = id.or_else(|| field_ctx.as_ref().map(|c| c.control_id.clone()));
    let is_invalid = error.is_some() || field_ctx.as_ref().is_some_and(|c| c.invalid);
    let is_required = required || field_ctx.as_ref().is_some_and(|c| c.required);
    let err_cls = if is_invalid { "is-error" } else { "" };
    let classes = join_classes(&["it-textarea", err_cls], class.as_deref());
    let err_id = resolved_id
        .as_deref()
        .filter(|_| error.is_some())
        .map(|s| format!("{s}-error"));
    let described_by = aria_describedby
        .or_else(|| err_id.clone())
        .or_else(|| field_ctx.as_ref().and_then(|c| c.described_by.clone()));
    let aria_invalid = is_invalid.then_some("true");

    let field = rsx! {
        textarea {
            id: resolved_id,
            class: "{classes}",
            value: "{value}",
            placeholder: placeholder,
            required: is_required,
            aria_label: aria_label,
            aria_required: is_required.then_some("true"),
            aria_invalid: aria_invalid,
            aria_describedby: described_by,
            rows: rows,
            spellcheck: spellcheck.map(bool_attr),
            disabled: disabled,
            readonly: readonly,
            oninput: move |evt| {
                if let Some(handler) = &oninput {
                    handler.call(evt);
                }
            },
            onkeydown: move |evt| {
                if let Some(handler) = &onkeydown {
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
    #[props(optional, into)] aria_describedby: Option<String>,
    #[props(default)] required: bool,
    #[props(optional, into)] error: Option<String>,
    #[props(default)] disabled: bool,
    #[props(optional)] onchange: Option<EventHandler<FormEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let field_ctx = try_use_context::<ItFieldContext>();
    let resolved_id = id.or_else(|| field_ctx.as_ref().map(|c| c.control_id.clone()));
    let is_invalid = error.is_some() || field_ctx.as_ref().is_some_and(|c| c.invalid);
    let is_required = required || field_ctx.as_ref().is_some_and(|c| c.required);
    let err_cls = if is_invalid { "is-error" } else { "" };
    let classes = join_classes(&["it-select", size.class_name(), err_cls], class.as_deref());
    let wrap_cls = if inline {
        "it-select-wrap is-inline"
    } else {
        "it-select-wrap"
    };
    let err_id = resolved_id
        .as_deref()
        .filter(|_| error.is_some())
        .map(|s| format!("{s}-error"));
    let described_by = aria_describedby
        .or_else(|| err_id.clone())
        .or_else(|| field_ctx.as_ref().and_then(|c| c.described_by.clone()));
    let aria_invalid = is_invalid.then_some("true");

    let control = rsx! {
        div { class: "{wrap_cls}",
            select {
                id: resolved_id,
                class: "{classes}",
                value: "{value}",
                required: is_required,
                aria_label: aria_label,
                aria_required: is_required.then_some("true"),
                aria_invalid: aria_invalid,
                aria_describedby: described_by,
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
