//! Category D (Part 2) — Chart frame, media/viewport container frame, and log console.

use dioxus::prelude::*;

use crate::data::{ItBadge, ItTone};
use crate::util::join_classes;

/// Legend item paired with a canonical `--it-series-1..8` swatch dot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItChartLegendItem {
    /// Series display label.
    pub label: String,
    /// Canonical series slot (`1..=8`).
    pub series_slot: u8,
}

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

/// Shared wrapper frame for app-domain SVGs (`data-it-chart="true"`).
#[component]
pub fn ItChartFrame(
    #[props(optional, into)] heading: Option<String>,
    #[props(default)] legend: Vec<ItChartLegendItem>,
    #[props(optional, into)] yaxis_label: Option<String>,
    #[props(optional, into)] hover_readout: Option<String>,
    #[props(optional)] empty: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-chart-frame"], class.as_deref());
    let has_head = heading.is_some() || !legend.is_empty();

    rsx! {
        section { class: "{classes}",
            if has_head {
                div { class: "it-chart-head",
                    if let Some(text) = heading {
                        h3 { class: "it-card-title", "{text}" }
                    }
                    if !legend.is_empty() {
                        div { class: "it-chart-legend",
                            for (idx, item) in legend.into_iter().enumerate() {
                                {
                                    let slot = item.series_slot.clamp(1, 8).to_string();
                                    rsx! {
                                        span { key: "{idx}", class: "it-chart-legend-item",
                                            span {
                                                class: "it-dot",
                                                "data-it-series": "{slot}",
                                                aria_hidden: "true",
                                            }
                                            span { "{item.label}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "it-chart-canvas", "data-it-chart": "true",
                if let Some(yaxis) = yaxis_label {
                    span { class: "it-chart-yaxis it-num", "{yaxis}" }
                }
                if let Some(readout) = hover_readout {
                    span { class: "it-chart-hover-pill it-num", "{readout}" }
                }
                if let Some(empty_el) = empty {
                    {empty_el}
                } else {
                    {children}
                }
            }
        }
    }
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

/// Monospace severity-badged log console using `column-reverse` auto-scroll order.
#[component]
pub fn ItLogConsole(
    entries: Vec<ItLogEntry>,
    #[props(optional)] toolbar: Option<Element>,
    #[props(default)] live: bool,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-console"], class.as_deref());
    rsx! {
        section { class: "{classes}",
            if let Some(tb) = toolbar {
                div { class: "it-console-toolbar",
                    {tb}
                }
            }
            div {
                class: "it-console-list",
                role: "log",
                aria_live: if live { "polite" } else { "off" },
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

const fn severity_label(tone: ItTone) -> &'static str {
    match tone {
        ItTone::Danger => "ERROR",
        ItTone::Warn => "WARN",
        ItTone::Safe => "OK",
        ItTone::Info | ItTone::Accent => "INFO",
        ItTone::Neutral | ItTone::Muted => "LOG",
    }
}
