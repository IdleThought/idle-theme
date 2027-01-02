//! Accessible `ItSlideToConfirm` Dioxus component backed by [`ItSlideConfirmState`].

use std::rc::Rc;

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::{ItButton, ItButtonSize, ItButtonVariant};
use crate::icon::ItIcon;
use crate::slide_confirm_state::DEFAULT_TRAVEL_PX;
use crate::util::{fmt_pct, focus_mounted, join_classes};

pub use crate::slide_confirm_state::{
    ItSlideConfirmState, ItSlideConfirmVariant, KEYBOARD_HOLD_STEPS, SLIDE_CONFIRM_THRESHOLD,
    SlideConfirmOutcome, SlideKeyAction,
};

const THUMB_WIDTH_PX: f64 = 38.0;

fn map_key(key: &Key) -> SlideKeyAction {
    match key {
        Key::Enter => SlideKeyAction::Enter,
        Key::Character(s) if s == " " => SlideKeyAction::Space,
        Key::ArrowRight => SlideKeyAction::ArrowRight,
        Key::ArrowLeft => SlideKeyAction::ArrowLeft,
        Key::Escape => SlideKeyAction::Escape,
        _ => SlideKeyAction::Other,
    }
}

fn measure_track_travel(data: Rc<MountedData>, mut travel_px: Signal<f64>) {
    spawn(async move {
        if let Ok(rect) = data.get_client_rect().await {
            let usable = (rect.size.width - THUMB_WIDTH_PX).max(40.0);
            if usable.is_finite()
                && let Ok(mut slot) = travel_px.try_write()
            {
                *slot = usable;
            }
        }
    });
}

fn dispatch_outcome(outcome: SlideConfirmOutcome, on_confirm: Option<EventHandler<()>>) {
    if outcome == SlideConfirmOutcome::Confirmed
        && let Some(handler) = on_confirm
    {
        handler.call(());
    }
}

fn sync_props(
    mut state: Signal<ItSlideConfirmState>,
    mut last_confirmed: Signal<bool>,
    reset_gen: u64,
    confirmed: bool,
) {
    let needs_reset = state
        .try_peek()
        .ok()
        .is_some_and(|s| s.reset_gen != reset_gen);
    if needs_reset {
        state.write().sync_reset_gen(reset_gen);
        last_confirmed.set(confirmed);
        if confirmed {
            state.write().sync_external_confirmed(false, true);
        }
    } else if last_confirmed
        .try_peek()
        .ok()
        .is_some_and(|prev| *prev != confirmed)
    {
        let prev = *last_confirmed.peek();
        last_confirmed.set(confirmed);
        state.write().sync_external_confirmed(prev, confirmed);
    }
}

/// High-stakes slide-to-confirm control with `>= 92%` drag threshold, snap-back, and keyboard hold.
#[component]
pub fn ItSlideToConfirm(
    #[props(into)] label: String,
    #[props(optional, into)] confirmed_label: Option<String>,
    #[props(default)] variant: ItSlideConfirmVariant,
    #[props(default)] confirmed: bool,
    #[props(default)] disabled: bool,
    #[props(default)] reset_gen: u64,
    #[props(default)] floating_glass: bool,
    #[props(optional)] on_confirm: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let mut state = use_signal(|| {
        let mut init = ItSlideConfirmState::new(reset_gen);
        if confirmed {
            init.sync_external_confirmed(false, true);
        }
        init
    });
    let last_confirmed = use_signal(|| confirmed);
    let travel_px = use_signal(|| DEFAULT_TRAVEL_PX);
    let mut thumb_el = use_signal(|| Option::<Rc<MountedData>>::None);
    sync_props(state, last_confirmed, reset_gen, confirmed);

    let snap = state.read().clone();
    let is_confirmed = snap.is_confirmed();
    let classes = join_classes(
        &[
            "it-slide-confirm",
            variant.class_name(),
            if is_confirmed { "is-confirmed" } else { "" },
            if snap.is_dragging() {
                "is-dragging"
            } else {
                ""
            },
            if snap.is_armed() { "is-armed" } else { "" },
            if disabled { "is-disabled" } else { "" },
            if floating_glass {
                "is-floating-glass"
            } else {
                ""
            },
        ],
        class.as_deref(),
    );
    let display_label = if is_confirmed {
        confirmed_label.as_deref().unwrap_or(&label)
    } else {
        &label
    };
    let icon = if is_confirmed {
        IconId::Check
    } else {
        IconId::ArrowRight
    };
    let pct_str = fmt_pct(snap.progress_pct());
    let neg_pct = if pct_str == "0" {
        "0".to_string()
    } else {
        format!("-{pct_str}")
    };
    let fill_style = format!("width: {pct_str}%;");
    let thumb_style =
        format!("inset-inline-start: {pct_str}%; transform: translate({neg_pct}%, -50%);");
    let progress_now = snap.progress_int().to_string();
    let value_text = if is_confirmed {
        "Confirmed".to_string()
    } else if snap.progress_int() == 0 {
        "0% — slide or activate to confirm".to_string()
    } else {
        format!("{progress_now}%")
    };
    let show_assist = snap.is_keyboard_armed() && !is_confirmed && !disabled;

    rsx! {
        div {
            class: "{classes}",
            onpointermove: move |evt| {
                let (pid, x) = (evt.data().pointer_id(), evt.data().client_coordinates().x);
                if !state.try_peek().ok().is_some_and(|s| s.would_handle_pointer_move(pid, x, disabled)) {
                    return;
                }
                let outcome = state.write().pointer_move(pid, x, disabled);
                dispatch_outcome(outcome, on_confirm);
            },
            onpointerup: move |evt| {
                let pid = evt.data().pointer_id();
                if !state.try_peek().ok().is_some_and(|s| s.would_handle_pointer_up(pid, disabled)) {
                    return;
                }
                let outcome = state.write().pointer_up(pid, disabled);
                dispatch_outcome(outcome, on_confirm);
            },
            onpointercancel: move |evt| {
                let pid = Some(evt.data().pointer_id());
                if !state.try_peek().ok().is_some_and(|s| s.would_handle_pointer_cancel(pid)) {
                    return;
                }
                state.write().pointer_cancel(pid);
            },
            div {
                class: "it-slide-track",
                onmounted: move |evt| measure_track_travel(evt.data(), travel_px),
                div { class: "it-slide-fill", style: "{fill_style}" }
                button {
                    r#type: "button",
                    role: "slider",
                    class: "it-slide-thumb",
                    style: "{thumb_style}",
                    aria_label: "{display_label}",
                    aria_valuemin: "0",
                    aria_valuemax: "100",
                    aria_valuenow: "{progress_now}",
                    aria_valuetext: "{value_text}",
                    aria_readonly: is_confirmed.then_some("true"),
                    aria_disabled: disabled.then_some("true"),
                    disabled: disabled,
                    onmounted: move |evt| thumb_el.set(Some(evt.data())),
                    onpointerdown: move |evt| {
                        let btn = evt.data().trigger_button();
                        if matches!(btn, Some(MouseButton::Secondary | MouseButton::Auxiliary)) {
                            return;
                        }
                        let (pid, x) = (evt.data().pointer_id(), evt.data().client_coordinates().x);
                        if !state.try_peek().ok().is_some_and(|s| s.would_handle_pointer_down(x, disabled)) {
                            return;
                        }
                        let travel = *travel_px.peek();
                        state.write().pointer_down(pid, x, travel, disabled);
                    },
                    onkeydown: move |evt| {
                        let action = map_key(&evt.key());
                        if !state.try_peek().ok().is_some_and(|s| s.would_handle_key_down(action, disabled)) {
                            return;
                        }
                        let outcome = state.write().key_down(
                            action,
                            evt.data().is_auto_repeating(),
                            disabled,
                        );
                        if !matches!(action, SlideKeyAction::Escape) {
                            evt.prevent_default();
                        } else if outcome == SlideConfirmOutcome::Cancelled {
                            evt.prevent_default();
                            evt.stop_propagation();
                        }
                        dispatch_outcome(outcome, on_confirm);
                    },
                    onkeyup: move |evt| {
                        let action = map_key(&evt.key());
                        if state.try_peek().ok().is_some_and(|s| s.would_handle_key_up(action, disabled)) {
                            state.write().key_up(action, disabled);
                        }
                    },
                    ItIcon { id: icon, size: IconSize::Sm }
                }
                span { class: "it-slide-label", aria_hidden: "true", "{display_label}" }
            }
            if show_assist {
                div { class: "it-slide-assist",
                    span { "Confirm action?" }
                    div { class: "it-btn-group",
                        ItButton {
                            size: ItButtonSize::Sm,
                            variant: ItButtonVariant::Ghost,
                            onclick: move |_| {
                                state.write().cancel();
                                if let Some(el) = thumb_el.try_peek().ok().and_then(|g| g.clone()) {
                                    focus_mounted(el);
                                }
                            },
                            "Cancel"
                        }
                        ItButton {
                            size: ItButtonSize::Sm,
                            variant: variant.confirm_button_variant(),
                            onclick: move |_| {
                                let outcome = state.write().confirm_keyboard_assist(disabled);
                                dispatch_outcome(outcome, on_confirm);
                            },
                            "Confirm"
                        }
                    }
                }
            }
            span {
                class: "it-sr-only",
                role: "status",
                aria_live: "polite",
                "{snap.announcement()}"
            }
        }
    }
}
