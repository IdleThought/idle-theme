//! Wave 2A form layout primitives: `ItField`, `ItSettingRow`, and `ItFormGrid`.

use dioxus::prelude::*;

use crate::overlays::ItInfoTip;
use crate::util::{join_classes, next_uid};

/// Context shared from [`ItField`] so child inputs inherit `id`, `aria-describedby`, `aria-invalid`, and `aria-required`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ItFieldContext {
    pub control_id: String,
    pub described_by: Option<String>,
    pub invalid: bool,
    pub required: bool,
}

/// Labeled form field wrapper with optional inline InfoTip, required marker, hint, and error.
#[component]
pub fn ItField(
    #[props(into)] label: String,
    #[props(optional, into)] for_id: Option<String>,
    #[props(optional, into)] hint: Option<String>,
    #[props(optional, into)] error: Option<String>,
    #[props(optional, into)] info: Option<String>,
    #[props(default)] required: bool,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let auto_id = use_hook(|| next_uid("it-field"));
    let resolved_id = for_id.filter(|s| !s.trim().is_empty()).unwrap_or(auto_id);
    let err_cls = if error.is_some() { "is-error" } else { "" };
    let classes = join_classes(&["it-field", err_cls], class.as_deref());
    let hint_id = hint.as_ref().map(|_| format!("{resolved_id}-hint"));
    let err_id = error.as_ref().map(|_| format!("{resolved_id}-error"));
    let mut ids = Vec::with_capacity(2);
    if let Some(ref h) = hint_id {
        ids.push(h.as_str());
    }
    if let Some(ref e) = err_id {
        ids.push(e.as_str());
    }
    let described_by = (!ids.is_empty()).then(|| ids.join(" "));
    let _field_ctx = use_context_provider(|| ItFieldContext {
        control_id: resolved_id.clone(),
        described_by,
        invalid: error.is_some(),
        required,
    });

    rsx! {
        div { class: "{classes}",
            div { class: "it-field-label-row",
                label {
                    class: "it-field-label",
                    r#for: "{resolved_id}",
                    "{label}"
                    if required {
                        span { class: "it-field-required", aria_hidden: "true", "*" }
                    }
                }
                if let Some(tip) = info {
                    ItInfoTip { content: tip, aria_label: format!("Info: {label}") }
                }
            }
            {children}
            if let Some(hint_text) = hint {
                p { id: hint_id, class: "it-field-hint", "{hint_text}" }
            }
            if let Some(err_text) = error {
                p { id: err_id, class: "it-field-error", role: "alert", "{err_text}" }
            }
        }
    }
}

/// Horizontal settings row pairing a left label/description/InfoTip with a right-aligned control slot.
#[component]
pub fn ItSettingRow(
    #[props(into)] label: String,
    #[props(optional, into)] description: Option<String>,
    #[props(optional, into)] info: Option<String>,
    #[props(default)] disabled: bool,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let disabled_cls = if disabled { "is-disabled" } else { "" };
    let classes = join_classes(&["it-setting-row", disabled_cls], class.as_deref());

    rsx! {
        div {
            class: "{classes}",
            div { class: "it-setting-row-copy",
                div { class: "it-setting-row-title",
                    span { class: "it-setting-row-label", "{label}" }
                    if let Some(tip) = info {
                        ItInfoTip { content: tip, aria_label: format!("Info: {label}") }
                    }
                }
                if let Some(desc) = description {
                    p { class: "it-setting-row-desc", "{desc}" }
                }
            }
            div { class: "it-setting-row-control",
                {children}
            }
        }
    }
}

/// Responsive CSS grid container for form fields (`columns` clamped to `1..=4`, default `2`).
#[component]
pub fn ItFormGrid(
    #[props(default = 2)] columns: u8,
    #[props(default)] compact: bool,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let clamped = columns.clamp(1, 4).to_string();
    let compact_cls = if compact { "is-compact" } else { "" };
    let classes = join_classes(&["it-form-grid", compact_cls], class.as_deref());

    rsx! {
        div {
            class: "{classes}",
            "data-it-cols": "{clamped}",
            {children}
        }
    }
}
