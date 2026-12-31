//! Max-height expandable preview tile (`ItExpandablePreview`) with soft bottom gradient fade.

use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::icon::ItIcon;
use crate::util::{bool_attr, join_classes, next_uid};

/// Returns `true` when `content_height_px` exceeds the collapsed height limit.
#[must_use]
pub fn preview_content_overflows(content_height_px: f64, max_collapsed_height_px: u32) -> bool {
    let limit = f64::from(max_collapsed_height_px.max(48));
    content_height_px.is_finite() && content_height_px > limit + 1.0
}

fn measure_overflow(
    viewport_el: Signal<Option<Rc<MountedData>>>,
    mut measured_overflow: Signal<bool>,
    limit_px: u32,
) {
    let Some(el) = viewport_el.try_peek().ok().and_then(|g| g.clone()) else {
        return;
    };
    spawn(async move {
        let height = if let Ok(size) = el.get_scroll_size().await {
            size.height
        } else if let Ok(rect) = el.get_client_rect().await {
            rect.size.height
        } else {
            return;
        };
        let next = preview_content_overflows(height, limit_px);
        if measured_overflow
            .try_peek()
            .ok()
            .is_some_and(|g| *g != next)
            && let Ok(mut g) = measured_overflow.try_write()
        {
            *g = next;
        }
    });
}

/// Collapsible preview wrapper clipping tall plans, specs, or agent responses with a gradient fade.
///
/// Short content fitting within `max_collapsed_height_px` renders cleanly with no fade or toggle.
#[component]
pub fn ItExpandablePreview(
    #[props(default = 280)] max_collapsed_height_px: u32,
    #[props(default)] default_expanded: bool,
    #[props(optional, into)] title: Option<String>,
    #[props(optional)] badge: Option<Element>,
    #[props(default = "Show full response".to_string(), into)] expand_label: String,
    #[props(default = "Collapse".to_string(), into)] collapse_label: String,
    #[props(optional, into)] content_key: Option<String>,
    #[props(optional)] force_overflow: Option<bool>,
    #[props(optional)] on_toggle: Option<EventHandler<bool>>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let limit_px = max_collapsed_height_px.max(48);
    let mut expanded = use_signal(|| default_expanded);
    let mut viewport_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let measured_overflow = use_signal(|| false);
    let mut last_key = use_signal(|| (content_key.clone(), limit_px));
    let content_id = use_hook(|| next_uid("it-expandable-content"));

    let cur_key = (content_key, limit_px);
    if *last_key.peek() != cur_key {
        last_key.set(cur_key);
        if force_overflow.is_none() {
            measure_overflow(viewport_el, measured_overflow, limit_px);
        }
    }

    let is_expanded = *expanded.read();
    let overflows = force_overflow.unwrap_or(*measured_overflow.read());
    let has_head = title.is_some() || badge.is_some();
    let classes = join_classes(
        &[
            "it-expandable-preview",
            if is_expanded { "is-expanded" } else { "" },
            if overflows { "has-overflow" } else { "" },
        ],
        class.as_deref(),
    );
    let limit_style = format!("--it-preview-limit: {limit_px};");

    rsx! {
        section {
            class: "{classes}",
            style: "{limit_style}",
            "data-it-expanded": bool_attr(is_expanded),
            "data-it-overflow": bool_attr(overflows),
            if has_head {
                div { class: "it-expandable-head",
                    if let Some(ref heading) = title {
                        span { class: "it-expandable-title", "{heading}" }
                    }
                    if let Some(badge_el) = badge {
                        span { class: "it-expandable-badge", {badge_el} }
                    }
                }
            }
            div {
                class: "it-expandable-viewport",
                onmounted: move |evt| {
                    viewport_el.set(Some(evt.data()));
                    if force_overflow.is_none() {
                        measure_overflow(viewport_el, measured_overflow, limit_px);
                    }
                },
                div {
                    id: "{content_id}",
                    class: "it-expandable-content",
                    onresize: move |_| {
                        if force_overflow.is_none() {
                            measure_overflow(viewport_el, measured_overflow, limit_px);
                        }
                    },
                    {children}
                }
                if !is_expanded && overflows {
                    div { class: "it-expandable-fade",
                        button {
                            r#type: "button",
                            class: "it-btn is-sm is-pill it-expandable-toggle",
                            aria_expanded: "false",
                            aria_controls: "{content_id}",
                            onclick: move |_| {
                                expanded.set(true);
                                if let Some(handler) = &on_toggle {
                                    handler.call(true);
                                }
                                if force_overflow.is_none() {
                                    measure_overflow(viewport_el, measured_overflow, limit_px);
                                }
                            },
                            ItIcon { id: IconId::ChevronDown, size: IconSize::Xs }
                            span { "{expand_label}" }
                        }
                    }
                }
            }
            if is_expanded && overflows {
                div { class: "it-expandable-foot",
                    button {
                        r#type: "button",
                        class: "it-btn is-sm is-pill it-expandable-toggle",
                        aria_expanded: "true",
                        aria_controls: "{content_id}",
                        onclick: move |_| {
                            expanded.set(false);
                            if let Some(handler) = &on_toggle {
                                handler.call(false);
                            }
                        },
                        ItIcon { id: IconId::ChevronUp, size: IconSize::Xs }
                        span { "{collapse_label}" }
                    }
                }
            }
        }
    }
}
