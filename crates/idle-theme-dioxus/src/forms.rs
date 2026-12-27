//! Wave 2A form layout primitives: `ItField`, `ItSettingRow`, and `ItFormGrid`.

use dioxus::prelude::*;

use crate::overlays::ItInfoTip;
use crate::util::join_classes;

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
    let err_cls = if error.is_some() { "is-error" } else { "" };
    let classes = join_classes(&["it-field", err_cls], class.as_deref());
    let err_id = for_id
        .as_deref()
        .filter(|_| error.is_some())
        .map(|id| format!("{id}-error"));

    rsx! {
        div { class: "{classes}",
            div { class: "it-field-label-row",
                label {
                    class: "it-field-label",
                    r#for: for_id,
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
                p { class: "it-field-hint", "{hint_text}" }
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
            aria_disabled: disabled.then_some("true"),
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
