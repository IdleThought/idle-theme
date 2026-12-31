//! Multi-line prompt composer with attachments and Send/Stop swap (`ItPromptComposer`).

use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::controls_buttons::{
    ItButton, ItButtonSize, ItButtonVariant, ItIconButton, ItIconButtonVariant,
};
use crate::controls_inputs::ItTextarea;
use crate::feedback::{ItSpinner, ItSpinnerSize};
use crate::signal::ItChip;
use crate::util::join_classes;

/// Attachment chip queued inside [`ItPromptComposer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItComposerAttachment {
    /// Stable identifier passed to `on_remove_attachment`.
    pub id: String,
    /// Display filename or label.
    pub label: String,
    /// Optional human-readable file size.
    pub size_label: Option<String>,
    /// Canonical icon rendered on the chip.
    pub icon: IconId,
    /// Renders an inline spinner while uploading when `true`.
    pub uploading: bool,
}

/// Keyboard submission mode for [`ItPromptComposer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItComposerSubmitMode {
    #[default]
    CtrlEnter,
    Enter,
}

fn is_submit_key(evt: &KeyboardEvent, mode: ItComposerSubmitMode) -> bool {
    if !matches!(evt.key(), Key::Enter) {
        return false;
    }
    let mods = evt.modifiers();
    match mode {
        ItComposerSubmitMode::CtrlEnter => {
            mods.contains(Modifiers::CONTROL) || mods.contains(Modifiers::META)
        }
        ItComposerSubmitMode::Enter => {
            !mods.contains(Modifiers::SHIFT)
                && !mods.contains(Modifiers::ALT)
                && !mods.contains(Modifiers::CONTROL)
                && !mods.contains(Modifiers::META)
        }
    }
}

/// Multi-line prompt composer with attachment strip, submit mode, and Send/Stop action swap.
#[component]
pub fn ItPromptComposer(
    #[props(default, into)] value: String,
    #[props(optional)] reset_gen: Option<u64>,
    #[props(default = "Describe the next milestone or feedback...".to_string(), into)]
    placeholder: String,
    #[props(default)] attachments: Vec<ItComposerAttachment>,
    #[props(default)] submit_mode: ItComposerSubmitMode,
    #[props(default)] busy: bool,
    #[props(default)] disabled: bool,
    #[props(default)] can_attach: bool,
    #[props(default = "Send".to_string(), into)] send_label: String,
    #[props(default = "Stop".to_string(), into)] stop_label: String,
    #[props(optional, into)] hint: Option<String>,
    #[props(optional)] leading_controls: Option<Element>,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
    #[props(optional)] on_submit: Option<EventHandler<()>>,
    #[props(optional)] on_stop: Option<EventHandler<()>>,
    #[props(optional)] on_attach: Option<EventHandler<()>>,
    #[props(optional)] on_remove_attachment: Option<EventHandler<String>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-composer"], class.as_deref());
    let has_attachments = !attachments.is_empty();
    let send_disabled = disabled || value.trim().is_empty();

    rsx! {
        div { class: "{classes}", role: "group", aria_label: "Prompt composer",
            if has_attachments {
                div { class: "it-composer-attachments",
                    for att in attachments {
                        {
                            let att_id = att.id.clone();
                            let chip_text = match att.size_label {
                                Some(ref sz) => format!("{} ({sz})", att.label),
                                None => att.label.clone(),
                            };
                            let remove_label = format!("Remove {}", att.label);
                            let trailing = if att.uploading {
                                Some(rsx! {
                                    ItSpinner { size: ItSpinnerSize::Sm, aria_label: "Uploading".to_string() }
                                })
                            } else if on_remove_attachment.is_some() && !disabled {
                                Some(rsx! {
                                    ItIconButton {
                                        icon: IconId::Close,
                                        aria_label: remove_label,
                                        size: ItButtonSize::Sm,
                                        variant: ItIconButtonVariant::Ghost,
                                        onclick: move |_| {
                                            if let Some(handler) = &on_remove_attachment {
                                                handler.call(att_id.clone());
                                            }
                                        },
                                    }
                                })
                            } else {
                                None
                            };
                            rsx! {
                                ItChip {
                                    key: "{att.id}",
                                    label: chip_text,
                                    leading_icon: att.icon,
                                    interactive: false,
                                    trailing: trailing,
                                }
                            }
                        }
                    }
                }
            }
            div { class: "it-composer-input",
                ItTextarea {
                    value: value,
                    reset_gen: reset_gen,
                    placeholder: placeholder,
                    aria_label: "Prompt input".to_string(),
                    rows: 3,
                    disabled: disabled,
                    oninput: oninput,
                    onkeydown: move |evt: KeyboardEvent| {
                        // Never intercept bare Tab/Shift+Tab (WCAG 2.1.2).
                        if matches!(evt.key(), Key::Tab) || disabled || busy {
                            return;
                        }
                        if is_submit_key(&evt, submit_mode) && !send_disabled {
                            evt.prevent_default();
                            if let Some(handler) = &on_submit {
                                handler.call(());
                            }
                        }
                    },
                }
            }
            div { class: "it-composer-bar",
                div { class: "it-composer-controls",
                    if can_attach {
                        ItIconButton {
                            icon: IconId::Paperclip,
                            aria_label: "Attach file".to_string(),
                            size: ItButtonSize::Sm,
                            variant: ItIconButtonVariant::Ghost,
                            disabled: disabled,
                            onclick: move |_| {
                                if !disabled && let Some(handler) = &on_attach {
                                    handler.call(());
                                }
                            },
                        }
                    }
                    if let Some(controls) = leading_controls {
                        {controls}
                    }
                    if let Some(ref text) = hint {
                        span { class: "it-composer-hint it-num", "{text}" }
                    }
                }
                div { class: "it-composer-actions",
                    if busy {
                        ItButton {
                            variant: ItButtonVariant::Danger,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Stop,
                            onclick: move |_| {
                                if let Some(handler) = &on_stop {
                                    handler.call(());
                                }
                            },
                            "{stop_label}"
                        }
                    } else {
                        ItButton {
                            variant: ItButtonVariant::Primary,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Send,
                            disabled: send_disabled,
                            onclick: move |_| {
                                if !send_disabled && let Some(handler) = &on_submit {
                                    handler.call(());
                                }
                            },
                            "{send_label}"
                        }
                    }
                }
            }
        }
    }
}
