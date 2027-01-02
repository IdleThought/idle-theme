//! View 2 companion panels: scoped live preview, 13-pair WCAG audit, and 11-swatch matrix.

use core::fmt::Write as _;
use std::sync::OnceLock;

use dioxus::prelude::*;
use idle_theme_core::{
    BUILTIN_SWATCHES, HexColor, ResolvedTheme, ThemeDefinition, ThemeKind, WcagGrade,
    evaluate_accent_meter, evaluate_palette_wcag, resolve_theme, round2,
};
use idle_theme_css::{EmitOptions, ScopeTarget, SeriesNamespace, emit_theme_css};
use idle_theme_dioxus::{
    ItAlertTone, ItBadge, ItBanner, ItButton, ItButtonGroup, ItButtonSize, ItButtonVariant, ItCard,
    ItChartFrame, ItChartLegendItem, ItColorPicker, ItKpiTile, ItKpiVariant, ItTone,
    series_slot_label, wcag_headline_badge,
};

use crate::state::StudioState;

const PREVIEW_LINES: [&str; 4] = [
    "0,54 45,42 90,46 135,28 180,32 225,18 270,22 315,12 360,16",
    "0,60 45,56 90,48 135,44 180,38 225,36 270,30 315,26 360,22",
    "0,44 45,48 90,34 135,38 180,24 225,29 270,18 315,24 360,14",
    "0,64 45,58 90,62 135,52 180,55 225,44 270,49 315,40 360,36",
];

/// Embedded `.it-preview-scope` live mini-card scoped to the edited theme definition.
#[component]
pub fn EditorPreviewCard(state: Signal<StudioState>, edited_theme: ThemeDefinition) -> Element {
    let preview_memo = use_memo(move || {
        let st = state.read();
        let ns = st.series_namespace();
        let resolved = resolve_theme(
            &st.config,
            &st.registry,
            st.host_defaults(),
            st.os_prefers_dark_sim,
        );
        (resolved, ns)
    });
    let (resolved, ns) = *preview_memo.read();
    let legend: Vec<ItChartLegendItem> = (0..4)
        .map(|i| ItChartLegendItem {
            label: series_slot_label(i, ns).to_string(),
            series_slot: (i + 1) as u8,
        })
        .collect();
    let min_ratio = resolved.wcag_report().min_ratio();
    let (grade_tone, grade_icon, grade_label) = wcag_headline_badge(min_ratio);

    rsx! {
        ItCard { heading: "Live Scoped Preview".to_string(),
            EditorPreviewStyle { resolved, ns }
            section {
                class: "it-preview-scope studio-editor-preview",
                aria_label: "Edited theme preview",
                "data-it-theme": "{edited_theme.id}",
                "data-it-kind": "{edited_theme.kind.as_str()}",
                div { class: "it-preview-topbar",
                    span { class: "it-card-title", "{edited_theme.name}" }
                    ItBadge { tone: grade_tone, leading_icon: grade_icon,
                        span { class: "it-num", "{grade_label} {round2(min_ratio):.2}:1" }
                    }
                }
                ItKpiTile {
                    label: "Active Polarity".to_string(),
                    value: edited_theme.kind.as_str().to_string(),
                    delta: format!("{} / {}", format!("{:?}", resolved.density), format!("{:?}", resolved.glass)),
                    variant: ItKpiVariant::Safe,
                }
                ItButtonGroup { aria_label: "Preview actions".to_string(),
                    ItButton { variant: ItButtonVariant::Primary, size: ItButtonSize::Sm, "Primary" }
                    ItButton { variant: ItButtonVariant::Danger, size: ItButtonSize::Sm, "Danger" }
                    ItButton { variant: ItButtonVariant::Ghost, size: ItButtonSize::Sm, "Ghost" }
                }
                ItChartFrame { heading: "Series Preview".to_string(), legend,
                    svg {
                        class: "it-preview-chart-svg",
                        "data-it-chart": "true",
                        role: "img",
                        "aria-label": "Edited theme 4-series preview",
                        view_box: "0 0 360 72",
                        for (idx, pts) in PREVIEW_LINES.iter().enumerate() {
                            polyline {
                                key: "line-{idx}",
                                class: "it-preview-chart-line",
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

/// Real-time 13-pair WCAG 2.1 contrast audit table updating immediately on any slot edit.
#[component]
pub fn WcagAuditCard(edited_theme: ThemeDefinition) -> Element {
    let report = evaluate_palette_wcag(&edited_theme.palette);
    let failing = report.failing_aa_pairs();
    let all_aa = failing.is_empty();

    rsx! {
        ItCard {
            heading: "WCAG 2.1 Contrast Audit (13 Pairs)".to_string(),
            actions: rsx! {
                ItBadge { tone: if all_aa { ItTone::Safe } else { ItTone::Warn },
                    span { class: "it-num", "min {round2(report.min_ratio()):.2}:1" }
                }
            },
            div { class: "studio-stack-sm",
                if all_aa {
                    ItBanner {
                        tone: ItAlertTone::Safe,
                        heading: "All 13 pairs pass WCAG AA".to_string(),
                        "Every evaluated foreground/background pair meets at least 4.5:1."
                    }
                } else {
                    ItBanner {
                        tone: ItAlertTone::Warn,
                        heading: format!("{} pair(s) below WCAG AA (4.5:1)", failing.len()),
                        "Adjust low-contrast slots on the left to harden readability."
                    }
                }
                for pair in report.pairs() {
                    div { key: "{pair.label}", class: "studio-wcag-row",
                        span { class: "studio-mono", "{pair.label}" }
                        div { class: "studio-meta-row",
                            span { class: "it-num studio-mono", "{round2(pair.ratio):.2}:1" }
                            ItBadge { tone: grade_tone(pair.grade), "{pair.grade.as_str()}" }
                        }
                    }
                }
            }
        }
    }
}

/// Polarity-aware 11-swatch accent picker and contrast matrix against edited `bg_surface`.
#[component]
pub fn AccentPolarityTesterCard(
    mut state: Signal<StudioState>,
    edited_theme: ThemeDefinition,
) -> Element {
    let kind = edited_theme.kind;
    let surface = edited_theme.palette.bg_surface;
    let accent_memo = use_memo(move || {
        let st = state.read();
        (
            st.config.accent_swatch_id.clone(),
            st.config.vibe.accent_override,
        )
    });
    let (selected_swatch_id, custom_hex) = accent_memo.read().clone();

    rsx! {
        ItCard {
            heading: "11-Swatch Accent Polarity Tester".to_string(),
            actions: rsx! {
                ItBadge { tone: ItTone::Neutral, uppercase: true, "{kind.as_str()}" }
            },
            SwatchMatrixStyle { kind }
            div { class: "studio-stack-sm",
                ItColorPicker {
                    selected_swatch_id,
                    custom_hex,
                    kind: Some(kind),
                    surface_bg: Some(surface),
                    compact: true,
                    on_select_swatch: move |val| state.write().set_accent_swatch(val),
                    on_change_hex: move |raw: String| {
                        let trimmed = raw.trim();
                        if trimmed.is_empty() {
                            state.write().set_accent_override(None);
                        } else if let Ok(hex) = HexColor::parse(trimmed) {
                            state.write().set_accent_override(Some(hex));
                        }
                    },
                }
                for swatch in BUILTIN_SWATCHES {
                    {
                        let slug = swatch.id.as_str();
                        let slug_owned = slug.to_string();
                        let color = swatch.color_for_kind(kind);
                        let meter = evaluate_accent_meter(color.as_rgb(), surface.as_rgb());
                        let surf_ratio = round2(meter.on_surface.ratio);
                        let ink_ratio = round2(meter.ink_on_accent.ratio);
                        rsx! {
                            div { key: "{slug}", class: "studio-swatch-row", "data-studio-swatch-row": "{slug}",
                                div { class: "studio-meta-row",
                                    span { class: "studio-swatch-chip", "data-studio-swatch": "{slug}" }
                                    div { class: "studio-stack-sm",
                                        span { "{swatch.name}" }
                                        span { class: "studio-mono", "{slug}  {color}" }
                                    }
                                }
                                div { class: "studio-meta-row",
                                    ItBadge { tone: grade_tone(meter.on_surface.grade),
                                        span { class: "it-num", "surf {surf_ratio:.2}:1" }
                                    }
                                    ItBadge { tone: grade_tone(meter.ink_on_accent.grade),
                                        span { class: "it-num", "ink {ink_ratio:.2}:1" }
                                    }
                                    ItButton {
                                        variant: ItButtonVariant::Ghost,
                                        size: ItButtonSize::Sm,
                                        onclick: move |_| state.write().set_accent_swatch(Some(slug_owned.clone())),
                                        "Apply"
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
fn EditorPreviewStyle(resolved: ResolvedTheme, ns: SeriesNamespace) -> Element {
    let scoped_css = emit_theme_css(
        &resolved,
        &EmitOptions {
            scope: ScopeTarget::Selector(".studio-editor-preview"),
            series_namespace: ns,
            emit_legacy_aliases: false,
            emit_modifiers: true,
        },
    );
    rsx! { style { id: "studio-editor-preview-css", "{scoped_css}" } }
}

#[component]
fn SwatchMatrixStyle(kind: ThemeKind) -> Element {
    static DARK: OnceLock<String> = OnceLock::new();
    static LIGHT: OnceLock<String> = OnceLock::new();
    let css = match kind {
        ThemeKind::Dark => DARK.get_or_init(|| build_swatch_matrix_css(ThemeKind::Dark)),
        ThemeKind::Light => LIGHT.get_or_init(|| build_swatch_matrix_css(ThemeKind::Light)),
    };
    rsx! { style { id: "studio-editor-swatch-matrix", "{css}" } }
}

fn build_swatch_matrix_css(kind: ThemeKind) -> String {
    let mut css = String::with_capacity(896);
    for swatch in BUILTIN_SWATCHES {
        let color = swatch.color_for_kind(kind);
        let _ = writeln!(
            css,
            ".studio-swatch-chip[data-studio-swatch=\"{}\"] {{ background: {color}; }}",
            swatch.id.as_str()
        );
    }
    css
}

fn grade_tone(grade: WcagGrade) -> ItTone {
    match grade {
        WcagGrade::Aaa | WcagGrade::Aa => ItTone::Safe,
        WcagGrade::AaLarge => ItTone::Warn,
        WcagGrade::Fail => ItTone::Danger,
    }
}
