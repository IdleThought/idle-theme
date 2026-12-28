//! Section 9 — Custom Theme Studio: 20-slot editor, duplicate, JSON import/export, 2-step delete.

use std::borrow::Cow;

use dioxus::prelude::*;
use idle_theme_core::{HexColor, ThemeDefinition, ThemeKind, evaluate_theme_wcag};
use idle_theme_css::SeriesNamespace;
use idle_theme_icons::IconId;

use crate::containers::{ItCard, ItDisclosure};
use crate::controls_buttons::{
    ItButton, ItButtonGroup, ItButtonSize, ItButtonVariant, ItSegmented, ItSegmentedOption,
};
use crate::controls_inputs::{ItInput, ItTextarea};
use crate::data::{ItBadge, ItTone};
use crate::feedback::{ItAlertTone, ItBanner};

use super::types::{ItSettingsBanner, series_slot_label, update_palette_slot, wcag_headline_badge};

/// Properties for [`StudioEditorSection`].
#[derive(Props, Clone, PartialEq)]
pub struct StudioEditorSectionProps {
    /// Theme definition currently open in the editor.
    pub active_theme: ThemeDefinition,
    /// Domain namespace controlling friendly labels for `series_1..8`.
    pub series_namespace: SeriesNamespace,
    /// Pretty-printed JSON representation of `active_theme` for export view.
    pub exported_json: String,
    /// Optional status/error banner passed down by parent panel or host.
    #[props(optional)]
    pub status_banner: Option<ItSettingsBanner>,
    /// Optional custom theme ID showing inline 2-step delete confirmation.
    #[props(optional)]
    pub confirm_delete_theme_id: Option<String>,
    /// Optional pre-populated JSON import buffer (opens import drawer on SSR/initial render).
    #[props(optional)]
    pub initial_import_json: Option<String>,
    /// Invoked when user clicks `"Duplicate as Custom"`.
    pub on_duplicate: EventHandler<()>,
    /// Invoked when user applies an imported JSON payload.
    pub on_import_json: EventHandler<String>,
    /// Invoked when user confirms deleting the active custom theme.
    pub on_delete_confirm: EventHandler<String>,
    /// Invoked when user edits metadata or a palette slot on a custom theme.
    pub on_update_custom: EventHandler<ThemeDefinition>,
}

/// Section 9: 20-slot palette editor across 5 `ItDisclosure` groups plus JSON import/export.
#[component]
pub fn StudioEditorSection(props: StudioEditorSectionProps) -> Element {
    let mut show_import = use_signal(|| props.initial_import_json.is_some());
    let mut import_draft = use_signal(|| props.initial_import_json.clone().unwrap_or_default());
    let mut show_export = use_signal(|| false);
    let mut copied_export = use_signal(|| false);
    let mut pending_delete = use_signal(|| false);

    let theme = props.active_theme.clone();
    let is_builtin = theme.is_builtin;
    let theme_id = theme.id.as_str().to_string();
    let wcag = evaluate_theme_wcag(&theme);
    let min_ratio = wcag.min_ratio();
    let (grade_tone, grade_icon, grade_label) = wcag_headline_badge(min_ratio);
    let confirm_delete = !is_builtin
        && (*pending_delete.read()
            || props.confirm_delete_theme_id.as_deref() == Some(theme_id.as_str()));

    let slot_groups = build_slot_groups(&theme, props.series_namespace);

    rsx! {
        ItCard {
            heading: "Custom Theme Studio",
            actions: rsx! {
                ItBadge {
                    tone: if is_builtin { ItTone::Neutral } else { ItTone::Accent },
                    leading_icon: if is_builtin { IconId::Lock } else { IconId::Check },
                    if is_builtin { "Locked Built-In" } else { "Editable Custom" }
                }
                ItBadge { tone: grade_tone, leading_icon: grade_icon,
                    span { class: "it-num", "{min_ratio:.1}:1 {grade_label}" }
                }
            },
            div { class: "it-studio-editor",
                div { class: "it-studio-toolbar",
                    ItButton {
                        variant: ItButtonVariant::Primary,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::Copy,
                        onclick: move |_| props.on_duplicate.call(()),
                        "Duplicate as Custom"
                    }
                    ItButton {
                        variant: ItButtonVariant::Default,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::Upload,
                        onclick: move |_| {
                            let next = !*show_import.read();
                            show_import.set(next);
                        },
                        "Import JSON"
                    }
                    ItButton {
                        variant: ItButtonVariant::Default,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::Download,
                        onclick: move |_| {
                            let next = !*show_export.read();
                            show_export.set(next);
                            copied_export.set(false);
                        },
                        "Export JSON"
                    }
                    ItButton {
                        variant: ItButtonVariant::Danger,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::Trash,
                        disabled: is_builtin,
                        onclick: move |_| pending_delete.set(true),
                        "Delete Custom"
                    }
                }
                if let Some(banner) = props.status_banner {
                    ItBanner { tone: banner.tone, heading: banner.heading, live: true, "{banner.message}" }
                }
                if confirm_delete {
                    {
                        let delete_id = theme_id.clone();
                        let display_name = theme.name.to_string();
                        rsx! {
                            ItBanner {
                                tone: ItAlertTone::Danger,
                                heading: "Delete custom theme?",
                                actions: rsx! {
                                    ItButtonGroup { aria_label: "Delete confirmation",
                                        ItButton {
                                            variant: ItButtonVariant::Ghost,
                                            size: ItButtonSize::Sm,
                                            onclick: move |_| pending_delete.set(false),
                                            "Cancel"
                                        }
                                        ItButton {
                                            variant: ItButtonVariant::Danger,
                                            size: ItButtonSize::Sm,
                                            leading_icon: IconId::Trash,
                                            onclick: move |_| {
                                                pending_delete.set(false);
                                                props.on_delete_confirm.call(delete_id.clone());
                                            },
                                            "Confirm Delete"
                                        }
                                    }
                                },
                                "Remove '{display_name}' from custom themes. Built-in themes stay unchanged."
                            }
                        }
                    }
                }
                if is_builtin {
                    ItBanner { tone: ItAlertTone::Info,
                        "Built-in themes are locked. Duplicate as Custom to edit metadata or palette slots."
                    }
                } else {
                    {
                        let theme_for_name = theme.clone();
                        let theme_for_kind = theme.clone();
                        let kind_val = match theme.kind {
                            ThemeKind::Dark => "dark",
                            ThemeKind::Light => "light",
                        };
                        rsx! {
                            div { class: "it-settings-row",
                                ItInput {
                                    value: theme.name.to_string(),
                                    aria_label: "Custom theme display name",
                                    placeholder: "Theme display name",
                                    oninput: move |evt: FormEvent| {
                                        let mut updated = theme_for_name.clone();
                                        updated.name = Cow::Owned(evt.value());
                                        props.on_update_custom.call(updated);
                                    },
                                }
                                ItSegmented {
                                    options: vec![
                                        ItSegmentedOption {
                                            value: "dark".to_string(),
                                            label: "Dark".to_string(),
                                            icon: Some(IconId::Moon),
                                            disabled: false,
                                        },
                                        ItSegmentedOption {
                                            value: "light".to_string(),
                                            label: "Light".to_string(),
                                            icon: Some(IconId::Sun),
                                            disabled: false,
                                        },
                                    ],
                                    value: kind_val,
                                    aria_label: "Custom theme polarity",
                                    on_change: move |val: String| {
                                        let mut updated = theme_for_kind.clone();
                                        updated.kind = match val.as_str() {
                                            "light" => ThemeKind::Light,
                                            _ => ThemeKind::Dark,
                                        };
                                        props.on_update_custom.call(updated);
                                    },
                                }
                                ItBadge { tone: ItTone::Muted, "{theme_id}" }
                            }
                        }
                    }
                }
                if *show_import.read() {
                    div { class: "it-studio-editor",
                        ItTextarea {
                            value: import_draft.read().clone(),
                            aria_label: "Custom theme JSON payload",
                            placeholder: "Paste canonical or legacy theme JSON",
                            rows: 6,
                            oninput: move |evt: FormEvent| import_draft.set(evt.value()),
                        }
                        ItButtonGroup { aria_label: "Import actions",
                            ItButton {
                                variant: ItButtonVariant::Primary,
                                size: ItButtonSize::Sm,
                                leading_icon: IconId::Upload,
                                onclick: move |_| {
                                    let payload = import_draft.read().clone();
                                    props.on_import_json.call(payload);
                                },
                                "Apply Import"
                            }
                            ItButton {
                                variant: ItButtonVariant::Ghost,
                                size: ItButtonSize::Sm,
                                onclick: move |_| show_import.set(false),
                                "Close"
                            }
                        }
                    }
                }
                if *show_export.read() {
                    div { class: "it-studio-editor",
                        ItTextarea {
                            value: props.exported_json,
                            aria_label: "Exported theme JSON",
                            readonly: true,
                            rows: 8,
                        }
                        ItButtonGroup { aria_label: "Export actions",
                            ItButton {
                                variant: ItButtonVariant::Default,
                                size: ItButtonSize::Sm,
                                leading_icon: if *copied_export.read() {
                                    IconId::Check
                                } else {
                                    IconId::Copy
                                },
                                onclick: move |_| copied_export.set(true),
                                if *copied_export.read() { "Copied" } else { "Copy Ready" }
                            }
                            ItButton {
                                variant: ItButtonVariant::Ghost,
                                size: ItButtonSize::Sm,
                                onclick: move |_| show_export.set(false),
                                "Close"
                            }
                        }
                    }
                }
                for (group_idx, (title, slots)) in slot_groups.into_iter().enumerate() {
                    ItDisclosure {
                        key: "{title}",
                        summary: title,
                        open: group_idx == 0,
                        div { class: "it-slot-grid",
                            for (slot_key, label, color) in slots {
                                {
                                    let theme_for_slot = theme.clone();
                                    let hex_value = color.to_hex_string();
                                    let input_label = format!("{label} color");
                                    rsx! {
                                        div { key: "{slot_key}", class: "it-slot-row",
                                            div { class: "it-slot-label",
                                                span { "{label}" }
                                                span { class: "it-slot-key", "{slot_key}" }
                                            }
                                            input {
                                                r#type: "color",
                                                class: "it-color-input",
                                                aria_label: "{input_label}",
                                                value: "{hex_value}",
                                                disabled: is_builtin,
                                                oninput: move |evt| {
                                                    if !is_builtin
                                                        && let Ok(parsed) = HexColor::parse(&evt.value())
                                                    {
                                                        let mut updated = theme_for_slot.clone();
                                                        if update_palette_slot(
                                                            &mut updated.palette,
                                                            slot_key,
                                                            parsed,
                                                        ) {
                                                            props.on_update_custom.call(updated);
                                                        }
                                                    }
                                                },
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
}

type SlotTuple = (&'static str, &'static str, HexColor);

fn build_slot_groups(
    theme: &ThemeDefinition,
    ns: SeriesNamespace,
) -> Vec<(String, Vec<SlotTuple>)> {
    let p = theme.palette;
    let surfaces = vec![
        ("bg_canvas", "Canvas Background", p.bg_canvas),
        ("bg_surface", "Surface", p.bg_surface),
        ("bg_elevated", "Elevated Surface", p.bg_elevated),
        ("border_default", "Default Border", p.border_default),
    ];
    let text = vec![
        ("text_primary", "Primary Text", p.text_primary),
        ("text_secondary", "Secondary Text", p.text_secondary),
        ("text_muted", "Muted Text", p.text_muted),
    ];
    let accents = vec![
        ("accent_primary", "Primary Accent", p.accent_primary),
        ("accent_secondary", "Secondary Accent", p.accent_secondary),
    ];
    let status = vec![
        ("status_safe", "Safe Status", p.status_safe),
        ("status_warn", "Warn Status", p.status_warn),
        ("status_danger", "Danger Status", p.status_danger),
    ];
    let series_colors = p.series();
    let series: Vec<SlotTuple> = [
        "series_1", "series_2", "series_3", "series_4", "series_5", "series_6", "series_7",
        "series_8",
    ]
    .into_iter()
    .enumerate()
    .map(|(idx, key)| (key, series_slot_label(idx, ns), series_colors[idx]))
    .collect();

    vec![
        ("Surfaces (4)".to_string(), surfaces),
        ("Text (3)".to_string(), text),
        ("Accents (2)".to_string(), accents),
        ("Status (3)".to_string(), status),
        ("Chart Series (8)".to_string(), series),
    ]
}
