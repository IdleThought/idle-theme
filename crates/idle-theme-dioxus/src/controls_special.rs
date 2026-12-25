//! Category C (Part 3) — High-stakes slide-to-confirm and polarity-aware color picker.

use core::fmt::Write as _;

use dioxus::prelude::*;
use idle_theme_core::{
    BUILTIN_SWATCHES, HexColor, ThemeKind, evaluate_accent_meter, resolve_swatch_id,
};
use idle_theme_icons::{IconId, IconSize};

use crate::icon::ItIcon;
use crate::provider::try_use_it_theme;
use crate::util::{bool_attr, join_classes};

/// Visual tone variants for [`ItSlideToConfirm`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItSlideConfirmVariant {
    #[default]
    Default,
    Danger,
}

impl ItSlideConfirmVariant {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Danger => "is-danger",
        }
    }
}

/// High-stakes confirmation track supporting keyboard Space/Enter confirmation.
#[component]
pub fn ItSlideToConfirm(
    #[props(into)] label: String,
    #[props(default)] variant: ItSlideConfirmVariant,
    #[props(default)] confirmed: bool,
    #[props(default)] disabled: bool,
    #[props(optional)] on_confirm: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let confirmed_cls = if confirmed { "is-confirmed" } else { "" };
    let classes = join_classes(
        &["it-slide-confirm", variant.class_name(), confirmed_cls],
        class.as_deref(),
    );
    let icon = if confirmed {
        IconId::Check
    } else {
        IconId::ArrowRight
    };
    let progress_now = if confirmed { "100" } else { "0" };

    rsx! {
        div { class: "{classes}",
            div { class: "it-slide-track",
                button {
                    r#type: "button",
                    role: "slider",
                    class: "it-slide-thumb",
                    aria_label: "{label}",
                    aria_valuemin: "0",
                    aria_valuemax: "100",
                    aria_valuenow: "{progress_now}",
                    aria_disabled: disabled.then_some("true"),
                    disabled: disabled,
                    onkeydown: move |evt| {
                        if !disabled
                            && !confirmed
                            && matches!(evt.key(), Key::Enter)
                            && let Some(handler) = &on_confirm
                        {
                            handler.call(());
                        }
                    },
                    onclick: move |_| {
                        if !disabled && !confirmed && let Some(handler) = &on_confirm {
                            handler.call(());
                        }
                    },
                    ItIcon { id: icon, size: IconSize::Sm }
                }
                span { class: "it-slide-label", "{label}" }
            }
        }
    }
}

/// Polarity-aware 11-swatch accent picker with custom hex input and optional WCAG meter.
#[component]
pub fn ItColorPicker(
    #[props(optional, into)] selected_swatch_id: Option<String>,
    #[props(optional)] custom_hex: Option<HexColor>,
    #[props(optional)] kind: Option<ThemeKind>,
    #[props(optional)] surface_bg: Option<HexColor>,
    #[props(default)] compact: bool,
    #[props(optional)] on_select_swatch: Option<EventHandler<Option<String>>>,
    #[props(optional)] on_change_hex: Option<EventHandler<String>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let ctx = try_use_it_theme();
    let effective_kind = kind
        .or_else(|| ctx.as_ref().map(|c| c.resolved.kind))
        .unwrap_or(ThemeKind::Dark);
    let swatch_css = build_swatch_stylesheet(effective_kind);
    let selected_id = selected_swatch_id.as_deref().and_then(resolve_swatch_id);
    let default_selected = selected_id.is_none() && custom_hex.is_none();
    let hex_value = custom_hex.map(|hex| hex.to_hex_string());
    let active_accent = custom_hex
        .or_else(|| selected_id.map(|id| id.swatch().color_for_kind(effective_kind)))
        .or_else(|| {
            ctx.as_ref()
                .map(|c| c.resolved.effective_palette.accent_primary)
        });
    let classes = join_classes(&["it-color-picker"], class.as_deref());

    rsx! {
        div {
            class: "{classes}",
            "data-it-density": compact.then_some("compact"),
            style { "{swatch_css}" }
            div {
                class: "it-swatch-grid",
                role: "radiogroup",
                aria_label: "Accent color swatches",
                button {
                    r#type: "button",
                    role: "radio",
                    class: if default_selected { "it-swatch-btn is-selected" } else { "it-swatch-btn" },
                    aria_label: "Theme Default",
                    aria_checked: bool_attr(default_selected),
                    onclick: move |_| {
                        if let Some(handler) = &on_select_swatch {
                            handler.call(None);
                        }
                    },
                    span { "Default" }
                }
                for swatch in BUILTIN_SWATCHES {
                    {
                        let is_selected = selected_id == Some(swatch.id) && custom_hex.is_none();
                        let slug = swatch.id.as_str();
                        let slug_owned = slug.to_string();
                        let btn_cls = if is_selected {
                            "it-swatch-btn is-selected"
                        } else {
                            "it-swatch-btn"
                        };
                        rsx! {
                            button {
                                key: "{slug}",
                                r#type: "button",
                                role: "radio",
                                class: "{btn_cls}",
                                aria_label: "{swatch.name}",
                                aria_checked: bool_attr(is_selected),
                                "data-it-swatch": "{slug}",
                                onclick: move |_| {
                                    if let Some(handler) = &on_select_swatch {
                                        handler.call(Some(slug_owned.clone()));
                                    }
                                },
                                span { class: "it-swatch-dot" }
                            }
                        }
                    }
                }
                input {
                    r#type: "color",
                    class: "it-color-input",
                    aria_label: "Custom accent color",
                    value: hex_value.clone(),
                    oninput: move |evt| {
                        if let Some(handler) = &on_change_hex {
                            handler.call(evt.value());
                        }
                    },
                }
                input {
                    r#type: "text",
                    class: "it-input it-color-hex",
                    aria_label: "Custom accent hex value",
                    placeholder: "Theme default",
                    value: hex_value.unwrap_or_default(),
                    oninput: move |evt| {
                        if let Some(handler) = &on_change_hex {
                            handler.call(evt.value());
                        }
                    },
                }
            }
            if let (Some(surface), Some(accent)) = (surface_bg, active_accent) {
                {
                    let meter = evaluate_accent_meter(accent.as_rgb(), surface.as_rgb());
                    let on_surface = meter.on_surface.rounded_ratio();
                    let on_accent = meter.ink_on_accent.rounded_ratio();
                    let surface_grade = meter.on_surface.grade.as_str();
                    let ink_grade = meter.ink_on_accent.grade.as_str();
                    rsx! {
                        div { class: "it-wcag-meter",
                            div { class: "it-wcag-pair it-num",
                                span { "Surface vs Accent" }
                                span { "{on_surface:.2}:1 {surface_grade}" }
                            }
                            div { class: "it-wcag-pair it-num",
                                span { "Ink vs Accent" }
                                span { "{on_accent:.2}:1 {ink_grade}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn build_swatch_stylesheet(kind: ThemeKind) -> String {
    let mut css = String::with_capacity(768);
    for swatch in BUILTIN_SWATCHES {
        let color = swatch.color_for_kind(kind);
        let _ = writeln!(
            css,
            ".it-color-picker [data-it-swatch=\"{}\"] .it-swatch-dot {{ background: {color}; }}",
            swatch.id.as_str()
        );
    }
    css
}
