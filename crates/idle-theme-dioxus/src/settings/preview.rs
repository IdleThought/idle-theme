//! Section 3 — Live scoped `.it-preview-scope` mini-workspace and 4-series SVG preview.

use dioxus::prelude::*;
use idle_theme_core::{ResolvedTheme, ThemeKind};
use idle_theme_css::{EmitOptions, ScopeTarget, SeriesNamespace, emit_theme_css};
use idle_theme_icons::IconId;

use crate::containers::{ItKpiTile, ItKpiVariant};
use crate::controls_buttons::{
    ItButton, ItButtonGroup, ItButtonSize, ItButtonVariant, ItIconButton, ItIconButtonVariant,
    ItSwitch,
};
use crate::controls_inputs::ItInput;
use crate::data::{ItBadge, ItTone};
use crate::data_media::{ItChartFrame, ItChartLegendItem};
use crate::provider::density_attr;

use super::types::{
    corners_attr, density_label, glass_attr, glass_label, glow_attr, kind_attr, series_slot_label,
    wcag_headline_badge,
};

const SERIES_LINES: [&str; 4] = [
    "0,54 45,42 90,46 135,28 180,32 225,18 270,22 315,12 360,16",
    "0,60 45,56 90,48 135,44 180,38 225,36 270,30 315,26 360,22",
    "0,44 45,48 90,34 135,38 180,24 225,29 270,18 315,24 360,14",
    "0,64 45,58 90,62 135,52 180,55 225,44 270,49 315,40 360,36",
];

const SERIES_AREAS: [&str; 4] = [
    "0,72 0,54 45,42 90,46 135,28 180,32 225,18 270,22 315,12 360,16 360,72",
    "0,72 0,60 45,56 90,48 135,44 180,38 225,36 270,30 315,26 360,22 360,72",
    "0,72 0,44 45,48 90,34 135,38 180,24 225,29 270,18 315,24 360,14 360,72",
    "0,72 0,64 45,58 90,62 135,52 180,55 225,44 270,49 315,40 360,36 360,72",
];

#[component]
fn PreviewScopeStyle(resolved: ResolvedTheme, series_namespace: SeriesNamespace) -> Element {
    let preview_css = emit_theme_css(
        &resolved,
        &EmitOptions {
            scope: ScopeTarget::PreviewScope,
            series_namespace,
            emit_legacy_aliases: false,
            emit_modifiers: true,
        },
    );
    rsx! {
        style { "{preview_css}" }
    }
}

/// Cross-polarity live preview strip reflecting pending theme, accent, density, glass, and vibe.
#[component]
pub fn PreviewStrip(
    /// Resolved snapshot reflecting pending edits.
    resolved: ResolvedTheme,
    /// Display name of the active previewed theme.
    #[props(into)]
    theme_name: String,
    /// Domain series label namespace.
    #[props(default)]
    series_namespace: SeriesNamespace,
) -> Element {
    let meter = resolved.accent_contrast_meter();
    let min_ratio = meter.min_ratio();
    let (grade_tone, grade_icon, grade_label) = wcag_headline_badge(min_ratio);
    let polarity_label = match resolved.kind {
        ThemeKind::Dark => "DARK",
        ThemeKind::Light => "LIGHT",
    };
    let legend: Vec<ItChartLegendItem> = (0..4)
        .map(|idx| ItChartLegendItem {
            label: series_slot_label(idx, series_namespace).to_string(),
            series_slot: (idx + 1) as u8,
        })
        .collect();
    let kpi_value = format!("{}%", resolved.font_scale_pct);
    let kpi_delta = format!(
        "{} / {}",
        density_label(resolved.density),
        glass_label(resolved.glass)
    );
    let ratio_text = format!("{min_ratio:.1}:1 {grade_label}");

    rsx! {
        section {
            class: "it-preview-scope",
            aria_label: "Live appearance preview",
            "data-it-theme": "{resolved.theme_id()}",
            "data-it-kind": kind_attr(resolved.kind),
            "data-it-glass": glass_attr(resolved.glass),
            "data-it-glow": glow_attr(resolved.glow),
            "data-it-corners": corners_attr(resolved.corners),
            "data-it-density": density_attr(resolved.density),
            PreviewScopeStyle { resolved, series_namespace }
            div { class: "it-settings-row",
                div { class: "it-btn-group",
                    span { class: "it-card-title", "Live Preview" }
                    ItBadge { tone: ItTone::Accent, "{theme_name}" }
                    ItBadge { tone: ItTone::Neutral, uppercase: true, "{polarity_label}" }
                    ItBadge { tone: ItTone::Info, "{glass_label(resolved.glass)}" }
                    ItBadge { tone: ItTone::Muted, "{density_label(resolved.density)}" }
                }
                ItBadge { tone: grade_tone, leading_icon: grade_icon,
                    span { class: "it-num", "{ratio_text}" }
                }
            }
            div { class: "it-preview-grid",
                div { class: "it-preview-shell",
                    div { class: "it-preview-topbar",
                        span { class: "it-card-title", "Sample Workspace" }
                        div { class: "it-btn-group",
                            ItBadge { tone: ItTone::Accent, "Accent" }
                            ItBadge { tone: ItTone::Safe, "Safe" }
                            ItBadge { tone: ItTone::Warn, "Warn" }
                            ItBadge { tone: ItTone::Danger, "Risk" }
                            ItIconButton {
                                icon: IconId::Settings,
                                aria_label: "Preview settings",
                                size: ItButtonSize::Sm,
                                variant: ItIconButtonVariant::Ghost,
                            }
                        }
                    }
                    ItKpiTile {
                        label: "UI Scale",
                        value: kpi_value,
                        delta: kpi_delta,
                        variant: ItKpiVariant::Safe,
                    }
                    ItButtonGroup { aria_label: "Preview buttons",
                        ItButton { variant: ItButtonVariant::Primary, size: ItButtonSize::Sm, "Primary" }
                        ItButton { variant: ItButtonVariant::Danger, size: ItButtonSize::Sm, "Danger" }
                        ItButton { variant: ItButtonVariant::Ghost, size: ItButtonSize::Sm, "Ghost" }
                    }
                    ItInput {
                        value: theme_name,
                        aria_label: "Preview sample input",
                        readonly: true,
                    }
                    ItSwitch {
                        checked: true,
                        label: "Live Scoped Preview",
                        disabled: true,
                    }
                }
                div { class: "it-preview-chart",
                    ItChartFrame {
                        heading: "4-Series Chart Preview",
                        legend: legend,
                        svg {
                            class: "it-preview-chart-svg",
                            "data-it-chart": "true",
                            role: "img",
                            "aria-label": "Live 4-series theme preview chart",
                            view_box: "0 0 360 72",
                            for (idx, area_pts) in SERIES_AREAS.iter().enumerate() {
                                {
                                    let slot = (idx + 1).to_string();
                                    rsx! {
                                        polygon {
                                            key: "area-{slot}",
                                            class: "it-preview-chart-area",
                                            "data-it-series": "{slot}",
                                            points: *area_pts,
                                        }
                                    }
                                }
                            }
                            for (idx, line_pts) in SERIES_LINES.iter().enumerate() {
                                {
                                    let slot = (idx + 1).to_string();
                                    rsx! {
                                        polyline {
                                            key: "line-{slot}",
                                            class: "it-preview-chart-line",
                                            "data-it-series": "{slot}",
                                            points: *line_pts,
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
}
