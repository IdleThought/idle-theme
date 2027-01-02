//! Smart sticky auto-scroll container (`ItAutoScrollPane`) with zero `unsafe` and zero `eval`.

use dioxus::prelude::*;
use idle_theme_icons::IconId;

pub use super::auto_scroll_runtime::AUTO_SCROLL_RUNTIME_JS;
use super::auto_scroll_runtime::AutoScrollRuntimeScript;
use crate::controls_buttons::{ItButton, ItButtonSize, ItButtonVariant};
use crate::data::{ItBadge, ItTone};
use crate::util::{bool_attr, join_classes, next_uid};

/// Default bottom distance (`> 64px` on upward scroll) required to detach sticky auto-scroll.
pub const DEFAULT_STICKY_THRESHOLD_PX: f64 = 64.0;

/// Default bottom proximity (`<= 48px`) that re-attaches sticky auto-scroll.
pub const DEFAULT_REATTACH_THRESHOLD_PX: f64 = 48.0;

/// Returns the effective re-attach threshold, capped at `detach_threshold_px` and
/// [`DEFAULT_REATTACH_THRESHOLD_PX`].
#[must_use]
pub fn effective_reattach_threshold_px(detach_threshold_px: f64) -> f64 {
    if detach_threshold_px.is_finite() {
        detach_threshold_px.clamp(0.0, DEFAULT_REATTACH_THRESHOLD_PX)
    } else {
        DEFAULT_REATTACH_THRESHOLD_PX
    }
}

/// Returns `true` when the viewport actually overflows vertically (`scroll_height > client_height + 1px`).
#[must_use]
pub fn scroll_pane_overflows(client_height: f64, scroll_height: f64) -> bool {
    client_height.is_finite() && scroll_height.is_finite() && (scroll_height - client_height) > 1.0
}

/// Returns `true` only when auto-scroll is enabled, detached (`!stick_to_bottom`), and overflowing.
#[must_use]
pub fn should_show_jump_to_latest(
    enabled: bool,
    stick_to_bottom: bool,
    client_height: f64,
    scroll_height: f64,
) -> bool {
    enabled && !stick_to_bottom && scroll_pane_overflows(client_height, scroll_height)
}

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
///
/// Detaches only when `scroll_top` actually decreased and distance from bottom exceeds the detach
/// threshold (`> 64px` by default) — never solely because `scroll_height` grew. Re-attaches when
/// not scrolling upward and distance from bottom is within the re-attach threshold (`<= 48px`).
#[must_use]
pub fn next_scroll_paused_state(
    scroll_top: f64,
    prev_scroll_top: f64,
    client_height: f64,
    scroll_height: f64,
    threshold_px: f64,
    programmatic: bool,
) -> Option<bool> {
    if !scroll_top.is_finite() || !client_height.is_finite() || !scroll_height.is_finite() {
        return None;
    }
    if !scroll_pane_overflows(client_height, scroll_height) {
        return Some(false);
    }
    let safe_detach = if threshold_px.is_finite() {
        threshold_px.max(0.0)
    } else {
        DEFAULT_STICKY_THRESHOLD_PX
    };
    let safe_reattach = effective_reattach_threshold_px(safe_detach);
    let decreased = prev_scroll_top.is_finite() && scroll_top < prev_scroll_top - 0.5;
    if !decreased && is_near_scroll_bottom(scroll_top, client_height, scroll_height, safe_reattach)
    {
        return Some(false);
    }
    if programmatic {
        return None;
    }
    (decreased && !is_near_scroll_bottom(scroll_top, client_height, scroll_height, safe_detach))
        .then_some(true)
}

/// Scrollable stream container that tracks persistent per-element `stickToBottom` state, follows
/// content growth and `scroll_key` updates via `MutationObserver` + `ResizeObserver` +
/// `requestAnimationFrame`, detaches only on active upward scrolling, and shows a floating
/// `Jump to latest` pill only when detached and overflowing.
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
    let viewport_id = use_hook(|| next_uid("it-auto-scroll-vp"));
    let mut paused = use_signal(|| initial_paused);
    let mut prev_scroll_top = use_signal(|| 0.0f64);
    let mut jump_seq = use_signal(|| 0u64);

    let detach_px = if sticky_threshold_px.is_finite() {
        sticky_threshold_px.max(0.0)
    } else {
        DEFAULT_STICKY_THRESHOLD_PX
    };
    let reattach_px = effective_reattach_threshold_px(detach_px);
    // Deliberately derived from props rather than reading `paused` so Rust re-renders never
    // overwrite live DOM attributes managed by `AUTO_SCROLL_RUNTIME_JS`.
    let initial_jump_visible = enabled && initial_paused;
    let jump_seq_now = *jump_seq.read();

    rsx! {
        div {
            class: "{classes}",
            "data-it-auto-scroll": bool_attr(enabled && !initial_paused),
            "data-it-scroll-paused": bool_attr(initial_paused),
            "data-it-scroll-jump-visible": bool_attr(initial_jump_visible),
            "data-it-scroll-key": "{scroll_key}",
            "data-it-scroll-enabled": bool_attr(enabled),
            "data-it-scroll-smooth": bool_attr(smooth),
            "data-it-scroll-detach-px": "{detach_px}",
            "data-it-scroll-reattach-px": "{reattach_px}",
            "data-it-scroll-initial-paused": bool_attr(initial_paused),
            "data-it-scroll-jump-seq": "{jump_seq_now}",
            div {
                id: "{viewport_id}",
                class: "it-auto-scroll-viewport",
                "data-it-auto-scroll-viewport": "true",
                role: "log",
                aria_label: "{aria_label}",
                tabindex: "0",
                onscroll: move |evt: Event<ScrollData>| {
                    let data = evt.data();
                    let top = data.scroll_top();
                    let client_h = f64::from(data.client_height());
                    let scroll_h = f64::from(data.scroll_height());
                    let prev = *prev_scroll_top.peek();
                    if (top - prev).abs() > f64::EPSILON {
                        prev_scroll_top.set(top);
                    }
                    if let Some(next_paused) = next_scroll_paused_state(
                        top,
                        prev,
                        client_h,
                        scroll_h,
                        detach_px,
                        false,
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
            div {
                class: "it-auto-scroll-jump-wrap",
                hidden: !initial_jump_visible,
                ItButton {
                    variant: ItButtonVariant::Default,
                    size: ItButtonSize::Sm,
                    leading_icon: IconId::ChevronDown,
                    class: "it-auto-scroll-jump-btn".to_string(),
                    onclick: move |_| {
                        let was_paused = *paused.peek();
                        paused.set(false);
                        let next_seq = jump_seq.peek().wrapping_add(1).max(1);
                        jump_seq.set(next_seq);
                        if was_paused && let Some(handler) = &on_paused_change {
                            handler.call(false);
                        }
                        if let Some(handler) = &on_jump_to_latest {
                            handler.call(());
                        }
                    },
                    span { "{jump_label}" }
                    if unseen_count > 0 {
                        ItBadge { tone: ItTone::Accent, numeric: true, "{unseen_count}" }
                    }
                }
            }
            AutoScrollRuntimeScript {}
        }
    }
}
