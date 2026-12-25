//! View 2 companion panel: grouped 20-slot color picker and validated hex editor.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use idle_theme_core::{HexColor, ThemeDefinition, WcagGrade, contrast_ratio, round2};
use idle_theme_css::SeriesNamespace;
use idle_theme_dioxus::{
    ItBadge, ItCard, ItDisclosure, ItInput, ItTone, series_slot_label, update_palette_slot,
};

use crate::state::StudioState;

/// Properties for [`SlotGroupsCard`].
#[derive(Props, Clone, PartialEq)]
pub struct SlotGroupsCardProps {
    pub state: Signal<StudioState>,
    pub edited_theme: ThemeDefinition,
    pub ns: SeriesNamespace,
    pub hex_drafts: Signal<BTreeMap<&'static str, String>>,
    pub hex_errors: Signal<BTreeMap<&'static str, String>>,
}

/// 5 collapsible disclosure groups editing all 20 canonical palette slots.
#[component]
pub fn SlotGroupsCard(mut props: SlotGroupsCardProps) -> Element {
    let groups = build_editor_groups(&props.edited_theme, props.ns);
    let is_builtin = props.edited_theme.is_builtin;
    let surface = props.edited_theme.palette.bg_surface;
    let canvas = props.edited_theme.palette.bg_canvas;

    rsx! {
        ItCard { heading: "20-Slot Color Editor".to_string(),
            div { class: "studio-stack-sm",
                for (g_idx, (title, slots)) in groups.into_iter().enumerate() {
                    ItDisclosure {
                        key: "{title}",
                        summary: title,
                        open: g_idx < 2,
                        div { class: "studio-stack-sm",
                            for (slot_key, label, color) in slots {
                                {
                                    let hex = color.to_hex_string();
                                    let draft = props.hex_drafts.read().get(slot_key).cloned().unwrap_or_else(|| hex.clone());
                                    let slot_err = props.hex_errors.read().get(slot_key).cloned();
                                    let bg_ref = if slot_key == "bg_surface" || slot_key == "bg_elevated" { canvas } else { surface };
                                    let ratio = contrast_ratio(color.as_rgb(), bg_ref.as_rgb());
                                    let grade = WcagGrade::from_ratio(ratio);
                                    let tone = match grade {
                                        WcagGrade::Aaa | WcagGrade::Aa => ItTone::Safe,
                                        WcagGrade::AaLarge => ItTone::Warn,
                                        WcagGrade::Fail => ItTone::Danger,
                                    };
                                    let theme_picker = props.edited_theme.clone();
                                    let theme_text = props.edited_theme.clone();
                                    rsx! {
                                        div { key: "{slot_key}", class: "studio-editor-slot",
                                            div { class: "studio-stack-sm",
                                                span { "{label}" }
                                                span { class: "studio-mono", "{slot_key}" }
                                            }
                                            input {
                                                r#type: "color",
                                                class: "it-color-input",
                                                aria_label: "{label} color picker",
                                                value: "{hex}",
                                                disabled: is_builtin,
                                                oninput: move |evt| {
                                                    if !is_builtin && let Ok(parsed) = HexColor::parse(&evt.value()) {
                                                        props.hex_drafts.write().remove(slot_key);
                                                        props.hex_errors.write().remove(slot_key);
                                                        let mut next = theme_picker.clone();
                                                        if update_palette_slot(&mut next.palette, slot_key, parsed) {
                                                            let _ = props.state.write().upsert_custom_theme(next);
                                                        }
                                                    }
                                                },
                                            }
                                            ItInput {
                                                value: draft,
                                                aria_label: format!("{label} hex value"),
                                                placeholder: "Hex (#rrggbb)".to_string(),
                                                readonly: is_builtin,
                                                error: slot_err,
                                                oninput: move |evt: FormEvent| {
                                                    if is_builtin { return; }
                                                    let raw = evt.value();
                                                    props.hex_drafts.write().insert(slot_key, raw.clone());
                                                    match HexColor::parse(raw.trim()) {
                                                        Ok(parsed) => {
                                                            props.hex_errors.write().remove(slot_key);
                                                            let mut next = theme_text.clone();
                                                            if update_palette_slot(&mut next.palette, slot_key, parsed) {
                                                                let _ = props.state.write().upsert_custom_theme(next);
                                                            }
                                                        }
                                                        Err(err) => {
                                                            props.hex_errors.write().insert(slot_key, err.to_string());
                                                        }
                                                    }
                                                },
                                            }
                                            ItBadge { tone,
                                                span { class: "it-num", "{grade.as_str()} {round2(ratio):.1}:1" }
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

type SlotEntry = (&'static str, &'static str, HexColor);

fn build_editor_groups(
    theme: &ThemeDefinition,
    ns: SeriesNamespace,
) -> Vec<(String, Vec<SlotEntry>)> {
    let p = theme.palette;
    let series_vals = p.series();
    let series = [
        "series_1", "series_2", "series_3", "series_4", "series_5", "series_6", "series_7",
        "series_8",
    ]
    .into_iter()
    .enumerate()
    .map(|(i, k)| (k, series_slot_label(i, ns), series_vals[i]))
    .collect();
    vec![
        (
            "Surfaces & Borders (4)".into(),
            vec![
                ("bg_canvas", "Canvas Background", p.bg_canvas),
                ("bg_surface", "Surface", p.bg_surface),
                ("bg_elevated", "Elevated Surface", p.bg_elevated),
                ("border_default", "Default Border", p.border_default),
            ],
        ),
        (
            "Text Hierarchy (3)".into(),
            vec![
                ("text_primary", "Primary Text", p.text_primary),
                ("text_secondary", "Secondary Text", p.text_secondary),
                ("text_muted", "Muted Text", p.text_muted),
            ],
        ),
        (
            "Accents (2)".into(),
            vec![
                ("accent_primary", "Primary Accent", p.accent_primary),
                ("accent_secondary", "Secondary Accent", p.accent_secondary),
            ],
        ),
        (
            "Status Semantics (3)".into(),
            vec![
                ("status_safe", "Safe Status", p.status_safe),
                ("status_warn", "Warn Status", p.status_warn),
                ("status_danger", "Danger Status", p.status_danger),
            ],
        ),
        ("Chart Series (8)".into(), series),
    ]
}
