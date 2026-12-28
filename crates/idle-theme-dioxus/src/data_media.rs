//! Category D (Part 2) — Media/viewport container frame and log console (with chart re-exports).

use dioxus::prelude::*;

use crate::data::{ItBadge, ItTone};
use crate::util::{bool_attr, join_classes};

pub use crate::charts::{ItChartFrame, ItChartLegendItem};

/// Structured row rendered inside [`ItLogConsole`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItLogEntry {
    /// Monospace timestamp string.
    pub timestamp: String,
    /// Severity tone controlling badge color.
    pub severity: ItTone,
    /// Subsystem / source label.
    pub source: String,
    /// Log message text.
    pub message: String,
}

/// Crisp zero-blur container frame for media players or embedded viewports.
#[component]
pub fn ItMediaFrame(
    #[props(optional, into)] heading: Option<String>,
    #[props(optional)] status: Option<Element>,
    #[props(optional)] actions: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-media-frame"], class.as_deref());
    let has_head = heading.is_some() || status.is_some() || actions.is_some();

    rsx! {
        section {
            class: "{classes}",
            "data-it-glass": "crisp",
            if has_head {
                div { class: "it-media-frame-head",
                    div { class: "it-topbar-zone",
                        if let Some(text) = heading {
                            h3 { class: "it-card-title", "{text}" }
                        }
                        if let Some(status_el) = status {
                            {status_el}
                        }
                    }
                    if let Some(action_nodes) = actions {
                        div { class: "it-btn-group",
                            {action_nodes}
                        }
                    }
                }
            }
            div { class: "it-media-frame-viewport",
                {children}
            }
        }
    }
}

/// Monospace severity-badged log console with optional `auto_scroll` flag and empty-state slot.
#[component]
pub fn ItLogConsole(
    entries: Vec<ItLogEntry>,
    #[props(optional)] toolbar: Option<Element>,
    #[props(default)] live: bool,
    #[props(default = true)] auto_scroll: bool,
    #[props(optional)] empty: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-console"], class.as_deref());
    let is_empty = entries.is_empty();
    rsx! {
        section {
            class: "{classes}",
            "data-it-auto-scroll": bool_attr(auto_scroll),
            if let Some(tb) = toolbar {
                div { class: "it-console-toolbar",
                    {tb}
                }
            }
            div {
                class: "it-console-list",
                role: "log",
                aria_label: "Log output",
                aria_live: if live { "polite" } else { "off" },
                tabindex: "0",
                if is_empty {
                    if let Some(empty_el) = empty {
                        div { class: "it-console-empty",
                            {empty_el}
                        }
                    }
                } else {
                    for (idx, entry) in entries.into_iter().enumerate() {
                        div { key: "{idx}", class: "it-console-row",
                            span { class: "it-num", "{entry.timestamp}" }
                            ItBadge { tone: entry.severity, uppercase: true, "{severity_label(entry.severity)}" }
                            span { "{entry.source}" }
                            span { "{entry.message}" }
                        }
                    }
                }
            }
        }
    }
}

const fn severity_label(tone: ItTone) -> &'static str {
    match tone {
        ItTone::Danger => "ERROR",
        ItTone::Warn => "WARN",
        ItTone::Safe => "OK",
        ItTone::Info | ItTone::Accent => "INFO",
        ItTone::Neutral | ItTone::Muted => "LOG",
    }
}
