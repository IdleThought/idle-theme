//! Wave 2C chart chrome (`ItChartFrame` v2), composable legend (`ItChartLegend`), and Y-axis column.

use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::data::ItTone;
use crate::feedback::{ItEmptyState, ItSkeleton, ItSkeletonShape};
use crate::tables::ItTableAlign;
use crate::util::{bool_attr, join_classes};

/// Legend item paired with a canonical `--it-series-1..8` swatch dot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItChartLegendItem {
    /// Series display label.
    pub label: String,
    /// Canonical series slot (`1..=8`).
    pub series_slot: u8,
}

impl ItChartLegendItem {
    /// Creates a legend item bound to a clamped canonical series slot (`1..=8`).
    #[must_use]
    pub fn new(label: impl Into<String>, series_slot: u8) -> Self {
        Self {
            label: label.into(),
            series_slot: series_slot.clamp(1, 8),
        }
    }
}

/// Tokenized swatch color for [`ItChartLegendEntry`] (zero raw hex).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItChartSwatchColor {
    Series(u8),
    Accent,
    Safe,
    Warn,
    Danger,
    Info,
    Muted,
}

impl Default for ItChartSwatchColor {
    fn default() -> Self {
        Self::Series(1)
    }
}

impl ItChartSwatchColor {
    /// Maps a semantic [`ItTone`] to a chart swatch color.
    #[must_use]
    pub const fn from_tone(tone: ItTone) -> Self {
        match tone {
            ItTone::Accent => Self::Accent,
            ItTone::Safe => Self::Safe,
            ItTone::Warn => Self::Warn,
            ItTone::Danger => Self::Danger,
            ItTone::Info => Self::Info,
            ItTone::Neutral | ItTone::Muted => Self::Muted,
        }
    }

    /// Parses a canonical CSS token name (`--it-series-1..8`, `--it-status-*`, `--it-accent-primary`).
    #[must_use]
    pub fn from_token(token: &str) -> Self {
        match token.trim() {
            "--it-series-1" => Self::Series(1),
            "--it-series-2" => Self::Series(2),
            "--it-series-3" => Self::Series(3),
            "--it-series-4" => Self::Series(4),
            "--it-series-5" => Self::Series(5),
            "--it-series-6" => Self::Series(6),
            "--it-series-7" => Self::Series(7),
            "--it-series-8" => Self::Series(8),
            "--it-accent-primary" => Self::Accent,
            "--it-status-safe" => Self::Safe,
            "--it-status-warn" => Self::Warn,
            "--it-status-danger" => Self::Danger,
            "--it-status-info" | "--it-accent-secondary" => Self::Info,
            _ => Self::Muted,
        }
    }

    const fn series_attr(self) -> Option<&'static str> {
        match self {
            Self::Series(slot) => Some(match slot {
                0 | 1 => "1",
                2 => "2",
                3 => "3",
                4 => "4",
                5 => "5",
                6 => "6",
                7 => "7",
                _ => "8",
            }),
            _ => None,
        }
    }

    const fn modifier_class(self) -> &'static str {
        match self {
            Self::Series(_) => "",
            Self::Accent => "is-accent",
            Self::Safe => "is-safe",
            Self::Warn => "is-warn",
            Self::Danger => "is-danger",
            Self::Info => "is-info",
            Self::Muted => "is-muted",
        }
    }
}

/// Composable series descriptor for [`ItChartLegend`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItChartLegendEntry {
    /// Visible series label.
    pub label: String,
    /// Canonical CSS-token swatch color.
    pub color: ItChartSwatchColor,
    /// Optional tabular readout rendered beside the label.
    pub value: Option<String>,
    /// Marks series active (`false` renders muted state).
    pub active: bool,
    /// Renders a dashed line swatch instead of a solid bar.
    pub dashed: bool,
}

impl ItChartLegendEntry {
    /// Creates an active solid legend entry for series slot `1..=8`.
    #[must_use]
    pub fn series(label: impl Into<String>, index: u8) -> Self {
        Self {
            label: label.into(),
            color: ItChartSwatchColor::Series(index.clamp(1, 8)),
            value: None,
            active: true,
            dashed: false,
        }
    }

    /// Creates an active solid legend entry from a canonical `--it-*` token name.
    #[must_use]
    pub fn token(label: impl Into<String>, token: &str) -> Self {
        Self {
            label: label.into(),
            color: ItChartSwatchColor::from_token(token),
            value: None,
            active: true,
            dashed: false,
        }
    }

    /// Creates an active solid legend entry from a semantic [`ItTone`].
    #[must_use]
    pub fn tone(label: impl Into<String>, tone: ItTone) -> Self {
        Self {
            label: label.into(),
            color: ItChartSwatchColor::from_tone(tone),
            value: None,
            active: true,
            dashed: false,
        }
    }

    /// Sets an optional right-side numeric readout value.
    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets whether this series is currently active.
    #[must_use]
    pub const fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Marks the swatch as dashed.
    #[must_use]
    pub const fn dashed(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self
    }
}

impl From<ItChartLegendItem> for ItChartLegendEntry {
    fn from(item: ItChartLegendItem) -> Self {
        Self::series(item.label, item.series_slot)
    }
}

/// Composable chart legend rendering solid or dashed CSS-var swatches with optional toggle callbacks.
#[component]
pub fn ItChartLegend(
    items: Vec<ItChartLegendEntry>,
    #[props(default)] compact: bool,
    #[props(optional)] on_toggle: Option<EventHandler<usize>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(
        &["it-chart-legend", if compact { "is-compact" } else { "" }],
        class.as_deref(),
    );
    let interactive = on_toggle.is_some();

    rsx! {
        div { class: "{classes}",
            for (idx, item) in items.into_iter().enumerate() {
                {
                    let swatch_cls = join_classes(
                        &[
                            "it-chart-swatch",
                            item.color.modifier_class(),
                            if item.dashed { "is-dashed" } else { "" },
                        ],
                        None,
                    );
                    let series_attr = item.color.series_attr();
                    let inactive_cls = if item.active { "" } else { "is-inactive" };
                    if interactive {
                        let btn_cls = join_classes(
                            &["it-btn", "is-ghost", "is-sm", "it-chart-legend-item", inactive_cls],
                            None,
                        );
                        rsx! {
                            button {
                                key: "{idx}",
                                r#type: "button",
                                class: "{btn_cls}",
                                aria_pressed: bool_attr(item.active),
                                onclick: move |_| {
                                    if let Some(handler) = &on_toggle {
                                        handler.call(idx);
                                    }
                                },
                                span { class: "{swatch_cls}", "data-it-series": series_attr, aria_hidden: "true" }
                                span { "{item.label}" }
                                if let Some(val) = item.value {
                                    span { class: "it-chart-legend-value it-num", "{val}" }
                                }
                            }
                        }
                    } else {
                        let chip_cls = join_classes(&["it-chart-legend-item", inactive_cls], None);
                        rsx! {
                            span { key: "{idx}", class: "{chip_cls}",
                                span { class: "{swatch_cls}", "data-it-series": series_attr, aria_hidden: "true" }
                                span { "{item.label}" }
                                if let Some(val) = item.value {
                                    span { class: "it-chart-legend-value it-num", "{val}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Pure-CSS vertical Y-axis tick column rendered alongside app-domain SVGs.
#[component]
pub fn ItChartYAxis(
    labels: Vec<String>,
    #[props(default = ItTableAlign::Right)] align: ItTableAlign,
    #[props(default)] compact: bool,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(
        &[
            "it-chart-yaxis",
            "is-column",
            align.axis_class(),
            if compact { "is-compact" } else { "" },
        ],
        class.as_deref(),
    );
    rsx! {
        div { class: "{classes}", aria_hidden: "true",
            for (idx, lbl) in labels.into_iter().enumerate() {
                span { key: "{idx}", class: "it-chart-yaxis-tick it-num", "{lbl}" }
            }
        }
    }
}

/// Shared wrapper frame for app-domain SVGs (`data-it-chart="true"`), backward-compatible v2.
#[component]
pub fn ItChartFrame(
    #[props(optional, into)] heading: Option<String>,
    #[props(optional, into)] title: Option<String>,
    #[props(optional, into)] subtitle: Option<String>,
    #[props(optional)] actions: Option<Element>,
    #[props(default)] legend: Vec<ItChartLegendItem>,
    #[props(optional)] legend_slot: Option<Element>,
    #[props(optional, into)] yaxis_label: Option<String>,
    #[props(optional)] yaxis: Option<Element>,
    #[props(optional, into)] hover_readout: Option<String>,
    #[props(optional)] hover_slot: Option<Element>,
    #[props(optional, into)] height_class: Option<String>,
    #[props(default)] loading: bool,
    #[props(default)] is_empty: bool,
    #[props(optional, into)] empty_message: Option<String>,
    #[props(optional)] empty: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let frame_cls = join_classes(&["it-chart-frame"], class.as_deref());
    let display_title = heading.or(title);
    let has_legend = legend_slot.is_some() || !legend.is_empty();
    let has_head = display_title.is_some() || subtitle.is_some() || actions.is_some() || has_legend;
    let has_yaxis_col = yaxis.is_some();
    let canvas_cls = join_classes(
        &[
            "it-chart-canvas",
            if has_yaxis_col { "has-yaxis" } else { "" },
        ],
        height_class.as_deref(),
    );
    let empty_text = empty_message.unwrap_or_else(|| "No chart data".to_string());

    rsx! {
        section { class: "{frame_cls}",
            if has_head {
                div { class: "it-chart-head",
                    if display_title.is_some() || subtitle.is_some() {
                        div { class: "it-chart-title-group",
                            if let Some(text) = display_title {
                                h3 { class: "it-card-title", "{text}" }
                            }
                            if let Some(sub) = subtitle {
                                p { class: "it-card-subtitle", "{sub}" }
                            }
                        }
                    }
                    if let Some(slot) = legend_slot {
                        {slot}
                    } else if !legend.is_empty() {
                        div { class: "it-chart-legend",
                            for (idx, item) in legend.into_iter().enumerate() {
                                {
                                    let slot = item.series_slot.clamp(1, 8).to_string();
                                    rsx! {
                                        span { key: "{idx}", class: "it-chart-legend-item",
                                            span { class: "it-dot", "data-it-series": "{slot}", aria_hidden: "true" }
                                            span { "{item.label}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if let Some(action_nodes) = actions {
                        div { class: "it-chart-actions",
                            {action_nodes}
                        }
                    }
                }
            }
            div {
                class: "{canvas_cls}",
                "data-it-chart": "true",
                aria_busy: loading.then_some("true"),
                if let Some(axis_el) = yaxis {
                    {axis_el}
                }
                div { class: "it-chart-plot",
                    if let Some(yaxis_text) = yaxis_label {
                        span { class: "it-chart-yaxis it-num", "{yaxis_text}" }
                    }
                    if let Some(hover_el) = hover_slot {
                        {hover_el}
                    } else if let Some(readout) = hover_readout {
                        span { class: "it-chart-hover-pill it-num", "{readout}" }
                    }
                    if loading {
                        ItSkeleton { shape: ItSkeletonShape::Block, width_pct: 100.0 }
                    } else if let Some(empty_el) = empty {
                        {empty_el}
                    } else if is_empty {
                        ItEmptyState { icon: IconId::LineChart, heading: empty_text }
                    } else {
                        {children}
                    }
                }
            }
        }
    }
}
