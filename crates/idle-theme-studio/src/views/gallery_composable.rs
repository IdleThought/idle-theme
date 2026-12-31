//! View 3 composable specimen cards mounted inside their semantic Gallery categories.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItCard, ItConfirmModal, ItField, ItFormGrid,
    ItInfoTip, ItInlineConfirm, ItInput, ItKpiTile, ItKpiVariant, ItPageHeader, ItSelect,
    ItSelectOption, ItSettingRow, ItSwitch, ItTabBar, ItTabItem, ItTabVariant, ItTile,
    ItTileHeader, ItTileTone, ItTone, ItToolbar,
};
use idle_theme_icons::IconId;

use crate::views::gallery::GalleryControls;

/// Page header and responsive toolbar specimens (`App Shell`).
#[component]
pub fn PageHeaderToolbarCard(controls: GalleryControls) -> Element {
    rsx! {
        ItCard { heading: "ItPageHeader & ItToolbar".to_string(),
            div { class: "studio-stack-md",
                ItPageHeader {
                    eyebrow: "Composable Suite".to_string(),
                    title: "Composable Workspace".to_string(),
                    subtitle: "Unified page chrome replacing app-local screen and page headers.".to_string(),
                    badge: rsx! { ItBadge { tone: ItTone::Safe, numeric: true, "RC" } },
                    actions: rsx! {
                        ItButton {
                            variant: ItButtonVariant::Primary,
                            size: controls.btn_size,
                            disabled: controls.disabled,
                            "Primary Action"
                        }
                    },
                }
                ItToolbar {
                    compact: true,
                    start: rsx! { ItBadge { tone: ItTone::Neutral, "Filter Bar" } },
                    end: rsx! {
                        ItButton {
                            variant: ItButtonVariant::Ghost,
                            size: ItButtonSize::Sm,
                            disabled: controls.disabled,
                            "Reset"
                        }
                    },
                    span { class: "it-settings-meta", "Responsive wrapping toolbar with start/end zones." }
                }
            }
        }
    }
}

/// Interactive composable tile and KPI v2 specimens (`Containers`).
#[component]
pub fn ComposableTilesCard() -> Element {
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
            "8 files",
            "Trusted-Types-safe DOM factories.",
        ),
    ];

    rsx! {
        ItCard { heading: "ItTile, ItTileHeader & ItKpiTile v2".to_string(),
            div { class: "studio-stack-md",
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
                                    actions: rsx! { ItBadge { tone: ItTone::Neutral, "v2" } },
                                }
                            },
                            footer: rsx! { span { class: "it-settings-meta", "Click to select tile" } },
                            span { class: "it-settings-meta", "{copy}" }
                        }
                    }
                }
                div { class: "studio-kpi-grid",
                    ItKpiTile {
                        label: "Strict Coverage".to_string(),
                        value: "5 / 5".to_string(),
                        delta: "+100%".to_string(),
                        variant: ItKpiVariant::Safe,
                        icon: IconId::ShieldCheck,
                        trend_tone: Some(ItTone::Safe),
                        tooltip: "All 5 consumer apps run legacy_stage = strict.".to_string(),
                        info_tip: "Verified via idle-theme-check lint.".to_string(),
                        footer: rsx! { span { class: "it-settings-meta", "No regressions" } },
                    }
                    ItKpiTile {
                        label: "TS Exports".to_string(),
                        value: "8".to_string(),
                        delta: "+2 new".to_string(),
                        variant: ItKpiVariant::Bordered,
                        icon: IconId::Terminal,
                        trend_tone: Some(ItTone::Info),
                        footer: rsx! { span { class: "it-settings-meta", "tooltip.ts + primitives.ts" } },
                    }
                }
            }
        }
    }
}

/// Tab bar variant showcase across underline, pill, and rail styles (`Containers`).
#[component]
pub fn TabBarVariantsCard(controls: GalleryControls) -> Element {
    let mut active_tab = use_signal(|| "overview".to_string());
    let tab_now = active_tab.read().clone();
    let items = vec![
        ItTabItem {
            id: "overview".to_string(),
            label: "Overview".to_string(),
            icon: Some(IconId::LayoutGrid),
            count: None,
            disabled: controls.disabled,
        },
        ItTabItem {
            id: "metrics".to_string(),
            label: "Metrics".to_string(),
            icon: Some(IconId::BarChart),
            count: Some(12),
            disabled: controls.disabled,
        },
        ItTabItem {
            id: "logs".to_string(),
            label: "Logs".to_string(),
            icon: Some(IconId::ScrollText),
            count: Some(4),
            disabled: controls.disabled,
        },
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

/// Composable form layout specimens (`Actions & Controls`).
#[component]
pub fn FormLayoutCard(controls: GalleryControls) -> Element {
    let mut name = use_signal(|| "studio-node".to_string());
    let mut mode = use_signal(|| "strict".to_string());
    let mut auto_sync = use_signal(|| true);

    rsx! {
        ItCard { heading: "ItField, ItSettingRow & ItFormGrid".to_string(),
            div { class: "studio-stack-md",
                ItFormGrid { columns: 2, compact: true,
                    ItField {
                        label: "Node Name".to_string(),
                        for_id: "form-node-name".to_string(),
                        hint: "Lowercase identifier.".to_string(),
                        info: "Displayed in cluster diagnostics.".to_string(),
                        required: true,
                        ItInput {
                            id: "form-node-name".to_string(),
                            value: name.read().clone(),
                            disabled: controls.disabled,
                            oninput: move |evt: FormEvent| name.set(evt.value()),
                        }
                    }
                    ItField {
                        label: "Validation Mode".to_string(),
                        for_id: "form-mode".to_string(),
                        hint: "Select lint enforcement stage.".to_string(),
                        ItSelect {
                            id: "form-mode".to_string(),
                            inline: true,
                            options: vec![
                                ItSelectOption::new("strict", "Strict"),
                                ItSelectOption::new("compat", "Compat"),
                            ],
                            value: mode.read().clone(),
                            disabled: controls.disabled,
                            onchange: move |evt: FormEvent| mode.set(evt.value()),
                        }
                    }
                }
                ItSettingRow {
                    label: "Auto-Sync Tokens".to_string(),
                    description: "Propagate theme updates across docked panes.".to_string(),
                    info: "Uses zero-blur Plane 1 surfaces.".to_string(),
                    disabled: controls.disabled,
                    ItSwitch {
                        checked: *auto_sync.read(),
                        label: "Enabled".to_string(),
                        disabled: controls.disabled,
                        on_toggle: move |v| auto_sync.set(v),
                    }
                }
            }
        }
    }
}

/// Rich slotted InfoTip v2, confirmation modal, and inline confirm specimens (`Feedback & Overlays`).
#[component]
pub fn ConfirmAndRichInfoTipCard(controls: GalleryControls) -> Element {
    let mut modal_open = use_signal(|| false);

    rsx! {
        ItCard { heading: "ItInfoTip v2, ItConfirmModal & ItInlineConfirm".to_string(),
            div { class: "studio-gallery-row",
                ItInfoTip {
                    heading: "Glossary Definition".to_string(),
                    aria_label: "About 3-Plane glass".to_string(),
                    trigger: rsx! { ItBadge { tone: ItTone::Info, "Rich InfoTip v2" } },
                    body: rsx! {
                        div { class: "studio-stack-sm",
                            span { "Hover, focus, or click to pin this rich multi-section popover." }
                            ItBadge { tone: ItTone::Safe, "Zero blur in Plane 1" }
                        }
                    },
                }
                ItButton {
                    variant: ItButtonVariant::Danger,
                    size: ItButtonSize::Sm,
                    disabled: controls.disabled,
                    onclick: move |_| modal_open.set(true),
                    "Open Confirm Modal"
                }
                ItInlineConfirm {
                    label: "Clear Cache".to_string(),
                    confirm_label: "Confirm".to_string(),
                    cancel_label: "Cancel".to_string(),
                    disabled: controls.disabled,
                }
            }
        }
        ItConfirmModal {
            open: *modal_open.read(),
            title: "Confirm Destructive Action".to_string(),
            confirm_label: "Proceed".to_string(),
            cancel_label: "Keep".to_string(),
            variant: ItButtonVariant::Danger,
            on_confirm: move |_| modal_open.set(false),
            on_cancel: move |_| modal_open.set(false),
            span { class: "it-settings-meta", "Composes ItModal with Escape and Cancel safety." }
        }
    }
}
