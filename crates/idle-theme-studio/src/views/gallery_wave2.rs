//! View 3 specimens for Wave 2 (`v0.2.0`) composable primitives.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItCard, ItConfirmModal, ItField, ItFormGrid,
    ItInfoTip, ItInlineConfirm, ItInput, ItKpiTile, ItKpiVariant, ItPageHeader, ItPanel, ItSelect,
    ItSelectOption, ItSettingRow, ItSlideConfirmVariant, ItSlideToConfirm, ItSwitch, ItTile,
    ItTileHeader, ItTileTone, ItTone, ItToolbar,
};
use idle_theme_icons::IconId;

use crate::views::gallery::GalleryControls;
use crate::views::gallery_wave2_data::Wave2DataShowcaseCard;

/// Live interactive showcase covering Wave 2A, 2B, 2C, and Tier 1 components.
#[component]
pub fn Wave2ShowcaseSection(controls: GalleryControls) -> Element {
    rsx! {
        div { class: "studio-stack-md",
            ItPanel {
                heading: "Wave 2 Composable Suite (v0.2.0)".to_string(),
                description: "Headers, toolbars, composable tiles, form rows, rich InfoTip v2, safety controls, composable table, chart chrome v2, and log console v2.".to_string(),
                HeaderAndTilesCard { controls }
                FormsAndSafetyCard { controls }
                Wave2DataShowcaseCard { controls }
            }
        }
    }
}

#[component]
fn HeaderAndTilesCard(controls: GalleryControls) -> Element {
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
        ItCard { heading: "ItPageHeader, ItToolbar, ItTile & ItKpiTile v2".to_string(),
            div { class: "studio-stack-md",
                ItPageHeader {
                    eyebrow: "v0.2.0 Preview".to_string(),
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

#[component]
fn FormsAndSafetyCard(controls: GalleryControls) -> Element {
    let mut name = use_signal(|| "wave2-node".to_string());
    let mut mode = use_signal(|| "strict".to_string());
    let mut auto_sync = use_signal(|| true);
    let mut reset_gen = use_signal(|| 0u64);
    let mut confirmed = use_signal(|| false);
    let mut modal_open = use_signal(|| false);

    rsx! {
        div { class: "studio-gallery-grid-wide",
            ItCard { heading: "ItField, ItSettingRow & ItFormGrid".to_string(),
                div { class: "studio-stack-md",
                    ItFormGrid { columns: 2, compact: true,
                        ItField {
                            label: "Node Name".to_string(),
                            for_id: "w2-node-name".to_string(),
                            hint: "Lowercase identifier.".to_string(),
                            info: "Displayed in cluster diagnostics.".to_string(),
                            required: true,
                            ItInput {
                                id: "w2-node-name".to_string(),
                                value: name.read().clone(),
                                disabled: controls.disabled,
                                oninput: move |evt: FormEvent| name.set(evt.value()),
                            }
                        }
                        ItField {
                            label: "Validation Mode".to_string(),
                            for_id: "w2-mode".to_string(),
                            hint: "Select lint enforcement stage.".to_string(),
                            ItSelect {
                                id: "w2-mode".to_string(),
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
            ItCard { heading: "ItInfoTip v2, ItSlideToConfirm & Dialogs".to_string(),
                div { class: "studio-stack-md",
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
                    ItSlideToConfirm {
                        label: "Slide to arm action".to_string(),
                        confirmed_label: "Action armed".to_string(),
                        variant: ItSlideConfirmVariant::Danger,
                        confirmed: *confirmed.read(),
                        disabled: controls.disabled,
                        reset_gen: *reset_gen.read(),
                        on_confirm: move |_| confirmed.set(true),
                    }
                    if *confirmed.read() {
                        ItButton {
                            variant: ItButtonVariant::Ghost,
                            size: ItButtonSize::Sm,
                            onclick: move |_| {
                                confirmed.set(false);
                                let next = *reset_gen.peek() + 1;
                                reset_gen.set(next);
                            },
                            "Reset Slide Control"
                        }
                    }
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
