//! Smart sticky auto-scroll container (`ItAutoScrollPane`) with zero `unsafe` and zero `eval`.

use std::rc::Rc;

use dioxus::html::geometry::PixelsVector2D;
use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::controls_buttons::{ItButton, ItButtonSize, ItButtonVariant};
use crate::data::{ItBadge, ItTone};
use crate::tooltip_timer::sleep_ms;
use crate::util::{bool_attr, join_classes};

/// Default bottom proximity threshold (`<= 64px`) keeping sticky auto-scroll engaged.
pub const DEFAULT_STICKY_THRESHOLD_PX: f64 = 64.0;

/// Returns `true` when the viewport scroll position is within `threshold_px` of the bottom.
#[must_use]
pub fn is_near_scroll_bottom(
    scroll_top: f64,
    client_height: f64,
    scroll_height: f64,
    threshold_px: f64,
) -> bool {
    if !scroll_top.is_finite() || !client_height.is_finite() || !scroll_height.is_finite() {
        return true;
    }
    let max_scroll = (scroll_height - client_height).max(0.0);
    let clamped_top = scroll_top.max(0.0);
    let safe_threshold = if threshold_px.is_finite() {
        threshold_px.max(0.0)
    } else {
        DEFAULT_STICKY_THRESHOLD_PX
    };
    (max_scroll - clamped_top) <= safe_threshold
}

/// Resolves whether manual scroll telemetry should pause (`Some(true)`), resume (`Some(false)`),
/// or leave the current auto-scroll state untouched (`None`).
#[must_use]
pub fn next_scroll_paused_state(
    scroll_top: f64,
    prev_scroll_top: f64,
    client_height: f64,
    scroll_height: f64,
    threshold_px: f64,
    programmatic: bool,
) -> Option<bool> {
    if is_near_scroll_bottom(scroll_top, client_height, scroll_height, threshold_px) {
        return Some(false);
    }
    if programmatic {
        return None;
    }
    (scroll_top < prev_scroll_top).then_some(true)
}

fn trigger_scroll_to_bottom(
    viewport_el: Signal<Option<Rc<MountedData>>>,
    mut programmatic_seq: Signal<u64>,
    smooth: bool,
) {
    let Some(el) = viewport_el.try_peek().ok().and_then(|g| g.clone()) else {
        return;
    };
    let my_seq = programmatic_seq
        .try_write()
        .ok()
        .map(|mut g| {
            *g = g.wrapping_add(1).max(1);
            *g
        })
        .unwrap_or(0);
    spawn(async move {
        if let (Ok(size), Ok(rect)) = (el.get_scroll_size().await, el.get_client_rect().await) {
            let target_y = (size.height - rect.size.height).max(0.0);
            let behavior = if smooth {
                ScrollBehavior::Smooth
            } else {
                ScrollBehavior::Instant
            };
            let _ = el
                .scroll(PixelsVector2D::new(0.0, target_y), behavior)
                .await;
        }
        sleep_ms(350).await;
        if programmatic_seq
            .try_peek()
            .ok()
            .is_some_and(|g| *g == my_seq)
            && let Ok(mut g) = programmatic_seq.try_write()
        {
            *g = 0;
        }
    });
}

/// Scrollable stream container that follows `scroll_key` updates while near the bottom, pauses
/// when the user scrolls up, and shows a floating `Jump to latest` pill button.
#[component]
pub fn ItAutoScrollPane(
    #[props(default, into)] scroll_key: String,
    #[props(default = true)] enabled: bool,
    #[props(default = true)] smooth: bool,
    #[props(default = DEFAULT_STICKY_THRESHOLD_PX)] sticky_threshold_px: f64,
    #[props(default)] initial_paused: bool,
    #[props(default = 0)] unseen_count: usize,
    #[props(default = "Jump to latest".to_string(), into)] jump_label: String,
    #[props(default = "Live stream".to_string(), into)] aria_label: String,
    #[props(optional)] on_paused_change: Option<EventHandler<bool>>,
    #[props(optional)] on_jump_to_latest: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-auto-scroll"], class.as_deref());
    let mut viewport_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let mut paused = use_signal(|| initial_paused);
    let mut prev_scroll_top = use_signal(|| 0.0f64);
    let mut last_key = use_signal(|| scroll_key.clone());
    let programmatic_seq = use_signal(|| 0u64);

    if *last_key.peek() != scroll_key {
        last_key.set(scroll_key.clone());
        if enabled && !*paused.peek() {
            trigger_scroll_to_bottom(viewport_el, programmatic_seq, smooth);
        }
    }

    let is_paused = *paused.read();
    let show_jump = enabled && is_paused;

    rsx! {
        div {
            class: "{classes}",
            "data-it-auto-scroll": bool_attr(enabled && !is_paused),
            "data-it-scroll-paused": bool_attr(is_paused),
            "data-it-scroll-key": "{scroll_key}",
            div {
                class: "it-auto-scroll-viewport",
                role: "log",
                aria_label: "{aria_label}",
                tabindex: "0",
                onmounted: move |evt| {
                    viewport_el.set(Some(evt.data()));
                    if enabled && !*paused.peek() {
                        trigger_scroll_to_bottom(viewport_el, programmatic_seq, false);
                    }
                },
                onscroll: move |evt: Event<ScrollData>| {
                    let data = evt.data();
                    let top = data.scroll_top();
                    let client_h = f64::from(data.client_height());
                    let scroll_h = f64::from(data.scroll_height());
                    let prev = *prev_scroll_top.peek();
                    prev_scroll_top.set(top);
                    let programmatic = programmatic_seq.try_peek().ok().is_some_and(|g| *g != 0);
                    if let Some(next_paused) = next_scroll_paused_state(
                        top,
                        prev,
                        client_h,
                        scroll_h,
                        sticky_threshold_px,
                        programmatic,
                    ) && next_paused != *paused.peek()
                    {
                        paused.set(next_paused);
                        if let Some(handler) = &on_paused_change {
                            handler.call(next_paused);
                        }
                    }
                },
                div { class: "it-auto-scroll-content",
                    {children}
                }
            }
            if show_jump {
                div { class: "it-auto-scroll-jump-wrap",
                    ItButton {
                        variant: ItButtonVariant::Default,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::ChevronDown,
                        class: "it-auto-scroll-jump-btn".to_string(),
                        onclick: move |_| {
                            let was_paused = *paused.peek();
                            paused.set(false);
                            if was_paused && let Some(handler) = &on_paused_change {
                                handler.call(false);
                            }
                            if let Some(handler) = &on_jump_to_latest {
                                handler.call(());
                            }
                            trigger_scroll_to_bottom(viewport_el, programmatic_seq, smooth);
                        },
                        span { "{jump_label}" }
                        if unseen_count > 0 {
                            ItBadge { tone: ItTone::Accent, numeric: true, "{unseen_count}" }
                        }
                    }
                }
            }
        }
    }
}
