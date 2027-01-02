//! Category C (Part 3) — High-stakes slide-to-confirm and polarity-aware color picker.

use core::fmt::Write as _;

use std::rc::Rc;
use std::sync::OnceLock;

use dioxus::prelude::*;
use idle_theme_core::{
    BUILTIN_SWATCHES, HexColor, ThemeKind, evaluate_accent_meter, resolve_swatch_id,
};

use crate::provider::try_use_it_theme_kind_and_accent;
use crate::util::{RovingMove, bool_attr, focus_mounted, join_classes, roving_next_index};

pub use crate::slide_confirm::{
    ItSlideConfirmState, ItSlideConfirmVariant, ItSlideToConfirm, KEYBOARD_HOLD_STEPS,
    SLIDE_CONFIRM_THRESHOLD, SlideConfirmOutcome, SlideKeyAction,
};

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
    let ctx_pair = try_use_it_theme_kind_and_accent();
    let effective_kind = kind
        .or_else(|| ctx_pair.map(|(k, _)| k))
        .unwrap_or(ThemeKind::Dark);
    let selected_id = selected_swatch_id.as_deref().and_then(resolve_swatch_id);
    let default_selected = selected_id.is_none() && custom_hex.is_none();
    let hex_value = custom_hex.map(|hex| hex.to_hex_string());
    let active_accent = custom_hex
        .or_else(|| selected_id.map(|id| id.swatch().color_for_kind(effective_kind)))
        .or_else(|| ctx_pair.map(|(_, accent)| accent));
    let classes = join_classes(&["it-color-picker"], class.as_deref());
    let mut swatch_els = use_signal(Vec::<(usize, Rc<MountedData>)>::new);
    let active_idx = selected_id
        .and_then(|sid| BUILTIN_SWATCHES.iter().position(|s| s.id == sid))
        .map(|i| i + 1)
        .unwrap_or(0);
    let total_swatches = BUILTIN_SWATCHES.len() + 1;
    let on_swatch_key = move |cur: usize, evt: KeyboardEvent| {
        let mv = match evt.key() {
            Key::ArrowRight | Key::ArrowDown => Some(RovingMove::Next),
            Key::ArrowLeft | Key::ArrowUp => Some(RovingMove::Prev),
            Key::Home => Some(RovingMove::First),
            Key::End => Some(RovingMove::Last),
            _ => None,
        };
        if let Some(m) = mv {
            evt.prevent_default();
            let slots = vec![(); total_swatches];
            if let Some(next_idx) = roving_next_index(&slots, Some(cur), m, |_| false) {
                if let Some((_, el)) = swatch_els
                    .try_peek()
                    .ok()
                    .and_then(|v| v.iter().find(|x| x.0 == next_idx).cloned())
                {
                    focus_mounted(el);
                }
                if let Some(handler) = &on_select_swatch {
                    let next_id = next_idx
                        .checked_sub(1)
                        .map(|i| BUILTIN_SWATCHES[i].id.as_str().to_string());
                    handler.call(next_id);
                }
            }
        }
    };

    rsx! {
        div {
            class: "{classes}",
            "data-it-density": compact.then_some("compact"),
            SwatchStylesheet { kind: effective_kind }
            div { class: "it-swatch-grid",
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
                        tabindex: if active_idx == 0 { "0" } else { "-1" },
                        onmounted: move |evt| {
                            if let Ok(mut v) = swatch_els.try_write() { v.retain(|x| x.0 != 0); v.push((0, evt.data())); }
                        },
                        onkeydown: move |evt| on_swatch_key(0, evt),
                        onclick: move |_| {
                            if let Some(handler) = &on_select_swatch {
                                handler.call(None);
                            }
                        },
                        span { "Default" }
                    }
                    for (idx, swatch) in BUILTIN_SWATCHES.iter().enumerate() {
                        {
                            let slot = idx + 1;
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
                                    tabindex: if active_idx == slot { "0" } else { "-1" },
                                    "data-it-swatch": "{slug}",
                                    onmounted: move |evt| {
                                        if let Ok(mut v) = swatch_els.try_write() { v.retain(|x| x.0 != slot); v.push((slot, evt.data())); }
                                    },
                                    onkeydown: move |evt| on_swatch_key(slot, evt),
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

#[component]
fn SwatchStylesheet(kind: ThemeKind) -> Element {
    let css = cached_swatch_stylesheet(kind);
    rsx! {
        style { "{css}" }
    }
}

fn cached_swatch_stylesheet(kind: ThemeKind) -> &'static str {
    static DARK: OnceLock<String> = OnceLock::new();
    static LIGHT: OnceLock<String> = OnceLock::new();
    match kind {
        ThemeKind::Dark => DARK.get_or_init(|| build_swatch_stylesheet(ThemeKind::Dark)),
        ThemeKind::Light => LIGHT.get_or_init(|| build_swatch_stylesheet(ThemeKind::Light)),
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
