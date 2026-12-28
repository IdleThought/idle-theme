//! Accessible click-to-record keyboard shortcut pill (`ItHotkeyInput`).

use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::overlays::ItTooltipPlacement;
use crate::tooltip::wrap_optional_tooltip;
use crate::util::{bool_attr, focus_mounted, join_classes};

/// Formats a Dioxus keyboard event into a canonical ASCII shortcut string.
///
/// Returns `None` for `Escape`, bare modifier presses, or unrecognized keys.
#[must_use]
pub fn format_dioxus_hotkey(key: &Key, modifiers: Modifiers) -> Option<String> {
    if matches!(
        key,
        Key::Escape | Key::Control | Key::Alt | Key::Shift | Key::Meta
    ) {
        return None;
    }
    let key_label = match key {
        Key::Character(ch) => {
            if ch == " " {
                "Space".to_string()
            } else {
                let trimmed = ch.trim();
                if trimmed.is_empty() {
                    return None;
                }
                trimmed.to_ascii_uppercase()
            }
        }
        Key::Enter => "Enter".to_string(),
        Key::Tab => "Tab".to_string(),
        Key::Backspace => "Backspace".to_string(),
        Key::Delete => "Delete".to_string(),
        Key::Insert => "Insert".to_string(),
        Key::Home => "Home".to_string(),
        Key::End => "End".to_string(),
        Key::PageUp => "PageUp".to_string(),
        Key::PageDown => "PageDown".to_string(),
        Key::ArrowUp => "ArrowUp".to_string(),
        Key::ArrowDown => "ArrowDown".to_string(),
        Key::ArrowLeft => "ArrowLeft".to_string(),
        Key::ArrowRight => "ArrowRight".to_string(),
        Key::F1 => "F1".to_string(),
        Key::F2 => "F2".to_string(),
        Key::F3 => "F3".to_string(),
        Key::F4 => "F4".to_string(),
        Key::F5 => "F5".to_string(),
        Key::F6 => "F6".to_string(),
        Key::F7 => "F7".to_string(),
        Key::F8 => "F8".to_string(),
        Key::F9 => "F9".to_string(),
        Key::F10 => "F10".to_string(),
        Key::F11 => "F11".to_string(),
        Key::F12 => "F12".to_string(),
        _ => return None,
    };

    let mut parts = Vec::with_capacity(5);
    if modifiers.contains(Modifiers::CONTROL) {
        parts.push("Ctrl".to_string());
    }
    if modifiers.contains(Modifiers::ALT) {
        parts.push("Alt".to_string());
    }
    if modifiers.contains(Modifiers::SHIFT) {
        parts.push("Shift".to_string());
    }
    if modifiers.contains(Modifiers::META) {
        parts.push("Meta".to_string());
    }
    parts.push(key_label);
    Some(parts.join("+"))
}

fn split_hotkey_parts(combo: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let bytes = combo.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            if i > start {
                parts.push(&combo[start..i]);
                start = i + 1;
            } else if i + 1 == bytes.len() {
                parts.push("+");
                start = bytes.len();
            }
        }
        i += 1;
    }
    if start < bytes.len() {
        parts.push(&combo[start..]);
    }
    parts
}

/// Click-to-record shortcut pill with `Esc` cancel and canonical `IconId::Close` clear action.
#[component]
pub fn ItHotkeyInput(
    #[props(optional, into)] value: Option<String>,
    #[props(default = "Not set".to_string(), into)] placeholder: String,
    #[props(default = "Press a key...".to_string(), into)] recording_label: String,
    #[props(default = "Keyboard shortcut".to_string(), into)] aria_label: String,
    #[props(default = "Clear shortcut".to_string(), into)] clear_aria_label: String,
    #[props(default)] size: ItButtonSize,
    #[props(default)] recording: bool,
    #[props(default)] disabled: bool,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional)] on_change: Option<EventHandler<Option<String>>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let mut is_recording = use_signal(|| recording && !disabled);
    let mut trigger_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let mut live_msg = use_signal(String::new);
    let mut return_focus = use_signal(|| false);
    let active_rec = *is_recording.read() && !disabled;
    let normalized = value
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let has_value = normalized.is_some();

    let display_text = if active_rec {
        recording_label.clone()
    } else {
        normalized.clone().unwrap_or(placeholder)
    };
    let root_cls = join_classes(
        &[
            "it-hotkey-input",
            size.class_name(),
            if active_rec { "is-recording" } else { "" },
            if disabled { "is-disabled" } else { "" },
        ],
        class.as_deref(),
    );
    let value_cls = if !active_rec && !has_value {
        "it-hotkey-value is-placeholder"
    } else {
        "it-hotkey-value"
    };
    let trigger_aria = if active_rec {
        format!("{aria_label}: {recording_label}")
    } else if let Some(ref bound) = normalized {
        format!("{aria_label}: {bound}")
    } else {
        aria_label.clone()
    };
    let rec_announce = recording_label.clone();

    let control = rsx! {
        div {
            class: "{root_cls}",
            role: "group",
            aria_label: "{aria_label}",
            button {
                r#type: "button",
                class: "it-hotkey-trigger",
                aria_label: "{trigger_aria}",
                aria_pressed: bool_attr(active_rec),
                aria_disabled: disabled.then_some("true"),
                disabled: disabled,
                onmounted: move |evt| {
                    let el = evt.data();
                    trigger_el.set(Some(el.clone()));
                    if *return_focus.peek() {
                        return_focus.set(false);
                        focus_mounted(el);
                    }
                },
                onclick: move |_| {
                    if !disabled {
                        let next = !*is_recording.read();
                        is_recording.set(next);
                        live_msg.set(if next { rec_announce.clone() } else { "Recording cancelled".to_string() });
                    }
                },
                onblur: move |_| {
                    if *is_recording.read() {
                        is_recording.set(false);
                        live_msg.set("Recording cancelled".to_string());
                    }
                },
                onkeydown: move |evt: KeyboardEvent| {
                    if !*is_recording.read() || disabled {
                        return;
                    }
                    let key = evt.key();
                    // Never trap bare Tab/Shift+Tab inside recording (WCAG 2.1.2).
                    if matches!(key, Key::Tab) && !evt.modifiers().contains(Modifiers::CONTROL) && !evt.modifiers().contains(Modifiers::ALT) && !evt.modifiers().contains(Modifiers::META) {
                        is_recording.set(false);
                        live_msg.set("Recording cancelled".to_string());
                        return;
                    }
                    if matches!(key, Key::Escape) {
                        evt.prevent_default();
                        evt.stop_propagation();
                        is_recording.set(false);
                        live_msg.set("Recording cancelled".to_string());
                        return;
                    }
                    if let Some(combo) = format_dioxus_hotkey(&key, evt.modifiers()) {
                        evt.prevent_default();
                        evt.stop_propagation();
                        is_recording.set(false);
                        live_msg.set(format!("Shortcut set to {combo}"));
                        if let Some(handler) = &on_change {
                            handler.call(Some(combo));
                        }
                    }
                },
                span { class: "{value_cls}",
                    if !active_rec && let Some(ref bound) = normalized {
                        for (idx, part) in split_hotkey_parts(bound).into_iter().enumerate() {
                            kbd { key: "{idx}-{part}", class: "it-hotkey-key", "{part}" }
                        }
                    } else {
                        "{display_text}"
                    }
                }
            }
            if has_value && !active_rec && !disabled {
                ItIconButton {
                    icon: IconId::Close,
                    aria_label: clear_aria_label,
                    size: ItButtonSize::Sm,
                    variant: ItIconButtonVariant::Ghost,
                    class: "it-hotkey-clear".to_string(),
                    onclick: move |_| {
                        return_focus.set(true);
                        live_msg.set("Shortcut cleared".to_string());
                        if let Some(el) = trigger_el.try_peek().ok().and_then(|g| g.clone()) {
                            focus_mounted(el);
                        }
                        if let Some(handler) = &on_change {
                            handler.call(None);
                        }
                    },
                }
            }
            span { class: "it-sr-only", role: "status", aria_live: "polite", "{live_msg}" }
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
