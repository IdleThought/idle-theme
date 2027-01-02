//! View 5 (`Density & Layout Lab`): lab controls, split comparison, and guidelines table.

use dioxus::prelude::*;
use idle_theme_core::{Density, GlassIntensity};
use idle_theme_dioxus::{
    ItBadge, ItCard, ItCardVariant, ItKeyValueItem, ItKeyValueStrip, ItSegmented,
    ItSegmentedOption, ItSplitLayout, ItSplitPane, ItSwitch, ItTable, ItTone,
};

use crate::state::StudioState;
use crate::views::density_lab_panes::{ComfortableDashboardPane, CompactMediaPane};

/// Scoped glass comparison preset across the two side-by-side Density Lab panes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LabGlassCompare {
    FollowGlobal,
    Liquid,
    Crisp,
    #[default]
    LeftLiquidRightCrisp,
}

impl LabGlassCompare {
    /// Stable segmented option identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FollowGlobal => "follow",
            Self::Liquid => "liquid",
            Self::Crisp => "crisp",
            Self::LeftLiquidRightCrisp => "split",
        }
    }

    /// Parses a segmented option identifier into a [`LabGlassCompare`].
    #[must_use]
    pub fn from_str_id(id: &str) -> Self {
        match id {
            "follow" => Self::FollowGlobal,
            "liquid" => Self::Liquid,
            "crisp" => Self::Crisp,
            _ => Self::LeftLiquidRightCrisp,
        }
    }

    /// Returns the `data-it-glass` attribute override for the left (`Comfortable`) pane.
    #[must_use]
    pub const fn left_attr(self, _global: GlassIntensity) -> Option<&'static str> {
        match self {
            Self::FollowGlobal => None,
            Self::Liquid | Self::LeftLiquidRightCrisp => Some("liquid"),
            Self::Crisp => Some("crisp"),
        }
    }

    /// Returns the `data-it-glass` attribute override for the right (`Compact`) pane.
    #[must_use]
    pub const fn right_attr(self, _global: GlassIntensity) -> Option<&'static str> {
        match self {
            Self::FollowGlobal => None,
            Self::Liquid => Some("liquid"),
            Self::Crisp | Self::LeftLiquidRightCrisp => Some("crisp"),
        }
    }

    /// Human-readable label shown in the specs readout strip.
    #[must_use]
    pub const fn label(self, global: GlassIntensity) -> &'static str {
        match self {
            Self::FollowGlobal => match global {
                GlassIntensity::Liquid => "Global (Liquid)",
                GlassIntensity::Subtle => "Global (Subtle)",
                GlassIntensity::Crisp => "Global (Crisp)",
            },
            Self::Liquid => "Both Liquid",
            Self::Crisp => "Both Crisp",
            Self::LeftLiquidRightCrisp => "Left Liquid / Right Crisp",
        }
    }
}

/// Initial state for [`DensityLabPanel`] (enables deterministic SSR testing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DensityLabInit {
    pub glass_compare: LabGlassCompare,
    pub left_sidebar_collapsed: bool,
    pub right_drawer_open: bool,
}

impl Default for DensityLabInit {
    fn default() -> Self {
        Self {
            glass_compare: LabGlassCompare::LeftLiquidRightCrisp,
            left_sidebar_collapsed: false,
            right_drawer_open: true,
        }
    }
}

const SPEC_ROWS: &[(&str, &str, &str, &str, &str)] = &[
    (
        "Button Default H",
        "--it-control-h",
        "34px",
        "28px",
        "Row parity",
    ),
    (
        "Button Default Pad",
        "--it-btn-pad",
        "0 14px",
        "0 10px",
        "Centered flex",
    ),
    (
        "Button Small H",
        "--it-control-h-sm",
        "28px",
        "24px",
        "Inline tools",
    ),
    (
        "Button Small Pad",
        "--it-btn-pad-sm",
        "0 10px",
        "0 8px",
        "Dense bars",
    ),
    (
        "Icon Button",
        "--it-icon-btn-size",
        "34x34px",
        "28x28px",
        "1:1 ratio",
    ),
    (
        "Icon Button Sm",
        "--it-icon-btn-size-sm",
        "28x28px",
        "24x24px",
        "24x24 floor",
    ),
    (
        "Input / Select H",
        "--it-input-h",
        "34px (0 12px)",
        "28px (0 10px)",
        "Btn parity",
    ),
    (
        "Top Bar H",
        "--it-topbar-h",
        "52px (0 16px)",
        "44px (0 12px)",
        "Compact bar",
    ),
    (
        "Sidebar W",
        "--it-sidebar-w",
        "256px (col 60)",
        "224px (col 52)",
        "Square rail",
    ),
    (
        "Nav Item H",
        "--it-nav-item-h",
        "36px (gap 10)",
        "30px (gap 8)",
        "Icon rhythm",
    ),
    ("Card Padding", "--it-card-pad", "16px", "12px", "Plane 1"),
    ("Card Gap", "--it-card-gap", "12px", "8px", "No 2x margin"),
    (
        "Page / Grid Gap",
        "--it-page-gap",
        "16px",
        "12px",
        "Pane gap",
    ),
    (
        "Table Row H",
        "--it-table-row-h",
        "38px (hd 34)",
        "30px (hd 28)",
        ".it-num",
    ),
    (
        "Modal Padding",
        "--it-modal-pad",
        "20px 24px",
        "16px 20px",
        "Sm..Xl tiers",
    ),
    (
        "Drawer Width",
        "--it-drawer-w",
        "340px / 420px",
        "320px / 380px",
        "Push/overlay",
    ),
    (
        "Footer / Strip H",
        "--it-footer-h / --it-strip-h",
        "28px / 40px",
        "24px / 36px",
        "Low chrome",
    ),
];

/// Default route component for View 5 (`Density & Layout Lab`).
#[component]
pub fn DensityLabView(state: Signal<StudioState>) -> Element {
    rsx! { DensityLabPanel { state, init: DensityLabInit::default() } }
}

/// Interactive side-by-side density lab with synchronized spacing overlay inspector.
#[component]
pub fn DensityLabPanel(mut state: Signal<StudioState>, init: DensityLabInit) -> Element {
    let mut glass_compare = use_signal(|| init.glass_compare);
    let left_collapsed = use_signal(|| init.left_sidebar_collapsed);
    let right_drawer_open = use_signal(|| init.right_drawer_open);

    let lab_memo = use_memo(move || {
        let st = state.read();
        let resolved = st.resolved_theme();
        (resolved.density, resolved.glass, st.inspect_spacing)
    });
    let (active_density, active_glass, inspect_spacing) = *lab_memo.read();
    let active_compare = *glass_compare.read();
    let left_glass = active_compare.left_attr(active_glass);
    let right_glass = active_compare.right_attr(active_glass);

    let (ctrl_h, topbar_h, card_pad, row_h) = match active_density {
        Density::Comfortable => ("34px", "52px", "16px", "38px"),
        Density::Compact => ("28px", "44px", "12px", "30px"),
    };
    let kv_items = vec![
        kv("Active Density", &format!("{active_density:?}"), false),
        kv("Control Height", ctrl_h, true),
        kv("TopBar", topbar_h, true),
        kv("Card Pad", card_pad, true),
        kv("Table Row", row_h, true),
        kv("Glass Mode", active_compare.label(active_glass), false),
    ];

    rsx! {
        div { class: "studio-view-stack",
            ItCard {
                variant: ItCardVariant::Plain,
                heading: "Density & Layout Lab".to_string(),
                subtitle: "Side-by-side Comfortable dashboard chrome vs Compact media layout with live Spacing & Padding Overlay Inspector.".to_string(),
                actions: rsx! {
                    ItBadge { tone: ItTone::Accent, "{active_density:?}" }
                    ItBadge { tone: ItTone::Neutral, "{active_glass:?}" }
                    if inspect_spacing {
                        span { class: "studio-inspect-chip", "data-it-inspect=\"spacing\"" }
                    }
                },
                ItCard {
                    div { class: "studio-stack-sm",
                        div { class: "studio-lab-controls",
                            ItSwitch {
                                checked: inspect_spacing,
                                label: "Inspect Spacing".to_string(),
                                description: "Synced with TopBar overlay (data-it-inspect=spacing)".to_string(),
                                on_toggle: move |val: bool| {
                                    if state.peek().inspect_spacing != val {
                                        state.write().toggle_inspect_spacing();
                                    }
                                },
                            }
                            ItSegmented {
                                options: vec![
                                    seg("follow", "Follow Global"),
                                    seg("liquid", "Liquid"),
                                    seg("crisp", "Crisp"),
                                    seg("split", "Left Liquid / Right Crisp"),
                                ],
                                value: active_compare.as_str().to_string(),
                                aria_label: "Glass comparator".to_string(),
                                on_change: move |v: String| glass_compare.set(LabGlassCompare::from_str_id(&v)),
                            }
                        }
                        div { class: "studio-legend-row",
                            ItBadge { tone: ItTone::Warn, "Margin (--it-status-warn)" }
                            ItBadge { tone: ItTone::Safe, "Padding (--it-status-safe)" }
                            ItBadge { tone: ItTone::Info, "Gap (--it-accent-secondary)" }
                            ItBadge { tone: ItTone::Accent, "Hit Target (--it-accent-primary)" }
                        }
                        ItKeyValueStrip { items: kv_items }
                    }
                }
            }
            ItSplitPane {
                layout: ItSplitLayout::Equal,
                primary: rsx! {
                    ComfortableDashboardPane {
                        glass_attr: left_glass,
                        inspect_spacing,
                        sidebar_collapsed: left_collapsed,
                    }
                },
                secondary: rsx! {
                    CompactMediaPane {
                        glass_attr: right_glass,
                        inspect_spacing,
                        drawer_open: right_drawer_open,
                    }
                },
            }
            LabGuidelinesSection {}
        }
    }
}

#[component]
fn LabGuidelinesSection() -> Element {
    rsx! {
        div { class: "studio-stack-md",
            ItCard { heading: "Measurements & Material Guidelines".to_string(),
                ItTable { sticky_header: true, aria_label: "Density measurements".to_string(),
                    thead {
                        tr {
                            th { scope: "col", "Metric" }
                            th { scope: "col", "CSS Token" }
                            th { scope: "col", "Comfortable" }
                            th { scope: "col", "Compact" }
                            th { scope: "col", "Guideline Note" }
                        }
                    }
                    tbody {
                        for (metric, token, comf, comp, note) in SPEC_ROWS {
                            tr { key: "{token}",
                                td { "{metric}" }
                                td { "{token}" }
                                td { "{comf}" }
                                td { "{comp}" }
                                td { "{note}" }
                            }
                        }
                    }
                }
            }
            ItSplitPane {
                layout: ItSplitLayout::Equal,
                primary: rsx! {
                    ItCard { heading: "Google / Material Spacing Rules".to_string(),
                        ul { class: "studio-rule-list",
                            li { "4px/8px grid: pair buttons at 8px (--it-space-2); reserve 4px for segmented tracks." }
                            li { "Height parity: default buttons, inputs, and selects share --it-control-h (34px / 28px)." }
                            li { "Minimum hit target: never shrink clickable controls below 24x24px (Compact) or 28x28px (Comfortable)." }
                            li { "Zero double margins: .it-card handles rhythm with --it-card-gap while .it-card-head stays margin: 0." }
                            li { "Primary actions align rightmost in dialog footers (Cancel left, Confirm/Save right)." }
                        }
                    }
                },
                secondary: rsx! {
                    ItCard { heading: "3-Plane Glass & Blur Budget".to_string(),
                        ul { class: "studio-rule-list",
                            li { "Plane 0 (Canvas): solid --it-bg-canvas plus optional ambient glow. Zero blur." }
                            li { "Plane 1 (Cards, Tables, Modals): opaque/tinted surface backing. Zero backdrop-filter (no nested blur)." }
                            li { "Plane 2 (Liquid Leaf Chrome): 20px blur strictly on topbar/sidebar ::before and floating popovers." }
                            li { "Crisp (0px blur): solid backing with zero compositor overdraw for gaming/media safety." }
                            li { "ItMediaFrame pins data-it-glass=\"crisp\" even when the surrounding chrome uses Liquid." }
                        }
                    }
                },
            }
        }
    }
}

fn seg(value: &str, label: &str) -> ItSegmentedOption {
    ItSegmentedOption {
        value: value.to_string(),
        label: label.to_string(),
        icon: None,
        disabled: false,
    }
}

fn kv(key: &str, value: &str, numeric: bool) -> ItKeyValueItem {
    ItKeyValueItem {
        key: key.into(),
        value: value.into(),
        numeric,
    }
}
