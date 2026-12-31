//! View 3 specimens for badges, progress, composable table, chart chrome v2, and log console v2.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItCard, ItChartFrame, ItChartLegend,
    ItChartLegendEntry, ItChartYAxis, ItEmptyState, ItKeyValueItem, ItKeyValueStrip, ItLogConsole,
    ItLogEntry, ItProgressBar, ItProgressSegment, ItProgressSize, ItSegmented, ItSegmentedOption,
    ItSortHeader, ItStatusDot, ItSwitch, ItTable, ItTableAlign, ItTableEmptyRow, ItTone,
};
use idle_theme_icons::IconId;

use crate::views::gallery::GalleryControls;

const SERVICE_ROWS: &[(&str, &str, u32, &str)] = &[
    ("alpha", "Alpha Relay", 14, "Healthy"),
    ("beta", "Beta Worker", 42, "Degraded"),
    ("gamma", "Gamma Store", 9, "Healthy"),
];

const SERIES_POINTS: [&str; 3] = [
    "0,58 50,44 100,48 150,24 200,30 250,14 300,20",
    "0,64 50,56 100,42 150,38 200,34 250,28 300,22",
    "0,50 50,52 100,46 150,40 200,44 250,36 300,32",
];

/// Status dots, 7 badge tones, progress bars, and key-value strip showcase (`Data & Media`).
#[component]
pub fn BadgesAndProgressCard() -> Element {
    let tones = [
        (ItTone::Neutral, "Neutral", false, false, false),
        (ItTone::Accent, "Accent", false, false, false),
        (ItTone::Safe, "Safe Live", true, true, true),
        (ItTone::Warn, "Warn", true, false, false),
        (ItTone::Danger, "Danger", true, true, false),
        (ItTone::Info, "Info", false, false, false),
        (ItTone::Muted, "Muted", false, false, false),
    ];
    let kv_items = vec![
        kv("Region", "us-east-1", false),
        kv("RTT", "12.40 ms", true),
        kv("Uptime", "99.98%", true),
        kv("Peers", "42", true),
    ];

    rsx! {
        div { class: "studio-gallery-grid-wide",
            ItCard { heading: "ItStatusDot & ItBadge (7 Tones)".to_string(),
                div { class: "studio-stack-sm",
                    div { class: "studio-gallery-row",
                        ItStatusDot { tone: ItTone::Safe, pulse: true, aria_label: "Online".to_string() }
                        ItStatusDot { tone: ItTone::Warn, aria_label: "Warning".to_string() }
                        ItStatusDot { tone: ItTone::Danger, aria_label: "Error".to_string() }
                        ItStatusDot { tone: ItTone::Info, aria_label: "Syncing".to_string() }
                        ItStatusDot { tone: ItTone::Muted, aria_label: "Offline".to_string() }
                    }
                    div { class: "studio-gallery-row",
                        for (tone, label, dot, pulse, live) in tones {
                            ItBadge {
                                key: "{label}",
                                tone,
                                leading_dot: dot,
                                pulse,
                                live,
                                uppercase: live,
                                "{label}"
                            }
                        }
                    }
                }
            }
            ItCard { heading: "ItProgressBar & ItKeyValueStrip".to_string(),
                div { class: "studio-stack-sm",
                    ItProgressBar { value_pct: 68.0, size: ItProgressSize::Sm, tone: ItTone::Accent, aria_label: "Small progress".to_string() }
                    ItProgressBar { value_pct: 82.0, size: ItProgressSize::Md, tone: ItTone::Safe, aria_label: "Medium progress".to_string() }
                    ItProgressBar { indeterminate: true, size: ItProgressSize::Sm, tone: ItTone::Info, aria_label: "Indeterminate progress".to_string() }
                    ItProgressBar {
                        size: ItProgressSize::Lg,
                        aria_label: "Multi-segment capacity".to_string(),
                        segments: vec![
                            ItProgressSegment { pct: 45.0, tone: ItTone::Safe },
                            ItProgressSegment { pct: 25.0, tone: ItTone::Accent },
                            ItProgressSegment { pct: 15.0, tone: ItTone::Warn },
                            ItProgressSegment { pct: 10.0, tone: ItTone::Danger },
                        ],
                    }
                    ItKeyValueStrip { items: kv_items }
                }
            }
        }
    }
}

/// Composable `ItTable`, `ItChartFrame` v2, and `ItLogConsole` v2 specimens.
#[component]
pub fn ComposableDataCards(controls: GalleryControls) -> Element {
    rsx! {
        div { class: "studio-stack-md",
            ComposableTableCard { controls }
            ChartV2Card {}
            LogConsoleV2Card {}
        }
    }
}

#[component]
fn ComposableTableCard(controls: GalleryControls) -> Element {
    let mut sort_col = use_signal(|| "name".to_string());
    let mut sort_desc = use_signal(|| false);
    let mut show_empty = use_signal(|| false);

    let active_col = sort_col.read().clone();
    let desc = *sort_desc.read();
    let mut rows: Vec<_> = SERVICE_ROWS.to_vec();
    rows.sort_by(|a, b| {
        let ord = if active_col == "latency" {
            a.2.cmp(&b.2)
        } else {
            a.1.cmp(b.1)
        };
        if desc { ord.reverse() } else { ord }
    });

    let mut toggle_sort = move |col: &str| {
        if *sort_col.peek() == col {
            let next = !*sort_desc.peek();
            sort_desc.set(next);
        } else {
            sort_col.set(col.to_string());
            sort_desc.set(false);
        }
    };

    rsx! {
        ItCard {
            heading: "Composable ItTable, ItSortHeader & ItTableEmptyRow".to_string(),
            actions: rsx! {
                ItSwitch {
                    checked: *show_empty.read(),
                    label: "Empty".to_string(),
                    on_toggle: move |v| show_empty.set(v),
                }
            },
            ItTable {
                sticky_header: true,
                compact: true,
                striped: true,
                aria_label: "Composable services table".to_string(),
                thead {
                    tr {
                        ItSortHeader {
                            label: "Service".to_string(),
                            active: active_col == "name",
                            descending: active_col == "name" && desc,
                            tooltip: "Sort by service name".to_string(),
                            onclick: move |_| toggle_sort("name"),
                        }
                        ItSortHeader {
                            label: "Latency (ms)".to_string(),
                            active: active_col == "latency",
                            descending: active_col == "latency" && desc,
                            align: ItTableAlign::Right,
                            onclick: move |_| toggle_sort("latency"),
                        }
                        th { scope: "col", "Status" }
                        th { scope: "col", "Action" }
                    }
                }
                tbody {
                    if *show_empty.read() {
                        ItTableEmptyRow {
                            colspan: 4,
                            message: "No services match active filters.".to_string(),
                            icon: IconId::Search,
                            ItButton {
                                size: ItButtonSize::Sm,
                                variant: ItButtonVariant::Ghost,
                                onclick: move |_| show_empty.set(false),
                                "Restore Rows"
                            }
                        }
                    } else {
                        for (id, name, latency, status) in rows {
                            tr { key: "{id}",
                                td { "{name}" }
                                td { class: "it-num is-align-right", "{latency}" }
                                td {
                                    ItBadge {
                                        tone: if status == "Healthy" { ItTone::Safe } else { ItTone::Warn },
                                        leading_dot: true,
                                        "{status}"
                                    }
                                }
                                td {
                                    ItButton {
                                        size: ItButtonSize::Sm,
                                        variant: ItButtonVariant::Ghost,
                                        disabled: controls.disabled,
                                        "Inspect"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ChartV2Card() -> Element {
    let mut mode = use_signal(|| "live".to_string());
    let mut visible = use_signal(|| vec![true, true, true]);
    let vis_snap = visible.read().clone();
    let mode_now = mode.read().clone();
    let entries = vec![
        ItChartLegendEntry::series("Primary", 1)
            .value("14.2ms")
            .active(vis_snap.first().copied().unwrap_or(true)),
        ItChartLegendEntry::series("Baseline", 2)
            .dashed(true)
            .value("18.0ms")
            .active(vis_snap.get(1).copied().unwrap_or(true)),
        ItChartLegendEntry::series("Target", 3)
            .value("12.0ms")
            .active(vis_snap.get(2).copied().unwrap_or(true)),
    ];

    rsx! {
        ItCard { heading: "ItChartFrame v2, ItChartLegend & ItChartYAxis".to_string(),
            ItChartFrame {
                title: "Service Latency".to_string(),
                subtitle: "Toggle legend chips or switch Live / Loading / Empty states.".to_string(),
                loading: mode_now == "loading",
                is_empty: mode_now == "empty",
                empty_message: "No telemetry window selected".to_string(),
                actions: rsx! {
                    ItSegmented {
                        size: ItButtonSize::Sm,
                        options: vec![
                            ItSegmentedOption::new("live", "Live"),
                            ItSegmentedOption::new("loading", "Loading"),
                            ItSegmentedOption::new("empty", "Empty"),
                        ],
                        value: mode_now,
                        aria_label: "Chart frame state".to_string(),
                        on_change: move |v| mode.set(v),
                    }
                },
                legend_slot: rsx! {
                    ItChartLegend {
                        items: entries,
                        compact: true,
                        on_toggle: move |idx: usize| {
                            let mut next = visible.write();
                            if let Some(flag) = next.get_mut(idx) {
                                *flag = !*flag;
                            }
                        },
                    }
                },
                yaxis: rsx! {
                    ItChartYAxis {
                        labels: vec!["60".to_string(), "30".to_string(), "0".to_string()],
                        align: ItTableAlign::Right,
                        compact: true,
                    }
                },
                hover_slot: rsx! {
                    div { class: "it-chart-hover-card",
                        span { "t=14:20" }
                        span { "p95 14.2ms" }
                    }
                },
                svg {
                    class: "it-chart-svg",
                    "data-it-chart": "true",
                    role: "img",
                    "aria-label": "Composable latency chart",
                    view_box: "0 0 300 72",
                    line { class: "it-chart-gridline is-major", x1: "0", y1: "16", x2: "300", y2: "16" }
                    line { class: "it-chart-gridline is-dashed", x1: "0", y1: "40", x2: "300", y2: "40" }
                    line { class: "it-chart-crosshair", x1: "150", y1: "0", x2: "150", y2: "72" }
                    if vis_snap.first().copied().unwrap_or(true) {
                        polygon {
                            class: "it-chart-area",
                            "data-it-series": "1",
                            points: "0,72 0,58 50,44 100,48 150,24 200,30 250,14 300,20 300,72",
                        }
                    }
                    for (idx, pts) in SERIES_POINTS.iter().enumerate() {
                        if vis_snap.get(idx).copied().unwrap_or(true) {
                            polyline {
                                key: "composable-s-{idx}",
                                class: if idx == 1 { "it-chart-line is-dashed" } else { "it-chart-line" },
                                "data-it-series": "{idx + 1}",
                                points: *pts,
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn LogConsoleV2Card() -> Element {
    let mut auto_scroll = use_signal(|| true);
    let mut show_empty = use_signal(|| false);
    let entries = if *show_empty.read() {
        Vec::new()
    } else {
        vec![
            ItLogEntry {
                timestamp: "14:20:01".to_string(),
                severity: ItTone::Safe,
                source: "bridge".to_string(),
                message: "Exported 8 TS artifacts.".to_string(),
            },
            ItLogEntry {
                timestamp: "14:20:04".to_string(),
                severity: ItTone::Info,
                source: "studio".to_string(),
                message: "Composable console mounted.".to_string(),
            },
        ]
    };

    rsx! {
        ItCard { heading: "ItLogConsole v2 (auto_scroll & empty slot)".to_string(),
            ItLogConsole {
                entries,
                live: true,
                auto_scroll: *auto_scroll.read(),
                toolbar: rsx! {
                    div { class: "studio-gallery-row",
                        ItSwitch {
                            checked: *auto_scroll.read(),
                            label: "Auto-scroll".to_string(),
                            on_toggle: move |v| auto_scroll.set(v),
                        }
                        ItSwitch {
                            checked: *show_empty.read(),
                            label: "Empty".to_string(),
                            on_toggle: move |v| show_empty.set(v),
                        }
                    }
                },
                empty: rsx! {
                    ItEmptyState {
                        icon: IconId::Terminal,
                        heading: "Console buffer empty".to_string(),
                        description: "Disable Empty to inspect live entries.".to_string(),
                    }
                },
            }
        }
    }
}

fn kv(key: &str, value: &str, numeric: bool) -> ItKeyValueItem {
    ItKeyValueItem {
        key: key.into(),
        value: value.into(),
        numeric,
    }
}
