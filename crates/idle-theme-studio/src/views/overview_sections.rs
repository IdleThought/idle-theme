//! View 1 companion sections: typography, spacing ruler, radii, glass planes, and z-index map.

use dioxus::prelude::*;
use idle_theme_core::{CornerStyle, Density, ResolvedTheme};
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonGroup, ItButtonSize, ItButtonVariant, ItCard, ItDataTable,
    ItTableColumn, ItTableRow, ItTone,
};
use idle_theme_icons::IconId;

use crate::snippets::format_css_var_ref;
use crate::state::StudioState;

const TYPE_ROLES: &[(&str, &str, &str, &str)] = &[
    (
        "--it-text-2xl",
        "studio-type-2xl",
        "1.65rem/700",
        "Hero Total",
    ),
    (
        "--it-text-xl",
        "studio-type-xl",
        "1.35rem/700",
        "Page Heading",
    ),
    (
        "--it-text-lg",
        "studio-type-lg",
        "1.125rem/600",
        "Section Heading",
    ),
    (
        "--it-text-md",
        "studio-type-md",
        "0.95rem/600",
        "Card Title",
    ),
    (
        "--it-text-base",
        "studio-type-base",
        "0.875rem/400",
        "Body copy",
    ),
    (
        "--it-text-sm",
        "studio-type-sm",
        "0.8125rem/500",
        "Compact controls",
    ),
    (
        "--it-text-xs",
        "studio-type-xs",
        "0.75rem/500",
        "Badges & captions",
    ),
];

const NUM_SPECIMENS: &[(&str, &str, &str)] = &[
    ("Net Equity", "+12,480.50", "184,320.00"),
    ("Session PnL", "-1,094.25", "99.94%"),
    ("Frame Latency", "14.28 ms", "00:42:18.904"),
    ("CPU Utilization", "37.06%", "4,112.80 MB"),
];

const SPACING_TOKENS: &[(&str, &str, &str)] = &[
    ("--it-space-0", "0px", "Flush edge / reset"),
    ("--it-space-1", "4px", "Micro gap / badge pad"),
    ("--it-space-2", "8px", "Button group / icon gap"),
    ("--it-space-3", "12px", "Compact card pad / form gap"),
    ("--it-space-4", "16px", "Standard section gap"),
    ("--it-space-5", "20px", "Modal vertical pad"),
    ("--it-space-6", "24px", "Major section break"),
    ("--it-space-8", "32px", "Spacious empty state pad"),
];

const Z_INDEX_TIERS: &[(&str, &str, &str)] = &[
    ("--it-z-leaf", "-1", "Plane 2 backdrop blur layers"),
    ("--it-z-base", "0", "Normal flow canvas and Plane 1 cards"),
    ("--it-z-raised", "4", "Dragged cards and sticky headers"),
    ("--it-z-sidebar", "15", "Collapsible navigation rail"),
    ("--it-z-topbar", "20", "Sticky topbar chrome"),
    ("--it-z-banner", "25", "Contextual or alert strip"),
    ("--it-z-drawer", "55", "Overlay slide-over drawer"),
    ("--it-z-modal", "80", "Modal dialog and scrim"),
    ("--it-z-popover", "120", "Popovers, selects, and InfoTips"),
    ("--it-z-toast", "160", "Transient toast notification stack"),
    ("--it-z-shutdown", "200", "Critical shutdown overlay"),
];

const SPACING_BAR_CSS: &str = "\
.studio-space-bar[data-studio-space=\"--it-space-0\"] { width: var(--it-space-0); }\n\
.studio-space-bar[data-studio-space=\"--it-space-1\"] { width: var(--it-space-1); }\n\
.studio-space-bar[data-studio-space=\"--it-space-2\"] { width: var(--it-space-2); }\n\
.studio-space-bar[data-studio-space=\"--it-space-3\"] { width: var(--it-space-3); }\n\
.studio-space-bar[data-studio-space=\"--it-space-4\"] { width: var(--it-space-4); }\n\
.studio-space-bar[data-studio-space=\"--it-space-5\"] { width: var(--it-space-5); }\n\
.studio-space-bar[data-studio-space=\"--it-space-6\"] { width: var(--it-space-6); }\n\
.studio-space-bar[data-studio-space=\"--it-space-8\"] { width: var(--it-space-8); }\n\
.studio-space-bar[data-studio-space=\"--it-card-gap\"] { width: var(--it-card-gap); }\n\
.studio-space-bar[data-studio-space=\"--it-card-pad\"] { width: var(--it-card-pad); }\n\
.studio-space-bar[data-studio-space=\"--it-page-gap\"] { width: var(--it-page-gap); }\n";

const RADIUS_DEMO_CSS: &str = "\
.studio-radius-demo[data-studio-radius=\"--it-radius-xs\"] { border-radius: var(--it-radius-xs); }\n\
.studio-radius-demo[data-studio-radius=\"--it-radius-sm\"] { border-radius: var(--it-radius-sm); }\n\
.studio-radius-demo[data-studio-radius=\"--it-radius-md\"] { border-radius: var(--it-radius-md); }\n\
.studio-radius-demo[data-studio-radius=\"--it-radius-lg\"] { border-radius: var(--it-radius-lg); }\n\
.studio-radius-demo[data-studio-radius=\"--it-radius-pill\"] { border-radius: var(--it-radius-pill); }\n";

/// Typography scale and tabular numeral (`.it-num`) alignment specimen.
#[component]
pub fn TypographySection(state: Signal<StudioState>, resolved: ResolvedTheme) -> Element {
    rsx! {
        ItCard {
            heading: "Typography Scale & Tabular Numerals".to_string(),
            actions: rsx! {
                ItBadge { tone: ItTone::Accent,
                    span { class: "it-num", "--it-font-scale {resolved.font_scale_pct}%" }
                }
                ItButtonGroup { aria_label: "Copy font stacks".to_string(),
                    ItButton {
                        variant: ItButtonVariant::Ghost,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::Copy,
                        onclick: move |_| {
                            state.write().trigger_copy("--it-font-sans", format_css_var_ref("--it-font-sans"));
                        },
                        "Copy Sans"
                    }
                    ItButton {
                        variant: ItButtonVariant::Ghost,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::Copy,
                        onclick: move |_| {
                            state.write().trigger_copy("--it-font-mono", format_css_var_ref("--it-font-mono"));
                        },
                        "Copy Mono"
                    }
                }
            },
            div { class: "studio-stack-md",
                div { class: "studio-type-list",
                    for (token, cls, spec, sample) in TYPE_ROLES {
                        div { key: "{token}", class: "studio-type-row",
                            div { class: "studio-stack-sm",
                                span { class: "{cls}", "{sample}" }
                                span { class: "studio-mono", "{token}  ({spec})" }
                            }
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
                div { class: "studio-stack-sm",
                    span { class: "studio-popover-title", "Tabular Numeral Alignment (.it-num)" }
                    for (metric, col_a, col_b) in NUM_SPECIMENS {
                        div { key: "{metric}", class: "studio-type-row",
                            span { "{metric}" }
                            div { class: "studio-meta-row",
                                span { class: "it-num studio-mono studio-num-col", "{col_a}" }
                                span { class: "it-num studio-mono studio-num-col", "{col_b}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StaticInlineStyle(id: &'static str, css: &'static str) -> Element {
    rsx! { style { id: "{id}", "{css}" } }
}

/// Material 4px/8px spacing ruler driven strictly by `--it-space-*` tokens.
#[component]
pub fn SpacingRulerSection(state: Signal<StudioState>, resolved: ResolvedTheme) -> Element {
    let adaptive: [(&str, &str, &str); 3] = match resolved.density {
        Density::Comfortable => [
            ("--it-card-gap", "12px", "Card internal gap (Comfortable)"),
            ("--it-card-pad", "16px", "Card padding (Comfortable)"),
            ("--it-page-gap", "16px", "Page grid gap (Comfortable)"),
        ],
        Density::Compact => [
            ("--it-card-gap", "8px", "Card internal gap (Compact)"),
            ("--it-card-pad", "12px", "Card padding (Compact)"),
            ("--it-page-gap", "12px", "Page grid gap (Compact)"),
        ],
    };

    rsx! {
        ItCard {
            heading: "Material 4px/8px Spacing Ruler".to_string(),
            actions: rsx! {
                ItBadge { tone: ItTone::Neutral, "{resolved.density:?}" }
            },
            StaticInlineStyle { id: "studio-spacing-bars", css: SPACING_BAR_CSS }
            div { class: "studio-stack-sm",
                for (token, px, note) in SPACING_TOKENS.iter().copied().chain(adaptive) {
                    div { key: "{token}", class: "studio-space-row",
                        div { class: "studio-stack-sm",
                            span { class: "studio-mono", "{token}" }
                            span { class: "it-settings-meta", "{note}" }
                        }
                        span { class: "it-num studio-mono", "{px}" }
                        div { class: "studio-space-track",
                            div { class: "studio-space-bar", "data-studio-space": "{token}" }
                        }
                        ItButton {
                            variant: ItButtonVariant::Ghost,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Copy,
                            onclick: move |_| {
                                state.write().trigger_copy(token, format_css_var_ref(token));
                            },
                            "Copy"
                        }
                    }
                }
            }
        }
    }
}

/// Live border-radius preview honoring the active `CornerStyle` preset.
#[component]
pub fn RadiiSection(state: Signal<StudioState>, resolved: ResolvedTheme) -> Element {
    let items: [(&str, &str); 5] = match resolved.corners {
        CornerStyle::Sharp => [
            ("--it-radius-xs", "2px"),
            ("--it-radius-sm", "4px"),
            ("--it-radius-md", "6px"),
            ("--it-radius-lg", "8px"),
            ("--it-radius-pill", "999px"),
        ],
        CornerStyle::Modern => [
            ("--it-radius-xs", "4px"),
            ("--it-radius-sm", "6px"),
            ("--it-radius-md", "10px"),
            ("--it-radius-lg", "14px"),
            ("--it-radius-pill", "999px"),
        ],
        CornerStyle::Soft => [
            ("--it-radius-xs", "6px"),
            ("--it-radius-sm", "10px"),
            ("--it-radius-md", "14px"),
            ("--it-radius-lg", "20px"),
            ("--it-radius-pill", "999px"),
        ],
    };

    rsx! {
        ItCard {
            heading: "Border Radii".to_string(),
            actions: rsx! {
                ItBadge { tone: ItTone::Accent, "{resolved.corners:?}" }
            },
            StaticInlineStyle { id: "studio-radius-demos", css: RADIUS_DEMO_CSS }
            div { class: "studio-token-grid",
                for (token, px) in items {
                    div { key: "{token}", class: "studio-swatch-card",
                        div { class: "studio-radius-demo", "data-studio-radius": "{token}" }
                        div { class: "studio-toolbar-row",
                            span { class: "studio-mono", "{token}" }
                            span { class: "it-num studio-mono", "{px}" }
                        }
                        ItButton {
                            variant: ItButtonVariant::Ghost,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Copy,
                            onclick: move |_| {
                                state.write().trigger_copy(token, format_css_var_ref(token));
                            },
                            "Copy var"
                        }
                    }
                }
            }
        }
    }
}

/// Elevation tiers and side-by-side `Liquid` vs `Crisp` 3-plane glass comparison.
#[component]
pub fn ElevationGlassSection(state: Signal<StudioState>, resolved: ResolvedTheme) -> Element {
    let shadows = [
        ("--it-shadow-none", "Flat recessed controls"),
        ("--it-shadow-card", "Plane 1 tinted card rim and depth"),
        ("--it-shadow-popover", "Dropdowns, popovers, and InfoTips"),
        ("--it-shadow-modal", "Modals and overlay drawers"),
    ];

    rsx! {
        ItCard {
            heading: "Elevation & 3-Plane Glass".to_string(),
            actions: rsx! {
                ItBadge { tone: ItTone::Info, "{resolved.glass:?}" }
            },
            div { class: "studio-stack-md",
                div { class: "studio-glass-demo",
                    div { class: "studio-glass-plane", "data-it-glass": "liquid",
                        div { class: "studio-toolbar-row",
                            span { class: "it-card-title", "Liquid Plane" }
                            ItBadge { tone: ItTone::Accent, "20px leaf blur" }
                        }
                        p { class: "it-settings-meta",
                            "Plane 2 floating chrome (topbar/sidebar ::before, popover) applies blur; Plane 1 cards stay sharp."
                        }
                    }
                    div { class: "studio-glass-plane", "data-it-glass": "crisp",
                        div { class: "studio-toolbar-row",
                            span { class: "it-card-title", "Crisp Plane" }
                            ItBadge { tone: ItTone::Safe, "0px blur" }
                        }
                        p { class: "it-settings-meta",
                            "Solid opaque surface backing for zero compositor overdraw and gaming-safe rendering."
                        }
                    }
                }
                div { class: "studio-token-grid",
                    for (token, note) in shadows {
                        div { key: "{token}", class: "studio-swatch-card",
                            span { class: "studio-mono", "{token}" }
                            span { class: "it-settings-meta", "{note}" }
                            ItButton {
                                variant: ItButtonVariant::Ghost,
                                size: ItButtonSize::Sm,
                                leading_icon: IconId::Copy,
                                onclick: move |_| {
                                    state.write().trigger_copy(token, format_css_var_ref(token));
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

/// Canonical 11-tier `--it-z-*` stacking order table.
#[component]
pub fn ZIndexSection(state: Signal<StudioState>) -> Element {
    let col = |k: &str, l: &str, num: bool| ItTableColumn {
        key: k.into(),
        label: l.into(),
        sortable: false,
        numeric: num,
    };
    let columns = vec![
        col("token", "Token", false),
        col("value", "Layer", true),
        col("usage", "Purpose", false),
    ];
    let rows = Z_INDEX_TIERS
        .iter()
        .map(|(t, v, u)| ItTableRow {
            id: (*t).into(),
            cells: vec![(*t).into(), (*v).into(), (*u).into()],
            is_child: false,
            expandable: false,
            expanded: false,
        })
        .collect();

    rsx! {
        ItCard {
            heading: "Z-Index Layer Map (11 Tiers)".to_string(),
            actions: rsx! {
                ItButton {
                    variant: ItButtonVariant::Ghost,
                    size: ItButtonSize::Sm,
                    leading_icon: IconId::Copy,
                    onclick: move |_| {
                        let summary = Z_INDEX_TIERS
                            .iter()
                            .map(|(t, v, _)| format!("{t}: {v};"))
                            .collect::<Vec<_>>()
                            .join("\n");
                        state.write().trigger_copy("z-index map", summary);
                    },
                    "Copy All"
                }
            },
            ItDataTable { columns, rows }
        }
    }
}
