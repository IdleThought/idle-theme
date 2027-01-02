//! View 3 specimens for Category D (`Data & Media` — all 19 canonical manifest components).

use std::collections::BTreeSet;

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItCard, ItCardVariant, ItEmptyState,
    ItIconButton, ItIconButtonVariant, ItList, ItListRow, ItLogConsole, ItLogEntry, ItMediaFrame,
    ItSegmented, ItSegmentedOption, ItSortHeader, ItSwitch, ItTable, ItTableAlign, ItTableEmptyRow,
    ItTone,
};
use idle_theme_icons::IconId;

use crate::views::gallery::GalleryControls;
use crate::views::gallery_data_composable::{
    BadgesAndProgressCard, ComposableChartCard, MarkdownShowcaseCard, SignalEntitiesCard,
    StatusRowShowcaseCard,
};

/// Sample service row used by the Gallery composable table specimen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GalleryServiceRow {
    pub id: &'static str,
    pub name: &'static str,
    pub status: &'static str,
    pub latency_ms: u32,
    pub throughput: u32,
    pub detail: &'static str,
}

const SAMPLE_ROWS: &[GalleryServiceRow] = &[
    GalleryServiceRow {
        id: "gw",
        name: "Relay Gateway",
        status: "Healthy",
        latency_ms: 12,
        throughput: 1480,
        detail: "us-east | TLS 1.3",
    },
    GalleryServiceRow {
        id: "idx",
        name: "Token Indexer",
        status: "Degraded",
        latency_ms: 38,
        throughput: 620,
        detail: "Queue 14 | scaling",
    },
    GalleryServiceRow {
        id: "syn",
        name: "Room Sync",
        status: "Healthy",
        latency_ms: 9,
        throughput: 2140,
        detail: "Mesh OK | 0 drops",
    },
];

/// Computes the next `(sort_key, descending)` state on header click (`Asc -> Desc -> None`).
#[must_use]
pub fn next_table_sort(
    current_key: Option<&str>,
    current_desc: bool,
    clicked: &str,
) -> (Option<String>, bool) {
    if current_key != Some(clicked) {
        return (Some(clicked.to_string()), false);
    }
    if !current_desc {
        (Some(clicked.to_string()), true)
    } else {
        (None, false)
    }
}

/// Returns [`GalleryServiceRow`] records sorted according to `(sort_key, descending)`.
#[must_use]
pub fn sorted_gallery_services(sort_key: Option<&str>, descending: bool) -> Vec<GalleryServiceRow> {
    let mut records = SAMPLE_ROWS.to_vec();
    if let Some(key) = sort_key {
        records.sort_by(|a, b| {
            let ord = match key {
                "status" => a.status.cmp(b.status),
                "latency" => a.latency_ms.cmp(&b.latency_ms),
                "throughput" => a.throughput.cmp(&b.throughput),
                _ => a.name.cmp(b.name),
            };
            if descending { ord.reverse() } else { ord }
        });
    }
    records
}

/// Category D — Composable table, list, dots, badges, progress, kv strip, chart, media, log console,
/// signal entities (`ItLevelMeter`/`ItAvatar`/`ItChip`), `ItStatusRow`, and `ItMarkdownView`.
#[component]
pub fn DataMediaSection(
    controls: GalleryControls,
    init_sort_key: Option<String>,
    init_sort_desc: bool,
    init_expanded: bool,
    init_table_empty: bool,
) -> Element {
    rsx! {
        div { class: "studio-stack-md",
            ItCard {
                variant: ItCardVariant::Plain,
                heading: "Data & Media".to_string(),
                subtitle: "Composable sortable/expandable table, list rows, status dots, badges, progress bars, key-value strip, chart frame, media frame, log console, signal meters, status rows, and Markdown view.".to_string(),
                TableAndListCard { controls, init_sort_key, init_sort_desc, init_expanded, init_table_empty }
                BadgesAndProgressCard {}
                SignalEntitiesCard { controls }
                ComposableChartCard {}
                MediaAndConsoleCard { controls }
                StatusRowShowcaseCard { controls }
                MarkdownShowcaseCard {}
            }
        }
    }
}

#[component]
fn TableAndListCard(
    controls: GalleryControls,
    init_sort_key: Option<String>,
    init_sort_desc: bool,
    init_expanded: bool,
    init_table_empty: bool,
) -> Element {
    let mut sort_key = use_signal(move || init_sort_key.clone());
    let mut sort_desc = use_signal(move || init_sort_desc);
    let mut show_empty = use_signal(move || init_table_empty);
    let mut expanded = use_signal(move || {
        let mut set = BTreeSet::new();
        if init_expanded {
            set.insert("gw".to_string());
        }
        set
    });
    let mut active_list_row = use_signal(|| 0usize);

    let key_now = sort_key.read().clone();
    let desc_now = *sort_desc.read();
    let rows = sorted_gallery_services(key_now.as_deref(), desc_now);
    let list_items = [
        (
            "Primary Stream",
            "1080p60 | low latency",
            ItTone::Safe,
            "Live",
        ),
        ("Telemetry Bus", "200ms poll", ItTone::Info, "Active"),
        ("Archive Node", "Snapshot pending", ItTone::Warn, "Idle"),
    ];

    let mut toggle_sort = move |clicked: &str| {
        let (next_k, next_d) =
            next_table_sort(sort_key.read().as_deref(), *sort_desc.read(), clicked);
        sort_key.set(next_k);
        sort_desc.set(next_d);
    };

    rsx! {
        div { class: "studio-gallery-grid-wide",
            ItCard {
                heading: "ItTable, ItSortHeader & ItTableEmptyRow".to_string(),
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
                                active: key_now.as_deref() == Some("service"),
                                descending: key_now.as_deref() == Some("service") && desc_now,
                                tooltip: "Sort by service name".to_string(),
                                onclick: move |_| toggle_sort("service"),
                            }
                            ItSortHeader {
                                label: "Status".to_string(),
                                active: key_now.as_deref() == Some("status"),
                                descending: key_now.as_deref() == Some("status") && desc_now,
                                onclick: move |_| toggle_sort("status"),
                            }
                            ItSortHeader {
                                label: "Latency (ms)".to_string(),
                                active: key_now.as_deref() == Some("latency"),
                                descending: key_now.as_deref() == Some("latency") && desc_now,
                                align: ItTableAlign::Right,
                                onclick: move |_| toggle_sort("latency"),
                            }
                            ItSortHeader {
                                label: "Throughput".to_string(),
                                active: key_now.as_deref() == Some("throughput"),
                                descending: key_now.as_deref() == Some("throughput") && desc_now,
                                align: ItTableAlign::Right,
                                onclick: move |_| toggle_sort("throughput"),
                            }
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
                                    disabled: controls.disabled,
                                    onclick: move |_| show_empty.set(false),
                                    "Restore Rows"
                                }
                            }
                        } else {
                            for row in rows {
                                {
                                    let is_open = expanded.read().contains(row.id);
                                    let row_id = row.id.to_string();
                                    let icon = if is_open { IconId::ChevronDown } else { IconId::ChevronRight };
                                    let aria_lbl = if is_open {
                                        format!("Collapse row {}", row.id)
                                    } else {
                                        format!("Expand row {}", row.id)
                                    };
                                    rsx! {
                                        tr { key: "{row.id}",
                                            td {
                                                ItIconButton {
                                                    icon,
                                                    aria_label: aria_lbl,
                                                    size: ItButtonSize::Sm,
                                                    variant: ItIconButtonVariant::Ghost,
                                                    expanded: Some(is_open),
                                                    onclick: move |_| {
                                                        let mut set = expanded.write();
                                                        if !set.remove(&row_id) {
                                                            set.insert(row_id.clone());
                                                        }
                                                    },
                                                }
                                                span { "{row.name}" }
                                            }
                                            td {
                                                ItBadge {
                                                    tone: if row.status == "Healthy" { ItTone::Safe } else { ItTone::Warn },
                                                    leading_dot: true,
                                                    "{row.status}"
                                                }
                                            }
                                            td { class: "it-num is-align-right", "{row.latency_ms}" }
                                            td { class: "it-num is-align-right", "{row.throughput}/s" }
                                        }
                                        if is_open {
                                            tr { key: "{row.id}-child", class: "it-tr-child",
                                                td { "{row.detail}" }
                                                td { "Child detail" }
                                                td { class: "it-num is-align-right", "-" }
                                                td { class: "it-num is-align-right", "-" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            ItCard { heading: "ItList & ItListRow".to_string(),
                ItList {
                    for (idx, (title, sub, tone, tag)) in list_items.into_iter().enumerate() {
                        ItListRow {
                            key: "{title}",
                            primary: title.to_string(),
                            secondary: sub.to_string(),
                            interactive: true,
                            active: *active_list_row.read() == idx,
                            meta: rsx! { ItBadge { tone, "{tag}" } },
                            onclick: move |_| active_list_row.set(idx),
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn MediaAndConsoleCard(controls: GalleryControls) -> Element {
    let mut live_log = use_signal(|| true);
    let mut auto_scroll = use_signal(|| true);
    let mut show_empty = use_signal(|| false);
    let mut log_filter = use_signal(|| "all".to_string());
    let filter_now = log_filter.read().clone();
    let entries: Vec<_> = if *show_empty.read() {
        Vec::new()
    } else {
        vec![
            log_row("09:14:02", ItTone::Safe, "shell", "Mounted (Crisp)."),
            log_row("09:14:05", ItTone::Info, "sync", "Peer 12ms RTT."),
            log_row("09:14:09", ItTone::Warn, "index", "Latency > 30ms."),
            log_row("09:14:12", ItTone::Danger, "audit", "Sample alert."),
        ]
        .into_iter()
        .filter(|e| match filter_now.as_str() {
            "warn" => matches!(e.severity, ItTone::Warn | ItTone::Danger),
            "error" => matches!(e.severity, ItTone::Danger),
            _ => true,
        })
        .collect()
    };

    rsx! {
        div { class: "studio-gallery-grid-wide",
            ItCard { heading: "ItMediaFrame (Crisp 0px Blur)".to_string(),
                ItMediaFrame {
                    heading: "Viewport Stream".to_string(),
                    status: rsx! { ItBadge { tone: ItTone::Safe, leading_dot: true, "Crisp" } },
                    actions: rsx! {
                        ItIconButton { icon: IconId::Play, aria_label: "Play preview".to_string(), size: ItButtonSize::Sm, variant: ItIconButtonVariant::Ghost, disabled: controls.disabled }
                        ItIconButton { icon: IconId::Pause, aria_label: "Pause preview".to_string(), size: ItButtonSize::Sm, variant: ItIconButtonVariant::Ghost, disabled: controls.disabled }
                    },
                    div { class: "studio-media-viewport",
                        ItBadge { tone: ItTone::Neutral, "data-it-glass=\"crisp\"" }
                        span { class: "it-settings-meta", "Zero compositor blur over embedded video or game viewports." }
                    }
                }
            }
            ItCard { heading: "ItLogConsole".to_string(),
                ItLogConsole {
                    entries,
                    live: *live_log.read(),
                    auto_scroll: *auto_scroll.read(),
                    toolbar: rsx! {
                        div { class: "studio-gallery-row",
                            ItSwitch { checked: *live_log.read(), label: "Live".to_string(), on_toggle: move |v| live_log.set(v) }
                            ItSwitch { checked: *auto_scroll.read(), label: "Auto-scroll".to_string(), on_toggle: move |v| auto_scroll.set(v) }
                            ItSwitch { checked: *show_empty.read(), label: "Empty".to_string(), on_toggle: move |v| show_empty.set(v) }
                            ItSegmented {
                                options: vec![
                                    ItSegmentedOption::new("all", "All"),
                                    ItSegmentedOption::new("warn", "Warn+"),
                                    ItSegmentedOption::new("error", "Errors"),
                                ],
                                value: filter_now,
                                aria_label: "Filter log severity".to_string(),
                                on_change: move |v| log_filter.set(v),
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
}

fn log_row(ts: &str, severity: ItTone, source: &str, message: &str) -> ItLogEntry {
    ItLogEntry {
        timestamp: ts.into(),
        severity,
        source: source.into(),
        message: message.into(),
    }
}
