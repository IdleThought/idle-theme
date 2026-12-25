//! View 3 specimens for Category D (`Data & Media`).

use std::collections::BTreeSet;

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItBadge, ItButtonSize, ItCard, ItChartFrame, ItChartLegendItem, ItDataTable, ItIconButton,
    ItIconButtonVariant, ItKeyValueItem, ItKeyValueStrip, ItList, ItListRow, ItLogConsole,
    ItLogEntry, ItMediaFrame, ItPanel, ItProgressBar, ItProgressSegment, ItProgressSize,
    ItSegmented, ItSegmentedOption, ItSortDirection, ItStatusDot, ItSwitch, ItTableColumn,
    ItTableRow, ItTone,
};
use idle_theme_icons::IconId;

use crate::views::gallery::GalleryControls;

const SAMPLE_ROWS: &[(&str, &str, &str, u32, u32, &str)] = &[
    (
        "gw",
        "Relay Gateway",
        "Healthy",
        12,
        1480,
        "us-east | TLS 1.3",
    ),
    (
        "idx",
        "Token Indexer",
        "Degraded",
        38,
        620,
        "Queue 14 | scaling",
    ),
    ("syn", "Room Sync", "Healthy", 9, 2140, "Mesh OK | 0 drops"),
];

const CHART_LINES: [&str; 4] = [
    "0,54 45,42 90,46 135,28 180,32 225,18 270,22 315,12 360,16",
    "0,60 45,56 90,48 135,44 180,38 225,36 270,30 315,26 360,22",
    "0,44 45,48 90,34 135,38 180,24 225,29 270,18 315,24 360,14",
    "0,64 45,58 90,62 135,52 180,55 225,44 270,49 315,40 360,36",
];

/// Cycles `aria-sort` direction on header click (`None -> Asc -> Desc -> None`).
#[must_use]
pub fn next_sort_state(
    current_key: Option<&str>,
    current_dir: ItSortDirection,
    clicked: &str,
) -> (Option<String>, ItSortDirection) {
    if current_key != Some(clicked) {
        return (Some(clicked.to_string()), ItSortDirection::Ascending);
    }
    match current_dir {
        ItSortDirection::None => (Some(clicked.to_string()), ItSortDirection::Ascending),
        ItSortDirection::Ascending => (Some(clicked.to_string()), ItSortDirection::Descending),
        ItSortDirection::Descending => (None, ItSortDirection::None),
    }
}

/// Builds sorted, expandable [`ItTableRow`] entries for the Gallery data table specimen.
#[must_use]
pub fn build_gallery_table_rows(
    sort_key: Option<&str>,
    sort_dir: ItSortDirection,
    expanded_ids: &BTreeSet<String>,
) -> Vec<ItTableRow> {
    let mut records: Vec<_> = SAMPLE_ROWS.to_vec();
    if !matches!(sort_dir, ItSortDirection::None)
        && let Some(key) = sort_key
    {
        records.sort_by(|a, b| {
            let ord = match key {
                "status" => a.2.cmp(b.2),
                "latency" => a.3.cmp(&b.3),
                "throughput" => a.4.cmp(&b.4),
                _ => a.1.cmp(b.1),
            };
            if matches!(sort_dir, ItSortDirection::Descending) {
                ord.reverse()
            } else {
                ord
            }
        });
    }

    let mut rows = Vec::with_capacity(records.len() * 2);
    for (id, name, status, latency, throughput, detail) in records {
        let is_expanded = expanded_ids.contains(id);
        rows.push(ItTableRow {
            id: id.to_string(),
            cells: vec![
                name.to_string(),
                status.to_string(),
                latency.to_string(),
                format!("{throughput}/s"),
            ],
            is_child: false,
            expandable: true,
            expanded: is_expanded,
        });
        if is_expanded {
            rows.push(ItTableRow {
                id: format!("{id}-child"),
                cells: vec![
                    detail.to_string(),
                    "Child detail".to_string(),
                    "-".to_string(),
                    "-".to_string(),
                ],
                is_child: true,
                expandable: false,
                expanded: false,
            });
        }
    }
    rows
}

/// Category D — Sortable table, list, dots, 7 badges, progress bars, kv strip, chart, media, log console.
#[component]
pub fn DataMediaSection(
    controls: GalleryControls,
    init_sort_key: Option<String>,
    init_sort_dir: ItSortDirection,
    init_expanded: bool,
) -> Element {
    rsx! {
        div { class: "studio-stack-md",
            ItPanel {
                heading: "Data & Media".to_string(),
                description: "Sortable expandable table, list rows, status dots, 7 badge tones, progress bars, key-value strip, chart frame, crisp media frame, and log console.".to_string(),
                TableAndListCard { init_sort_key, init_sort_dir, init_expanded }
                BadgesAndProgressCard {}
                ChartMediaConsoleCard { controls }
            }
        }
    }
}

#[component]
fn TableAndListCard(
    init_sort_key: Option<String>,
    init_sort_dir: ItSortDirection,
    init_expanded: bool,
) -> Element {
    let mut sort_key = use_signal(move || init_sort_key.clone());
    let mut sort_dir = use_signal(move || init_sort_dir);
    let mut expanded = use_signal(move || {
        let mut set = BTreeSet::new();
        if init_expanded {
            set.insert("gw".to_string());
        }
        set
    });
    let mut active_list_row = use_signal(|| 0usize);

    let columns = vec![
        col("service", "Service", true, false),
        col("status", "Status", true, false),
        col("latency", "Latency (ms)", true, true),
        col("throughput", "Throughput", true, true),
    ];
    let key_now = sort_key.read().clone();
    let dir_now = *sort_dir.read();
    let rows = build_gallery_table_rows(key_now.as_deref(), dir_now, &expanded.read());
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

    rsx! {
        div { class: "studio-gallery-grid-wide",
            ItCard { heading: "ItDataTable (Sortable & Expandable)".to_string(),
                ItDataTable {
                    columns,
                    rows,
                    sort_key: key_now,
                    sort_dir: dir_now,
                    sticky_header: true,
                    on_sort: move |clicked: String| {
                        let (next_k, next_d) = next_sort_state(
                            sort_key.read().as_deref(),
                            *sort_dir.read(),
                            &clicked,
                        );
                        sort_key.set(next_k);
                        sort_dir.set(next_d);
                    },
                    on_toggle_expand: move |row_id: String| {
                        let mut set = expanded.write();
                        if !set.remove(&row_id) {
                            set.insert(row_id);
                        }
                    },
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
fn BadgesAndProgressCard() -> Element {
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

#[component]
fn ChartMediaConsoleCard(controls: GalleryControls) -> Element {
    let mut live_log = use_signal(|| true);
    let mut log_filter = use_signal(|| "all".to_string());
    let legend = (0..4)
        .map(|i| ItChartLegendItem {
            label: format!("Series {}", i + 1),
            series_slot: (i + 1) as u8,
        })
        .collect();
    let entries = vec![
        log_row("09:14:02", ItTone::Safe, "shell", "Mounted (Crisp)."),
        log_row("09:14:05", ItTone::Info, "sync", "Peer 12ms RTT."),
        log_row("09:14:09", ItTone::Warn, "index", "Latency > 30ms."),
        log_row("09:14:12", ItTone::Danger, "audit", "Sample alert."),
    ];
    let filter_now = log_filter.read().clone();
    let filtered: Vec<_> = entries
        .into_iter()
        .filter(|e| match filter_now.as_str() {
            "warn" => matches!(e.severity, ItTone::Warn | ItTone::Danger),
            "error" => matches!(e.severity, ItTone::Danger),
            _ => true,
        })
        .collect();

    rsx! {
        div { class: "studio-stack-md",
            div { class: "studio-gallery-grid-wide",
                ItCard { heading: "ItChartFrame".to_string(),
                    ItChartFrame {
                        heading: "Frame Time (ms)".to_string(),
                        legend,
                        yaxis_label: "ms".to_string(),
                        hover_readout: "p95 14.20ms".to_string(),
                        svg {
                            class: "it-preview-chart-svg",
                            "data-it-chart": "true",
                            role: "img",
                            "aria-label": "Gallery 4-series demo chart",
                            view_box: "0 0 360 72",
                            for (idx, pts) in CHART_LINES.iter().enumerate() {
                                polyline {
                                    key: "s-{idx}",
                                    class: "it-preview-chart-line",
                                    "data-it-series": "{idx + 1}",
                                    points: *pts,
                                }
                            }
                        }
                    }
                }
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
            }
            ItLogConsole {
                entries: filtered,
                live: *live_log.read(),
                toolbar: rsx! {
                    ItSwitch { checked: *live_log.read(), label: "Live".to_string(), on_toggle: move |v| live_log.set(v) }
                    ItSegmented {
                        options: vec![
                            ItSegmentedOption { value: "all".into(), label: "All".into(), icon: None, disabled: false },
                            ItSegmentedOption { value: "warn".into(), label: "Warn+".into(), icon: None, disabled: false },
                            ItSegmentedOption { value: "error".into(), label: "Errors".into(), icon: None, disabled: false },
                        ],
                        value: filter_now,
                        aria_label: "Filter log severity".to_string(),
                        on_change: move |v| log_filter.set(v),
                    }
                },
            }
        }
    }
}

fn col(key: &str, label: &str, sortable: bool, numeric: bool) -> ItTableColumn {
    ItTableColumn {
        key: key.to_string(),
        label: label.to_string(),
        sortable,
        numeric,
    }
}

fn kv(key: &str, value: &str, numeric: bool) -> ItKeyValueItem {
    ItKeyValueItem {
        key: key.into(),
        value: value.into(),
        numeric,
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
