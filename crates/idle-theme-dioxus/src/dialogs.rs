//! Wave 2B modal dialog v2 (`ItModal`), `ItConfirmModal`, and `ItInlineConfirm`.

use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::controls_buttons::{
    ItButton, ItButtonSize, ItButtonVariant, ItIconButton, ItIconButtonVariant,
};
use crate::overlays::ItTooltipPlacement;
use crate::tooltip::wrap_optional_tooltip;
use crate::util::join_classes;

/// Standardized max-width tiers for [`ItModal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItModalSize {
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
}

impl ItModalSize {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Sm => "is-sm",
            Self::Md => "is-md",
            Self::Lg => "is-lg",
            Self::Xl => "is-xl",
        }
    }
}

/// Plane 1 opaque modal dialog (`role="dialog"`, `aria-modal="true"`, Escape & focus support).
#[component]
pub fn ItModal(
    #[props(default)] open: bool,
    #[props(into)] heading: String,
    #[props(default)] size: ItModalSize,
    #[props(default = "it-modal-heading".to_string(), into)] heading_id: String,
    #[props(optional, into)] eyebrow: Option<String>,
    #[props(optional, into)] subtitle: Option<String>,
    #[props(default = true)] dismiss_on_scrim: bool,
    #[props(optional)] close_on_backdrop: Option<bool>,
    #[props(optional)] on_close: Option<EventHandler<()>>,
    #[props(optional)] footer: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    if !open {
        return rsx! {};
    }
    let allow_backdrop_close = close_on_backdrop.unwrap_or(dismiss_on_scrim);
    let modal_cls = join_classes(&["it-modal", size.class_name()], class.as_deref());
    let has_title_group = eyebrow.is_some() || subtitle.is_some();
    let subtitle_id = format!("{heading_id}-subtitle");
    let described_by = subtitle.is_some().then_some(subtitle_id.clone());

    rsx! {
        div {
            class: "it-modal-backdrop",
            onclick: move |_| {
                if allow_backdrop_close && let Some(handler) = &on_close {
                    handler.call(());
                }
            },
            div {
                class: "{modal_cls}",
                role: "dialog",
                aria_modal: "true",
                aria_labelledby: "{heading_id}",
                aria_describedby: described_by,
                tabindex: "-1",
                onmounted: move |evt| {
                    spawn(async move {
                        let _ = evt.data().set_focus(true).await;
                    });
                },
                onclick: move |evt| evt.stop_propagation(),
                onkeydown: move |evt| {
                    if matches!(evt.key(), Key::Escape) {
                        evt.stop_propagation();
                        if let Some(handler) = &on_close {
                            handler.call(());
                        }
                    }
                },
                div { class: "it-modal-head",
                    if has_title_group {
                        div { class: "it-modal-title-group",
                            if let Some(eyebrow_text) = eyebrow {
                                span { class: "it-modal-eyebrow", "{eyebrow_text}" }
                            }
                            h2 { id: "{heading_id}", class: "it-card-title", "{heading}" }
                            if let Some(sub_text) = subtitle {
                                p { id: "{subtitle_id}", class: "it-modal-subtitle", "{sub_text}" }
                            }
                        }
                    } else {
                        h2 { id: "{heading_id}", class: "it-card-title", "{heading}" }
                    }
                    if on_close.is_some() {
                        ItIconButton {
                            icon: IconId::Close,
                            aria_label: "Close dialog".to_string(),
                            size: ItButtonSize::Sm,
                            variant: ItIconButtonVariant::Ghost,
                            onclick: move |_| {
                                if let Some(handler) = &on_close {
                                    handler.call(());
                                }
                            },
                        }
                    }
                }
                div { class: "it-modal-body",
                    {children}
                }
                if let Some(foot) = footer {
                    div { class: "it-modal-foot",
                        {foot}
                    }
                }
            }
        }
    }
}

/// Standard or destructive confirmation dialog composing [`ItModal`].
#[component]
pub fn ItConfirmModal(
    #[props(default)] open: bool,
    #[props(into)] title: String,
    #[props(default = "Confirm".to_string(), into)] confirm_label: String,
    #[props(default = "Cancel".to_string(), into)] cancel_label: String,
    #[props(default = ItButtonVariant::Primary)] variant: ItButtonVariant,
    #[props(default)] disabled: bool,
    #[props(optional)] on_confirm: Option<EventHandler<()>>,
    #[props(optional)] on_cancel: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let danger_cls = if matches!(variant, ItButtonVariant::Danger) {
        "is-danger"
    } else {
        ""
    };
    let modal_cls = join_classes(&["it-confirm-modal", danger_cls], class.as_deref());

    rsx! {
        ItModal {
            open: open,
            heading: title,
            size: ItModalSize::Sm,
            heading_id: "it-confirm-modal-heading".to_string(),
            on_close: on_cancel,
            class: Some(modal_cls),
            footer: rsx! {
                div { class: "it-confirm-actions",
                    ItButton {
                        variant: ItButtonVariant::Ghost,
                        onclick: move |_| {
                            if let Some(handler) = &on_cancel {
                                handler.call(());
                            }
                        },
                        "{cancel_label}"
                    }
                    ItButton {
                        variant: variant,
                        disabled: disabled,
                        onclick: move |_| {
                            if !disabled && let Some(handler) = &on_confirm {
                                handler.call(());
                            }
                        },
                        "{confirm_label}"
                    }
                }
            },
            {children}
        }
    }
}

/// Outcome returned by [`ItInlineConfirmState`] transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InlineConfirmOutcome {
    NoOp,
    Armed,
    Cancelled,
    Confirmed,
}

/// Pure two-step state machine for [`ItInlineConfirm`] (`Idle` <-> `Armed`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItInlineConfirmState {
    #[default]
    Idle,
    Armed,
}

impl ItInlineConfirmState {
    /// Initializes state from an explicit `armed` boolean.
    #[must_use]
    pub const fn from_armed(armed: bool) -> Self {
        if armed { Self::Armed } else { Self::Idle }
    }

    /// Returns `true` when the control is currently awaiting confirmation.
    #[must_use]
    pub const fn is_armed(self) -> bool {
        matches!(self, Self::Armed)
    }

    /// Arms the control from `Idle` when enabled.
    pub fn arm(&mut self, disabled: bool) -> InlineConfirmOutcome {
        if disabled || self.is_armed() {
            return InlineConfirmOutcome::NoOp;
        }
        *self = Self::Armed;
        InlineConfirmOutcome::Armed
    }

    /// Confirms and returns to `Idle` from `Armed` when enabled.
    pub fn confirm(&mut self, disabled: bool) -> InlineConfirmOutcome {
        if disabled || !self.is_armed() {
            return InlineConfirmOutcome::NoOp;
        }
        *self = Self::Idle;
        InlineConfirmOutcome::Confirmed
    }

    /// Cancels back to `Idle` from `Armed`.
    pub fn cancel(&mut self) -> InlineConfirmOutcome {
        if !self.is_armed() {
            return InlineConfirmOutcome::NoOp;
        }
        *self = Self::Idle;
        InlineConfirmOutcome::Cancelled
    }

    /// Cancels on Escape only when armed so outer dialogs receive Escape when idle.
    pub fn on_escape(&mut self) -> InlineConfirmOutcome {
        self.cancel()
    }
}

/// Non-blocking two-step inline confirmation control (idle -> armed Confirm/Cancel, Escape cancels).
#[component]
pub fn ItInlineConfirm(
    #[props(into)] label: String,
    #[props(default = "Confirm".to_string(), into)] confirm_label: String,
    #[props(default = "Cancel".to_string(), into)] cancel_label: String,
    #[props(default = ItButtonVariant::Danger)] variant: ItButtonVariant,
    #[props(default = ItButtonSize::Sm)] size: ItButtonSize,
    #[props(default)] disabled: bool,
    #[props(default)] armed: bool,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional)] on_confirm: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let mut state = use_signal(|| ItInlineConfirmState::from_armed(armed && !disabled));
    let mut last_armed = use_signal(|| armed);

    if last_armed
        .try_peek()
        .ok()
        .is_some_and(|prev| *prev != armed)
    {
        last_armed.set(armed);
        state.set(ItInlineConfirmState::from_armed(armed && !disabled));
    } else if disabled && state.try_peek().ok().is_some_and(|s| s.is_armed()) {
        state.set(ItInlineConfirmState::Idle);
    }

    let is_armed = state.read().is_armed();
    let classes = join_classes(
        &[
            "it-inline-confirm",
            if is_armed { "is-armed" } else { "" },
            if disabled { "is-disabled" } else { "" },
        ],
        class.as_deref(),
    );
    let prompt = if label.trim_end().ends_with('?') {
        label.clone()
    } else {
        format!("{label}?")
    };

    let control = rsx! {
        div {
            class: "{classes}",
            role: "group",
            aria_label: "{label}",
            onkeydown: move |evt| {
                if matches!(evt.key(), Key::Escape)
                    && state.write().on_escape() == InlineConfirmOutcome::Cancelled
                {
                    evt.stop_propagation();
                }
            },
            if is_armed {
                span {
                    class: "it-inline-confirm-prompt",
                    role: "status",
                    aria_live: "polite",
                    "{prompt}"
                }
                div { class: "it-inline-confirm-actions",
                    ItButton {
                        variant: variant,
                        size: size,
                        disabled: disabled,
                        onclick: move |_| {
                            if state.write().confirm(disabled) == InlineConfirmOutcome::Confirmed
                                && let Some(handler) = &on_confirm
                            {
                                handler.call(());
                            }
                        },
                        "{confirm_label}"
                    }
                    ItButton {
                        variant: ItButtonVariant::Ghost,
                        size: size,
                        onclick: move |_| {
                            let _ = state.write().cancel();
                        },
                        "{cancel_label}"
                    }
                }
            } else {
                ItButton {
                    variant: variant,
                    size: size,
                    disabled: disabled,
                    onclick: move |_| {
                        let _ = state.write().arm(disabled);
                    },
                    "{label}"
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
