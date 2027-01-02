//! View 1 (`Overview & Tokens`): KPI strip, search/tab filters, and section dispatch.

use dioxus::prelude::*;
use idle_theme_core::{BUILTIN_SWATCHES, BUILTIN_THEMES, round2};
use idle_theme_css::{DEFINED_IT_CLASSES, DEFINED_IT_VARS};
use idle_theme_dioxus::{
    ItBadge, ItCard, ItCardVariant, ItKpiTile, ItKpiVariant, ItSearchInput, ItTabBar, ItTabItem,
    ItTabVariant, ItTone, wcag_headline_badge,
};

use crate::state::StudioState;
use crate::views::overview_palette::PaletteSection;
use crate::views::overview_sections::{
    ElevationGlassSection, RadiiSection, SpacingRulerSection, TypographySection, ZIndexSection,
};

/// Live Overview & Tokens workbench route.
#[component]
pub fn OverviewView(state: Signal<StudioState>) -> Element {
    let mut search_query = use_signal(String::new);
    let mut active_tab = use_signal(|| "all".to_string());
    let meta_memo = use_memo(move || {
        let st = state.read();
        (st.resolved_theme(), st.inspect_spacing)
    });
    let (resolved, inspect_spacing) = *meta_memo.read();
    let min_ratio = resolved.wcag_report().min_ratio();
    let (wcag_tone, wcag_icon, wcag_grade) = wcag_headline_badge(min_ratio);
    let query = search_query.read().clone();
    let tab = active_tab.read().clone();

    let tabs = vec![
        tab_item("all", "All"),
        tab_item("palette", "Palette (20)"),
        tab_item("typography", "Typography"),
        tab_item("spacing", "Spacing"),
        tab_item("radii", "Radii"),
        tab_item("elevation", "Elevation & Glass"),
        tab_item("z-index", "Z-Index"),
    ];
    let show = |id: &str| tab == "all" || tab == id;

    rsx! {
        div { class: "studio-view-stack",
            ItCard {
                variant: ItCardVariant::Plain,
                heading: "Overview & Tokens".to_string(),
                subtitle: "Living reference for all 20 resolved palette slots, WCAG 2.1 pairs, typography, spacing, radii, glass planes, and z-index layers.".to_string(),
                actions: rsx! {
                    ItBadge { tone: ItTone::Accent, "{resolved.theme_id()}" }
                    ItBadge { tone: ItTone::Neutral, uppercase: true, "{resolved.kind.as_str()}" }
                    ItBadge { tone: wcag_tone, leading_icon: wcag_icon,
                        span { class: "it-num", "{wcag_grade} {round2(min_ratio):.2}:1" }
                    }
                    if inspect_spacing {
                        span { class: "studio-inspect-chip", "data-it-inspect=\"spacing\"" }
                    }
                },
                div { class: "studio-kpi-grid",
                    ItKpiTile {
                        label: "Built-in Themes".to_string(),
                        value: BUILTIN_THEMES.len().to_string(),
                        delta: "10 dark / 6 light".to_string(),
                    }
                    ItKpiTile {
                        label: "Accent Swatches".to_string(),
                        value: BUILTIN_SWATCHES.len().to_string(),
                        delta: "Polarity-aware AAA".to_string(),
                    }
                    ItKpiTile {
                        label: "Defined Vars".to_string(),
                        value: DEFINED_IT_VARS.len().to_string(),
                        delta: format!("Font scale {}%", resolved.font_scale_pct),
                    }
                    ItKpiTile {
                        label: "Canonical Classes".to_string(),
                        value: DEFINED_IT_CLASSES.len().to_string(),
                        delta: format!("WCAG min {:.2}:1", round2(min_ratio)),
                        variant: if min_ratio >= 4.5 { ItKpiVariant::Safe } else { ItKpiVariant::Warn },
                    }
                }
            }
            ItCard {
                div { class: "studio-stack-sm",
                    ItSearchInput {
                        value: query.clone(),
                        placeholder: "Filter tokens, hex values, or slot names...".to_string(),
                        aria_label: "Filter tokens".to_string(),
                        oninput: move |evt: FormEvent| search_query.set(evt.value()),
                        on_clear: move |_| search_query.set(String::new()),
                    }
                    ItTabBar {
                        items: tabs,
                        active_id: tab.clone(),
                        variant: ItTabVariant::Pill,
                        wrap: true,
                        aria_label: "Token sections".to_string(),
                        on_select: move |next| active_tab.set(next),
                    }
                }
            }
            if show("palette") {
                PaletteSection { state, resolved, query: query.clone() }
            }
            if show("typography") {
                TypographySection { state, resolved }
            }
            if show("spacing") {
                SpacingRulerSection { state, resolved }
            }
            if show("radii") {
                RadiiSection { state, resolved }
            }
            if show("elevation") {
                ElevationGlassSection { state, resolved }
            }
            if show("z-index") {
                ZIndexSection { state }
            }
        }
    }
}

fn tab_item(id: &str, label: &str) -> ItTabItem {
    ItTabItem {
        id: id.to_string(),
        label: label.to_string(),
        icon: None,
        count: None,
        disabled: false,
    }
}
