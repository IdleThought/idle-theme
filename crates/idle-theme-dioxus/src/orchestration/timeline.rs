//! Scrollable multi-agent conversation transcript container (`ItConversationTimeline`).

use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::controls_buttons::{ItButton, ItButtonSize, ItButtonVariant};
use crate::data::{ItBadge, ItTone};
use crate::util::{bool_attr, join_classes};

/// Scroll-following behavior for [`ItConversationTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItTimelineJumpMode {
    #[default]
    AutoFollowBottom,
    PinnedPosition,
}

/// Vertical transcript container with keyboard scrollability and jump-to-latest control.
#[component]
pub fn ItConversationTimeline(
    #[props(default)] jump_mode: ItTimelineJumpMode,
    #[props(default)] show_jump_to_latest: bool,
    #[props(default = 0)] unseen_count: usize,
    #[props(default = "Conversation transcript".to_string(), into)] aria_label: String,
    #[props(optional)] empty: Option<Element>,
    #[props(optional)] on_jump_to_latest: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-timeline"], class.as_deref());
    let auto_follow = matches!(jump_mode, ItTimelineJumpMode::AutoFollowBottom);

    rsx! {
        div {
            class: "{classes}",
            "data-it-auto-scroll": bool_attr(auto_follow),
            div {
                class: "it-timeline-scroll",
                role: "log",
                aria_label: "{aria_label}",
                tabindex: "0",
                if let Some(empty_el) = empty {
                    {empty_el}
                } else {
                    div { class: "it-timeline-track",
                        {children}
                    }
                }
            }
            if show_jump_to_latest {
                ItButton {
                    variant: ItButtonVariant::Default,
                    size: ItButtonSize::Sm,
                    leading_icon: IconId::ArrowDown,
                    class: "it-timeline-jump-btn".to_string(),
                    onclick: move |_| {
                        if let Some(handler) = &on_jump_to_latest {
                            handler.call(());
                        }
                    },
                    span { "Latest" }
                    if unseen_count > 0 {
                        ItBadge { tone: ItTone::Accent, numeric: true, "{unseen_count}" }
                    }
                }
            }
        }
    }
}
