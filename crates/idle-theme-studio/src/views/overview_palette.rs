//! View 1 companion panel: 20-slot resolved palette swatches, WCAG pairs, and derived tokens.

use core::fmt::Write as _;

use dioxus::prelude::*;
use idle_theme_core::{
    HexColor, ResolvedTheme, ThemePalette, WcagGrade, accent_ink_for_color, contrast_ratio,
    evaluate_palette_wcag, round2,
};
use idle_theme_css::SeriesNamespace;
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonGroup, ItButtonSize, ItButtonVariant, ItCard, ItDisclosure,
    ItDisclosureVariant, ItEmptyState, ItTone, series_slot_label,
};
use idle_theme_icons::IconId;

use crate::snippets::format_css_var_ref;
use crate::state::StudioState;

#[derive(Clone, PartialEq)]
struct SlotMeta {
    key: &'static str,
    css_var: &'static str,
    label: &'static str,
    color: HexColor,
    bg_label: &'static str,
    bg_color: HexColor,
    extra_ink_ratio: Option<f64>,
}

/// Renders the grouped 20-slot palette grid, 13-pair WCAG summary, and derived token disclosure.
#[component]
pub fn PaletteSection(
    state: Signal<StudioState>,
    resolved: ResolvedTheme,
    query: String,
) -> Element {
    let ns = state.read().simulated_app.series_namespace();
    let palette = resolved.effective_palette();
    let q = query.trim().to_ascii_lowercase();
    let swatch_css = build_overview_swatch_css(palette);
    let wcag_report = evaluate_palette_wcag(palette);

    let filtered_groups: Vec<(&'static str, Vec<SlotMeta>)> = build_palette_groups(palette, ns)
        .into_iter()
        .map(|(title, items)| {
            let kept = items
                .into_iter()
                .filter(|item| {
                    q.is_empty()
                        || item.key.to_ascii_lowercase().contains(&q)
                        || item.css_var.to_ascii_lowercase().contains(&q)
                        || item.label.to_ascii_lowercase().contains(&q)
                        || item.color.to_hex_string().to_ascii_lowercase().contains(&q)
                })
                .collect::<Vec<_>>();
            (title, kept)
        })
        .filter(|(_, items)| !items.is_empty())
        .collect();

    rsx! {
        div { class: "studio-stack-md",
            style { id: "studio-overview-swatches", "{swatch_css}" }
            ItCard {
                heading: "20-Slot Resolved Palette".to_string(),
                actions: rsx! { ItBadge { tone: ItTone::Neutral, "{resolved.theme_id()}" } },
                if filtered_groups.is_empty() {
                    ItEmptyState {
                        icon: IconId::Search,
                        heading: "No palette tokens match".to_string(),
                        description: "Try searching by slot key (bg_surface), CSS token (--it-accent), or hex value.".to_string(),
                    }
                } else {
                    div { class: "studio-stack-md",
                        for (group_title, slots) in filtered_groups {
                            div { key: "{group_title}", class: "studio-stack-sm",
                                span { class: "studio-popover-title", "{group_title}" }
                                div { class: "studio-swatch-grid",
                                    for item in slots { PaletteSwatchCard { state, item } }
                                }
                            }
                        }
                    }
                }
            }
            ItCard { heading: "WCAG 2.1 Key Pairs (13)".to_string(),
                div { class: "studio-token-grid",
                    for pair in wcag_report.pairs() {
                        div { key: "{pair.label}", class: "studio-swatch-card",
                            span { class: "studio-mono", "{pair.label}" }
                            div { class: "studio-meta-row",
                                span { class: "it-num", "{round2(pair.ratio):.2}:1" }
                                ItBadge { tone: grade_tone(pair.grade), "{pair.grade.as_str()}" }
                            }
                        }
                    }
                }
            }
            ItDisclosure {
                summary: "Derived Tokens (color-mix in oklch)".to_string(),
                variant: ItDisclosureVariant::Card,
                div { class: "studio-token-grid",
                    for (token, formula) in DERIVED_TOKENS {
                        div { key: "{token}", class: "studio-swatch-card",
                            span { class: "studio-mono", "{token}" }
                            span { class: "it-settings-meta", "{formula}" }
                            ItButton {
                                variant: ItButtonVariant::Ghost,
                                size: ItButtonSize::Sm,
                                leading_icon: IconId::Copy,
                                onclick: move |_| {
                                    state.write().trigger_copy(*token, format_css_var_ref(token));
                                },
                                "Copy var"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn PaletteSwatchCard(state: Signal<StudioState>, item: SlotMeta) -> Element {
    let hex = item.color.to_hex_string();
    let ratio = contrast_ratio(item.color.as_rgb(), item.bg_color.as_rgb());
    let grade = WcagGrade::from_ratio(ratio);
    let var_name = item.css_var;
    let hex_copy = hex.clone();

    rsx! {
        div { class: "studio-swatch-card", "data-studio-token": "{item.key}",
            div { class: "studio-swatch-tile", "data-studio-slot": "{item.key}" }
            div { class: "studio-toolbar-row",
                span { class: "it-card-title", "{item.label}" }
                span { class: "studio-mono it-num", "{hex}" }
            }
            span { class: "studio-mono", "{var_name}" }
            div { class: "studio-meta-row",
                ItBadge { tone: grade_tone(grade),
                    span { class: "it-num", "{grade.as_str()} {round2(ratio):.2}:1" }
                }
                span { class: "it-settings-meta", "vs {item.bg_label}" }
                if let Some(ink_ratio) = item.extra_ink_ratio {
                    ItBadge { tone: grade_tone(WcagGrade::from_ratio(ink_ratio)),
                        span { class: "it-num", "ink {round2(ink_ratio):.2}:1" }
                    }
                }
            }
            ItButtonGroup { aria_label: format!("Copy {}", item.label),
                ItButton {
                    variant: ItButtonVariant::Ghost,
                    size: ItButtonSize::Sm,
                    leading_icon: IconId::Copy,
                    onclick: move |_| {
                        state.write().trigger_copy(var_name, format_css_var_ref(var_name));
                    },
                    "Copy var"
                }
                ItButton {
                    variant: ItButtonVariant::Ghost,
                    size: ItButtonSize::Sm,
                    leading_icon: IconId::Copy,
                    onclick: move |_| state.write().trigger_copy(item.key, hex_copy.clone()),
                    "Copy hex"
                }
            }
        }
    }
}

fn grade_tone(grade: WcagGrade) -> ItTone {
    match grade {
        WcagGrade::Aaa | WcagGrade::Aa => ItTone::Safe,
        WcagGrade::AaLarge => ItTone::Warn,
        WcagGrade::Fail => ItTone::Danger,
    }
}

fn build_overview_swatch_css(palette: &ThemePalette) -> String {
    let mut css = String::with_capacity(1280);
    for (slot, color) in palette.slots() {
        let _ = writeln!(
            css,
            ".studio-swatch-tile[data-studio-slot=\"{slot}\"] {{ background: {color}; }}"
        );
    }
    css
}

fn slot_meta(
    key: &'static str,
    css_var: &'static str,
    label: &'static str,
    color: HexColor,
    bg: (&'static str, HexColor),
    extra_ink_ratio: Option<f64>,
) -> SlotMeta {
    SlotMeta {
        key,
        css_var,
        label,
        color,
        bg_label: bg.0,
        bg_color: bg.1,
        extra_ink_ratio,
    }
}

fn build_palette_groups(
    p: &ThemePalette,
    ns: SeriesNamespace,
) -> Vec<(&'static str, Vec<SlotMeta>)> {
    let on_surf = ("surface", p.bg_surface);
    let on_canvas = ("canvas", p.bg_canvas);
    let ink_ratio = contrast_ratio(
        accent_ink_for_color(p.accent_primary.as_rgb()).as_rgb(),
        p.accent_primary.as_rgb(),
    );
    let series_vals = p.series();
    let series = [
        ("series_1", "--it-series-1"),
        ("series_2", "--it-series-2"),
        ("series_3", "--it-series-3"),
        ("series_4", "--it-series-4"),
        ("series_5", "--it-series-5"),
        ("series_6", "--it-series-6"),
        ("series_7", "--it-series-7"),
        ("series_8", "--it-series-8"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (k, v))| {
        slot_meta(
            k,
            v,
            series_slot_label(i, ns),
            series_vals[i],
            on_surf,
            None,
        )
    })
    .collect();

    vec![
        (
            "Surfaces & Borders (4)",
            vec![
                slot_meta(
                    "bg_canvas",
                    "--it-bg-canvas",
                    "Canvas",
                    p.bg_canvas,
                    on_surf,
                    None,
                ),
                slot_meta(
                    "bg_surface",
                    "--it-bg-surface",
                    "Surface",
                    p.bg_surface,
                    on_canvas,
                    None,
                ),
                slot_meta(
                    "bg_elevated",
                    "--it-bg-elevated",
                    "Elevated",
                    p.bg_elevated,
                    on_canvas,
                    None,
                ),
                slot_meta(
                    "border_default",
                    "--it-border-default",
                    "Border",
                    p.border_default,
                    on_surf,
                    None,
                ),
            ],
        ),
        (
            "Text Hierarchy (3)",
            vec![
                slot_meta(
                    "text_primary",
                    "--it-text-primary",
                    "Primary Text",
                    p.text_primary,
                    on_surf,
                    None,
                ),
                slot_meta(
                    "text_secondary",
                    "--it-text-secondary",
                    "Secondary Text",
                    p.text_secondary,
                    on_surf,
                    None,
                ),
                slot_meta(
                    "text_muted",
                    "--it-text-muted",
                    "Muted Text",
                    p.text_muted,
                    on_surf,
                    None,
                ),
            ],
        ),
        (
            "Primary & Secondary Accent (2)",
            vec![
                slot_meta(
                    "accent_primary",
                    "--it-accent-primary",
                    "Primary Accent",
                    p.accent_primary,
                    on_surf,
                    Some(ink_ratio),
                ),
                slot_meta(
                    "accent_secondary",
                    "--it-accent-secondary",
                    "Secondary Accent",
                    p.accent_secondary,
                    on_surf,
                    None,
                ),
            ],
        ),
        (
            "Status Semantics (3)",
            vec![
                slot_meta(
                    "status_safe",
                    "--it-status-safe",
                    "Safe",
                    p.status_safe,
                    on_surf,
                    None,
                ),
                slot_meta(
                    "status_warn",
                    "--it-status-warn",
                    "Warn",
                    p.status_warn,
                    on_surf,
                    None,
                ),
                slot_meta(
                    "status_danger",
                    "--it-status-danger",
                    "Danger",
                    p.status_danger,
                    on_surf,
                    None,
                ),
            ],
        ),
        ("Data Series (8)", series),
    ]
}

const DERIVED_TOKENS: &[(&str, &str)] = &[
    ("--it-bg-inset", "text-primary 4% over transparent"),
    ("--it-bg-hover", "text-primary 7% over bg-surface"),
    ("--it-bg-active", "accent-primary 16% over bg-surface"),
    ("--it-bg-popover", "bg-elevated 96% over bg-canvas"),
    ("--it-bg-scrim", "bg-canvas 78% over transparent"),
    ("--it-border-subtle", "border-default 48% over transparent"),
    (
        "--it-border-strong",
        "text-secondary 58% over border-default",
    ),
    ("--it-accent-hover", "accent-primary 86% over text-primary"),
    ("--it-accent-soft", "accent-primary 14% over transparent"),
    ("--it-accent-border", "accent-primary 46% over transparent"),
    ("--it-accent-ink", "auto dark/light ink for accent-primary"),
    ("--it-status-safe-soft", "status-safe 13% over transparent"),
    ("--it-status-warn-soft", "status-warn 14% over transparent"),
    (
        "--it-status-danger-soft",
        "status-danger 14% over transparent",
    ),
    ("--it-status-info-soft", "status-info 14% over transparent"),
    ("--it-focus-ring", "2px accent-primary 65% focus outline"),
];
