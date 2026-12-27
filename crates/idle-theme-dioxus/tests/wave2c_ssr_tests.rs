//! Headless `dioxus-ssr` and pure unit tests for Wave 5B-3 (Wave 2C tables, charts, console).

use std::collections::BTreeSet;

use dioxus::prelude::*;
use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES};
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn chart_swatch_color_token_and_tone_mapping() {
    assert_eq!(
        ItChartSwatchColor::from_token("--it-series-1"),
        ItChartSwatchColor::Series(1)
    );
    assert_eq!(
        ItChartSwatchColor::from_token("--it-series-8"),
        ItChartSwatchColor::Series(8)
    );
    assert_eq!(
        ItChartSwatchColor::from_token("--it-status-safe"),
        ItChartSwatchColor::Safe
    );
    assert_eq!(
        ItChartSwatchColor::from_token("--it-status-warn"),
        ItChartSwatchColor::Warn
    );
    assert_eq!(
        ItChartSwatchColor::from_token("--it-status-danger"),
        ItChartSwatchColor::Danger
    );
    assert_eq!(
        ItChartSwatchColor::from_token("--it-status-info"),
        ItChartSwatchColor::Info
    );
    assert_eq!(
        ItChartSwatchColor::from_token("--it-accent-primary"),
        ItChartSwatchColor::Accent
    );
    assert_eq!(
        ItChartSwatchColor::from_token("--unknown-var"),
        ItChartSwatchColor::Muted
    );
    assert_eq!(
        ItChartSwatchColor::from_tone(ItTone::Safe),
        ItChartSwatchColor::Safe
    );
    assert_eq!(
        ItChartSwatchColor::from_tone(ItTone::Neutral),
        ItChartSwatchColor::Muted
    );

    let converted: ItChartLegendEntry = ItChartLegendItem::new("CPU", 99).into();
    assert_eq!(converted.label, "CPU");
    assert_eq!(converted.color, ItChartSwatchColor::Series(8));
    assert!(converted.active);
    assert!(!converted.dashed);
}

#[test]
fn ssr_composable_table_sort_header_and_empty_row() {
    fn app() -> Element {
        rsx! {
            div {
                ItTable {
                    sticky_header: true,
                    compact: true,
                    striped: true,
                    aria_label: "Positions table",
                    thead {
                        tr {
                            ItSortHeader {
                                label: "Symbol",
                                active: true,
                                descending: false,
                                align: ItTableAlign::Left,
                                tooltip: "Sort alphabetically",
                            }
                            ItSortHeader {
                                label: "Price",
                                active: true,
                                descending: true,
                                align: ItTableAlign::Right,
                            }
                            ItSortHeader {
                                label: "Status",
                                active: false,
                                align: ItTableAlign::Center,
                                disabled: true,
                            }
                        }
                    }
                    tbody {
                        tr {
                            td { ItBadge { tone: ItTone::Safe, "OK" } }
                            td { class: "it-num", "104.25" }
                            td { ItButton { size: ItButtonSize::Sm, "Inspect" } }
                        }
                        ItTableEmptyRow {
                            colspan: 3,
                            message: "No matching rows",
                            icon: IconId::Search,
                            ItButton { size: ItButtonSize::Sm, variant: ItButtonVariant::Ghost, "Clear" }
                        }
                        ItTableEmptyRow {
                            colspan: 0,
                            message: "Fallback colspan",
                        }
                    }
                }
            }
        }
    }

    let html = render_ssr(app);
    for marker in [
        "class=\"it-table-wrap\"",
        "class=\"it-table is-sticky-head is-compact is-striped\"",
        "aria-label=\"Positions table\"",
        "scope=\"col\"",
        "aria-sort=\"ascending\"",
        "aria-sort=\"descending\"",
        "aria-sort=\"none\"",
        "class=\"it-th-btn is-active\"",
        "class=\"it-th-btn is-align-right is-active\"",
        "class=\"it-th-btn is-align-center\"",
        "class=\"it-th-sort-icon is-active\"",
        "class=\"it-th-sort-icon is-inactive\"",
        "data-it-icon=\"chevron-up\"",
        "data-it-icon=\"chevron-down\"",
        "aria-disabled=\"true\"",
        "class=\"it-tooltip-wrap\"",
        "class=\"it-table-empty-row\"",
        "class=\"it-table-empty-cell\" colspan=\"3\"",
        "class=\"it-table-empty-cell\" colspan=\"1\"",
        "class=\"it-table-empty-body\"",
        "No matching rows",
        "Fallback colspan",
    ] {
        assert!(html.contains(marker), "missing expected marker: {marker}");
    }
    assert_wave2c_html_contract(&html);
}

#[test]
fn ssr_chart_frame_v2_legend_yaxis_loading_and_empty_states() {
    fn app() -> Element {
        let static_entries = vec![
            ItChartLegendEntry::series("Price", 1).value("142.50"),
            ItChartLegendEntry::token("Target", "--it-status-safe")
                .dashed(true)
                .active(false),
            ItChartLegendEntry::tone("Alerts", ItTone::Danger),
        ];
        let toggle_entries = vec![
            ItChartLegendEntry::series("CPU", 2).value("41%"),
            ItChartLegendEntry::series("RAM", 3).active(false),
        ];

        rsx! {
            div {
                // Legacy v1 compatibility path.
                ItChartFrame {
                    heading: "Legacy Chart",
                    legend: vec![ItChartLegendItem { label: "Legacy".to_string(), series_slot: 1 }],
                    yaxis_label: "ms",
                    hover_readout: "12ms",
                    div { "legacy-plot" }
                }
                // Full v2 composable path.
                ItChartFrame {
                    title: "Throughput",
                    subtitle: "Live 5m window",
                    height_class: "it-chart-svg",
                    actions: rsx! { ItBadge { tone: ItTone::Safe, "Live" } },
                    legend_slot: rsx! {
                        ItChartLegend { items: toggle_entries, compact: true, on_toggle: move |_| {} }
                    },
                    yaxis: rsx! {
                        ItChartYAxis {
                            labels: vec!["100".to_string(), "50".to_string(), "0".to_string()],
                            align: ItTableAlign::Right,
                            compact: true,
                        }
                    },
                    hover_slot: rsx! {
                        div { class: "it-chart-hover-card",
                            span { "t=12:04" }
                            span { "CPU 41%" }
                        }
                    },
                    svg {
                        class: "it-chart-svg",
                        "data-it-chart": "true",
                        view_box: "0 0 200 80",
                        line { class: "it-chart-gridline is-major is-dashed", x1: "0", y1: "40", x2: "200", y2: "40" }
                        line { class: "it-chart-crosshair", x1: "100", y1: "0", x2: "100", y2: "80" }
                        text { class: "it-chart-axis-text", x: "4", y: "76", "0s" }
                        polyline { class: "it-chart-line", "data-it-series": "1", points: "0,60 100,30 200,45" }
                        polygon { class: "it-chart-area", "data-it-series": "1", points: "0,80 0,60 100,30 200,45 200,80" }
                    }
                }
                // Static legend.
                ItChartLegend { items: static_entries }
                // Loading state.
                ItChartFrame {
                    title: "Loading Chart",
                    loading: true,
                    div { "hidden-when-loading" }
                }
                // Empty fallback state.
                ItChartFrame {
                    title: "Empty Chart",
                    is_empty: true,
                    empty_message: "Awaiting telemetry samples",
                    div { "hidden-when-empty" }
                }
            }
        }
    }

    let html = render_ssr(app);
    for marker in [
        "Legacy Chart",
        "legacy-plot",
        "class=\"it-chart-title-group\"",
        "class=\"it-card-subtitle\"",
        "Live 5m window",
        "class=\"it-chart-actions\"",
        "class=\"it-chart-canvas has-yaxis it-chart-svg\"",
        "class=\"it-chart-plot\"",
        "class=\"it-chart-yaxis is-column is-align-right is-compact\"",
        "class=\"it-chart-yaxis-tick it-num\"",
        "class=\"it-chart-legend is-compact\"",
        "class=\"it-btn is-ghost is-sm it-chart-legend-item\"",
        "class=\"it-btn is-ghost is-sm it-chart-legend-item is-inactive\"",
        "aria-pressed=\"true\"",
        "aria-pressed=\"false\"",
        "class=\"it-chart-swatch is-safe is-dashed\"",
        "class=\"it-chart-swatch is-danger\"",
        "class=\"it-chart-legend-value it-num\"",
        "class=\"it-chart-hover-card\"",
        "class=\"it-chart-gridline is-major is-dashed\"",
        "class=\"it-chart-crosshair\"",
        "class=\"it-chart-axis-text\"",
        "class=\"it-chart-line\"",
        "class=\"it-chart-area\"",
        "aria-busy=\"true\"",
        "class=\"it-skeleton is-block\"",
        "Awaiting telemetry samples",
    ] {
        assert!(html.contains(marker), "missing expected marker: {marker}");
    }
    assert!(!html.contains("hidden-when-loading"));
    assert!(!html.contains("hidden-when-empty"));
    assert_wave2c_html_contract(&html);
}

#[test]
fn ssr_log_console_v2_auto_scroll_and_empty_slot() {
    fn app() -> Element {
        rsx! {
            div {
                ItLogConsole {
                    entries: vec![ItLogEntry {
                        timestamp: "10:00:01".to_string(),
                        severity: ItTone::Safe,
                        source: "net".to_string(),
                        message: "Connected".to_string(),
                    }],
                    live: true,
                }
                ItLogConsole {
                    entries: vec![],
                    auto_scroll: false,
                    empty: rsx! {
                        ItEmptyState {
                            icon: IconId::Terminal,
                            heading: "No logs yet",
                        }
                    },
                }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("data-it-auto-scroll=\"true\""));
    assert!(html.contains("data-it-auto-scroll=\"false\""));
    assert!(html.contains("class=\"it-console-empty\""));
    assert!(html.contains("No logs yet"));
    assert!(html.contains("Connected"));
    assert_wave2c_html_contract(&html);
}

fn assert_wave2c_html_contract(html: &str) {
    assert!(!html.contains(" title="), "native title= attribute found");
    assert!(!html.contains("<title"), "native <title> element found");

    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    let mut rest = html;
    while let Some(pos) = rest.find("class=\"") {
        let after = &rest[pos + "class=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        for tok in after[..end].split_whitespace() {
            if tok.starts_with("it-") {
                assert!(
                    defined.contains(tok),
                    "unregistered class '.{tok}' missing from DEFINED_IT_CLASSES"
                );
                let sel = format!(".{tok}");
                assert!(
                    BASE_BUNDLE_CSS.contains(&sel),
                    "class '.{tok}' missing from BASE_BUNDLE_CSS"
                );
            }
        }
        rest = &after[end + 1..];
    }

    let mut srest = html;
    while let Some(pos) = srest.find("style=\"") {
        let after = &srest[pos + "style=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        assert!(
            !after[..end].to_ascii_lowercase().contains("px"),
            "inline style contains forbidden 'px': {}",
            &after[..end]
        );
        srest = &after[end + 1..];
    }

    let mut brest = html;
    while let Some(pos) = brest.find("<button") {
        let after = &brest[pos..];
        let Some(end) = after.find('>') else {
            break;
        };
        let tag = &after[..=end];
        assert!(
            tag.contains("type=\"button\""),
            "button missing explicit type=\"button\": {tag}"
        );
        brest = &after[end + 1..];
    }

    let bytes = html.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'#' {
            let hex_len = bytes[i + 1..]
                .iter()
                .take_while(|c| c.is_ascii_hexdigit())
                .count();
            assert!(
                !matches!(hex_len, 3 | 4 | 6 | 8),
                "raw #hex color literal found in rendered HTML"
            );
        }
    }
}
