//! Collapsible grouped tool activity accordion (`ItToolActivityGroup`).

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::data::{ItBadge, ItStatusDot, ItTone};
use crate::icon::ItIcon;
use crate::util::{bool_attr, join_classes, next_uid};

/// IntelliJ-style collapsible accordion grouping related [`super::ItToolActivityRow`] items.
#[component]
pub fn ItToolActivityGroup(
    #[props(into)] summary: String,
    #[props(optional, into)] active_subtitle: Option<String>,
    #[props(default)] item_count: usize,
    #[props(default)] is_running: bool,
    #[props(default)] default_expanded: bool,
    #[props(optional)] on_toggle: Option<EventHandler<bool>>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let mut expanded = use_signal(|| default_expanded);
    let body_id = use_hook(|| next_uid("it-tool-group-body"));
    let is_expanded = *expanded.read();
    let subtitle = active_subtitle
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let classes = join_classes(
        &[
            "it-tool-group",
            if is_running { "is-running" } else { "" },
            if is_expanded { "is-expanded" } else { "" },
        ],
        class.as_deref(),
    );
    let badge_tone = if is_running {
        ItTone::Accent
    } else {
        ItTone::Neutral
    };

    rsx! {
        div {
            class: "{classes}",
            "data-it-running": is_running.then_some("true"),
            "data-it-expanded": bool_attr(is_expanded),
            button {
                r#type: "button",
                class: "it-btn is-ghost it-tool-group-head",
                aria_expanded: bool_attr(is_expanded),
                aria_controls: "{body_id}",
                onclick: move |_| {
                    let next = !*expanded.peek();
                    expanded.set(next);
                    if let Some(handler) = &on_toggle {
                        handler.call(next);
                    }
                },
                span { class: "it-tool-group-main",
                    ItIcon {
                        id: IconId::ChevronRight,
                        size: IconSize::Xs,
                        class: "it-tool-group-chevron",
                    }
                    if is_running {
                        ItStatusDot { tone: ItTone::Accent, pulse: true }
                    }
                    span { class: "it-tool-group-summary", "{summary}" }
                    if let Some(sub) = subtitle {
                        span { class: "it-tool-group-sep", aria_hidden: "true", "\u{00B7}" }
                        span { class: "it-tool-group-subtitle", "{sub}" }
                    }
                }
                span { class: "it-tool-group-meta",
                    ItBadge {
                        tone: badge_tone,
                        numeric: true,
                        class: "is-pill".to_string(),
                        "{item_count}"
                    }
                }
            }
            div {
                id: "{body_id}",
                class: "it-tool-group-collapse",
                aria_hidden: (!is_expanded).then_some("true"),
                div {
                    class: "it-tool-group-body",
                    role: "region",
                    aria_label: "{summary}",
                    {children}
                }
            }
        }
    }
}
