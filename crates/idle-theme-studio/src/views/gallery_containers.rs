//! View 3 specimens for Category B (`Containers` — all 8 canonical manifest components).

use dioxus::prelude::*;
use idle_theme_css::DEFINED_IT_VARS;
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonVariant, ItCard, ItCardVariant, ItDisclosure, ItDisclosureVariant,
    ItExpandablePreview, ItField, ItFormGrid, ItInput, ItKpiTile, ItKpiVariant, ItTabBar,
    ItTabItem, ItTabVariant, ItTile, ItTileHeader, ItTileTone, ItTone,
};
use idle_theme_icons::IconId;

use crate::views::gallery::GalleryControls;

/// Category B — All 6 card variants, tiles, KPI tiles, disclosures, tabs, form grid, and expandable preview.
#[component]
pub fn ContainersSection(controls: GalleryControls) -> Element {
    let cards = [
        (ItCardVariant::Default, "Default Card", false),
        (ItCardVariant::Elevated, "Elevated Card", false),
        (ItCardVariant::Hero, "Hero Card", false),
        (ItCardVariant::Dashed, "Dashed Card", false),
        (ItCardVariant::Accent, "Accent Card (Interactive)", true),
        (ItCardVariant::Plain, "Plain Borderless Card", false),
    ];

    rsx! {
        div { class: "studio-stack-md",
            ItCard {
                variant: ItCardVariant::Plain,
                heading: "Containers".to_string(),
                subtitle: "All 6 ItCard variants, ItTile/ItTileHeader, 5 ItKpiTile tones, 3 ItDisclosure styles, 3 ItTabBar variants, ItFormGrid, and ItExpandablePreview.".to_string(),
                actions: rsx! {
                    ItButton {
                        variant: ItButtonVariant::Ghost,
                        size: controls.btn_size,
                        disabled: controls.disabled,
                        loading: controls.loading,
                        "Section Action"
                    }
                },
                div { class: "studio-gallery-grid",
                    for (variant, title, interactive) in cards {
                        ItCard {
                            key: "{title}",
                            variant,
                            heading: title.to_string(),
                            interactive,
                            footer: if matches!(variant, ItCardVariant::Hero) {
                                Some(rsx! { ItBadge { tone: ItTone::Accent, "Plane 1 (0px blur)" } })
                            } else {
                                None
                            },
                            span { class: "it-settings-meta", "Zero backdrop-filter inside data containers." }
                        }
                    }
                }
                ComposableTilesCard {}
                KpiAndDisclosureGrid {}
                TabBarVariantsCard { controls }
                FormGridAndPreviewCard { controls }
            }
        }
    }
}

#[component]
fn ComposableTilesCard() -> Element {
    let mut selected_tile = use_signal(|| 0usize);
    let tile_specs = [
        (
            ItTileTone::Accent,
            "Theme Engine",
            "16 themes",
            "All pairs pass WCAG 2.1 AA/AAA.",
        ),
        (
            ItTileTone::Safe,
            "Lint Gate",
            "0 errors",
            "Strict legacy_stage active.",
        ),
        (
            ItTileTone::Info,
            "TS Bridge",
            "9 files",
            "Trusted-Types-safe DOM factories.",
        ),
    ];

    rsx! {
        ItCard { heading: "ItTile & ItTileHeader".to_string(),
            div { class: "studio-gallery-grid",
                for (idx, (tone, eyebrow, title, copy)) in tile_specs.into_iter().enumerate() {
                    ItTile {
                        key: "{title}",
                        tone,
                        interactive: true,
                        selected: *selected_tile.read() == idx,
                        onclick: move |_| selected_tile.set(idx),
                        header: rsx! {
                            ItTileHeader {
                                eyebrow: eyebrow.to_string(),
                                title: title.to_string(),
                                icon: IconId::Layers,
                                actions: rsx! { ItBadge { tone: ItTone::Neutral, "Slot" } },
                            }
                        },
                        footer: rsx! { span { class: "it-settings-meta", "Click to select tile" } },
                        span { class: "it-settings-meta", "{copy}" }
                    }
                }
            }
        }
    }
}

#[component]
fn KpiAndDisclosureGrid() -> Element {
    let vars_count = DEFINED_IT_VARS.len().to_string();
    let kpis = [
        (
            ItKpiVariant::Default,
            "Active Themes",
            "16",
            "+2 built-in",
            IconId::Layers,
            None,
        ),
        (
            ItKpiVariant::Bordered,
            "Token Vars",
            vars_count.as_str(),
            "Sorted catalog",
            IconId::Terminal,
            Some(ItTone::Info),
        ),
        (
            ItKpiVariant::Safe,
            "WCAG Min",
            "7.42:1",
            "AAA pass",
            IconId::ShieldCheck,
            Some(ItTone::Safe),
        ),
        (
            ItKpiVariant::Warn,
            "Pending Sync",
            "3",
            "Retry queued",
            IconId::AlertTriangle,
            None,
        ),
        (
            ItKpiVariant::Danger,
            "Failed Audits",
            "0",
            "Clean gate",
            IconId::AlertCircle,
            None,
        ),
    ];

    rsx! {
        div { class: "studio-stack-md",
            div { class: "studio-kpi-grid",
                for (variant, label, value, delta, icon, trend_tone) in kpis {
                    ItKpiTile {
                        key: "{label}",
                        label: label.to_string(),
                        value: value.to_string(),
                        delta: delta.to_string(),
                        variant,
                        icon,
                        trend_tone,
                        tooltip: format!("Specimen KPI metric for {label}."),
                        info_tip: format!("Specimen KPI definition for {label}."),
                        footer: rsx! { span { class: "it-settings-meta", "Canonical KPI slot" } },
                    }
                }
            }
            div { class: "studio-gallery-grid",
                ItDisclosure {
                    summary: "Subtle Disclosure (open)".to_string(),
                    open: true,
                    variant: ItDisclosureVariant::Subtle,
                    leading: rsx! { ItBadge { tone: ItTone::Neutral, "Lead" } },
                    span { class: "it-settings-meta", "Native details/summary disclosure with leading slot and tokenized chevron." }
                }
                ItDisclosure {
                    summary: "Card Disclosure".to_string(),
                    variant: ItDisclosureVariant::Card,
                    trailing: rsx! { ItBadge { tone: ItTone::Info, "Meta" } },
                    span { class: "it-settings-meta", "Framed surface disclosure variant with trailing slot." }
                }
                ItDisclosure {
                    summary: "Inline Row Disclosure".to_string(),
                    variant: ItDisclosureVariant::InlineRow,
                    span { class: "it-settings-meta", "Bottom-bordered compact disclosure row." }
                }
            }
        }
    }
}

#[component]
fn TabBarVariantsCard(controls: GalleryControls) -> Element {
    let mut active_tab = use_signal(|| "overview".to_string());
    let tab_now = active_tab.read().clone();
    let items = vec![
        ItTabItem::new("overview", "Overview")
            .icon(IconId::LayoutGrid)
            .disabled(controls.disabled),
        ItTabItem::new("metrics", "Metrics")
            .icon(IconId::BarChart)
            .badge(12)
            .disabled(controls.disabled),
        ItTabItem::new("logs", "Logs")
            .icon(IconId::ScrollText)
            .badge(4)
            .disabled(controls.disabled),
    ];

    rsx! {
        ItCard { heading: "ItTabBar (Underline, Pill & Rail)".to_string(),
            div { class: "studio-gallery-grid",
                div { class: "studio-stack-sm",
                    span { class: "studio-popover-title", "Underline" }
                    ItTabBar {
                        items: items.clone(),
                        active_id: tab_now.clone(),
                        variant: ItTabVariant::Underline,
                        aria_label: "Underline tabs demo".to_string(),
                        on_select: move |id| active_tab.set(id),
                    }
                }
                div { class: "studio-stack-sm",
                    span { class: "studio-popover-title", "Pill" }
                    ItTabBar {
                        items: items.clone(),
                        active_id: tab_now.clone(),
                        variant: ItTabVariant::Pill,
                        aria_label: "Pill tabs demo".to_string(),
                        on_select: move |id| active_tab.set(id),
                    }
                }
                div { class: "studio-stack-sm",
                    span { class: "studio-popover-title", "Rail" }
                    ItTabBar {
                        items,
                        active_id: tab_now,
                        variant: ItTabVariant::Rail,
                        aria_label: "Rail tabs demo".to_string(),
                        on_select: move |id| active_tab.set(id),
                    }
                }
            }
        }
    }
}

#[component]
fn FormGridAndPreviewCard(controls: GalleryControls) -> Element {
    let mut node_name = use_signal(|| "studio-node".to_string());
    let mut env_name = use_signal(|| "production".to_string());

    rsx! {
        div { class: "studio-stack-md",
            ItCard { heading: "ItFormGrid".to_string(),
                ItFormGrid { columns: 2, compact: true,
                    ItField {
                        label: "Node Name".to_string(),
                        for_id: "grid-node-name".to_string(),
                        hint: "Lowercase identifier.".to_string(),
                        required: true,
                        ItInput {
                            id: "grid-node-name".to_string(),
                            value: node_name.read().clone(),
                            disabled: controls.disabled,
                            oninput: move |evt: FormEvent| node_name.set(evt.value()),
                        }
                    }
                    ItField {
                        label: "Environment".to_string(),
                        for_id: "grid-env-name".to_string(),
                        hint: "Deployment target.".to_string(),
                        ItInput {
                            id: "grid-env-name".to_string(),
                            value: env_name.read().clone(),
                            disabled: controls.disabled,
                            oninput: move |evt: FormEvent| env_name.set(evt.value()),
                        }
                    }
                }
            }
            ItCard { heading: "ItExpandablePreview".to_string(),
                ItExpandablePreview {
                    title: "Long Content Preview".to_string(),
                    badge: rsx! { ItBadge { tone: ItTone::Accent, "Collapsible" } },
                    max_collapsed_height_px: 120,
                    default_expanded: false,
                    div { class: "studio-stack-sm",
                        for idx in 1..=6 {
                            p { key: "exp-{idx}", class: "it-settings-meta",
                                "Preview line {idx}: clipped smoothly with a gradient fade and aria-expanded toggle."
                            }
                        }
                    }
                }
            }
        }
    }
}
