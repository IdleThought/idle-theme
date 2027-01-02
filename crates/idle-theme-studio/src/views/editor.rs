//! View 2 (`Theme Editor`): selector, duplicate/delete, and live 20-slot palette editor.

use std::borrow::Cow;
use std::collections::BTreeMap;

use dioxus::prelude::*;
use idle_theme_core::{ThemeDefinition, ThemeKind, evaluate_theme_wcag, round2};
use idle_theme_dioxus::{
    ItAlertTone, ItBadge, ItBanner, ItButton, ItButtonGroup, ItButtonSize, ItButtonVariant, ItCard,
    ItCardVariant, ItInput, ItSegmented, ItSegmentedOption, ItSelect, ItSelectOption,
    ItSettingsBanner, ItSplitLayout, ItSplitPane, ItTone, wcag_headline_badge,
};
use idle_theme_icons::IconId;

use crate::state::StudioState;
use crate::views::editor_audit::{AccentPolarityTesterCard, EditorPreviewCard, WcagAuditCard};
use crate::views::editor_export::EditorImportExportCard;
use crate::views::editor_slots::SlotGroupsCard;

/// Default route component for View 2 (`Theme Editor`).
#[component]
pub fn ThemeEditorView(state: Signal<StudioState>) -> Element {
    rsx! { ThemeEditorPanel { state } }
}

/// Testable View 2 panel accepting optional pre-seeded import JSON and status banner.
#[component]
pub fn ThemeEditorPanel(
    state: Signal<StudioState>,
    #[props(optional)] initial_import_json: Option<String>,
    #[props(optional)] initial_banner: Option<ItSettingsBanner>,
) -> Element {
    let mut last_theme_id = use_signal(String::new);
    let mut hex_drafts = use_signal(BTreeMap::<&'static str, String>::new);
    let mut hex_errors = use_signal(BTreeMap::<&'static str, String>::new);
    let mut confirm_delete = use_signal(|| false);
    let editor_banner = use_signal(|| initial_banner);

    let editor_memo = use_memo(move || {
        let st = state.read();
        let resolved = st.resolved_theme();
        let active_id = resolved.theme_id().to_string();
        let edited_theme = st
            .registry
            .get(&active_id)
            .cloned()
            .unwrap_or_else(|| st.registry.builtin_themes()[0].clone());
        (
            active_id,
            edited_theme,
            st.series_namespace(),
            st.inspect_spacing,
        )
    });
    let (active_id, edited_theme, ns, inspect_spacing) = editor_memo.read().clone();

    if *last_theme_id.peek() != active_id {
        last_theme_id.set(active_id.clone());
        hex_drafts.write().clear();
        hex_errors.write().clear();
        confirm_delete.set(false);
    }

    let report = evaluate_theme_wcag(&edited_theme);
    let min_ratio = report.min_ratio();
    let (wcag_tone, wcag_icon, wcag_grade) = wcag_headline_badge(min_ratio);
    let is_builtin = edited_theme.is_builtin;

    rsx! {
        div { class: "studio-view-stack",
            ItCard {
                variant: ItCardVariant::Plain,
                heading: "Theme Editor".to_string(),
                subtitle: "Author custom 20-slot palettes, audit live WCAG 2.1 contrast and accent polarity, and export JSON or Rust snippets.".to_string(),
                actions: rsx! {
                    ItBadge {
                        tone: if is_builtin { ItTone::Neutral } else { ItTone::Accent },
                        leading_icon: if is_builtin { IconId::Lock } else { IconId::Check },
                        if is_builtin { "Locked Built-In" } else { "Editable Custom" }
                    }
                    ItBadge { tone: wcag_tone, leading_icon: wcag_icon,
                        span { class: "it-num", "{wcag_grade} {round2(min_ratio):.2}:1" }
                    }
                    if inspect_spacing {
                        span { class: "studio-inspect-chip", "data-it-inspect=\"spacing\"" }
                    }
                },
                ItSplitPane {
                    layout: ItSplitLayout::AsideRight,
                    primary: rsx! {
                        div { class: "studio-stack-md",
                            EditorLifecycleCard {
                                state,
                                edited_theme: edited_theme.clone(),
                                confirm_delete,
                                editor_banner,
                                hex_errors,
                            }
                            SlotGroupsCard {
                                state,
                                edited_theme: edited_theme.clone(),
                                ns,
                                hex_drafts,
                                hex_errors,
                            }
                        }
                    },
                    secondary: rsx! {
                        div { class: "studio-stack-md",
                            EditorPreviewCard { state, edited_theme: edited_theme.clone() }
                            WcagAuditCard { edited_theme: edited_theme.clone() }
                            AccentPolarityTesterCard { state, edited_theme: edited_theme.clone() }
                            EditorImportExportCard {
                                state,
                                edited_theme,
                                initial_import_json,
                                editor_banner,
                            }
                        }
                    },
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct EditorLifecycleCardProps {
    state: Signal<StudioState>,
    edited_theme: ThemeDefinition,
    confirm_delete: Signal<bool>,
    editor_banner: Signal<Option<ItSettingsBanner>>,
    hex_errors: Signal<BTreeMap<&'static str, String>>,
}

#[component]
fn EditorLifecycleCard(mut props: EditorLifecycleCardProps) -> Element {
    let options_memo = use_memo(move || {
        props
            .state
            .read()
            .registry
            .all_themes()
            .map(|def| {
                let suffix = if def.is_builtin { "Built-in" } else { "Custom" };
                ItSelectOption {
                    value: def.id.to_string(),
                    label: format!("{} ({suffix})", def.name),
                    disabled: false,
                }
            })
            .collect::<Vec<_>>()
    });
    let options = options_memo.read().clone();
    let theme_id = props.edited_theme.id.as_str().to_string();
    let is_builtin = props.edited_theme.is_builtin;
    let dup_source = theme_id.clone();
    let dup_source_banner = theme_id.clone();
    let delete_id = theme_id.clone();
    let theme_for_name = props.edited_theme.clone();
    let theme_for_kind = props.edited_theme.clone();

    let error_count = props.hex_errors.read().len();
    let banner = props.editor_banner.read().clone();
    let kind_val = match props.edited_theme.kind {
        ThemeKind::Dark => "dark",
        ThemeKind::Light => "light",
    };

    rsx! {
        ItCard {
            heading: "Theme Selector & Lifecycle".to_string(),
            div { class: "studio-stack-sm",
                ItSelect {
                    options,
                    value: theme_id.clone(),
                    aria_label: "Select theme to edit".to_string(),
                    onchange: move |evt: FormEvent| {
                        props.state.write().select_theme(&evt.value());
                    },
                }
                ItButtonGroup { aria_label: "Theme lifecycle actions".to_string(),
                    ItButton {
                        variant: ItButtonVariant::Primary,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::Copy,
                        onclick: move |_| {
                            let res = props.state.write().duplicate_theme_as_custom(&dup_source);
                            match res {
                                Ok(created) => props.editor_banner.set(Some(ItSettingsBanner::new(
                                    ItAlertTone::Safe,
                                    "Custom copy created",
                                    format!("Now editing '{}'.", created.name),
                                ))),
                                Err(err) => props.editor_banner.set(Some(ItSettingsBanner::new(
                                    ItAlertTone::Danger,
                                    "Duplicate failed",
                                    err,
                                ))),
                            }
                        },
                        "Duplicate as Custom"
                    }
                    ItButton {
                        variant: ItButtonVariant::Danger,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::Trash,
                        disabled: is_builtin,
                        onclick: move |_| props.confirm_delete.set(true),
                        "Delete Custom"
                    }
                }
                if is_builtin {
                    ItBanner {
                        tone: ItAlertTone::Info,
                        heading: "Built-in theme (read-only)".to_string(),
                        actions: rsx! {
                            ItButton {
                                variant: ItButtonVariant::Primary,
                                size: ItButtonSize::Sm,
                                leading_icon: IconId::Copy,
                                onclick: move |_| {
                                    let _ = props.state.write().duplicate_theme_as_custom(&dup_source_banner);
                                },
                                "Duplicate as Custom"
                            }
                        },
                        "Built-in presets cannot be modified directly. Duplicate to unlock all 20 palette slots."
                    }
                } else {
                    div { class: "it-settings-row",
                        ItInput {
                            value: props.edited_theme.name.to_string(),
                            aria_label: "Custom theme display name".to_string(),
                            placeholder: "Theme display name".to_string(),
                            oninput: move |evt: FormEvent| {
                                let mut next = theme_for_name.clone();
                                next.name = Cow::Owned(evt.value());
                                let _ = props.state.write().upsert_custom_theme(next);
                            },
                        }
                        ItSegmented {
                            options: vec![
                                ItSegmentedOption { value: "dark".into(), label: "Dark".into(), icon: Some(IconId::Moon), disabled: false },
                                ItSegmentedOption { value: "light".into(), label: "Light".into(), icon: Some(IconId::Sun), disabled: false },
                            ],
                            value: kind_val.to_string(),
                            aria_label: "Custom theme polarity".to_string(),
                            on_change: move |val: String| {
                                let mut next = theme_for_kind.clone();
                                next.kind = if val == "light" { ThemeKind::Light } else { ThemeKind::Dark };
                                let _ = props.state.write().upsert_custom_theme(next);
                            },
                        }
                        ItBadge { tone: ItTone::Muted, "{theme_id}" }
                    }
                }
                if !is_builtin && *props.confirm_delete.read() {
                    ItBanner {
                        tone: ItAlertTone::Danger,
                        heading: "Delete custom theme?".to_string(),
                        actions: rsx! {
                            ItButtonGroup { aria_label: "Confirm delete".to_string(),
                                ItButton {
                                    variant: ItButtonVariant::Ghost,
                                    size: ItButtonSize::Sm,
                                    onclick: move |_| props.confirm_delete.set(false),
                                    "Cancel"
                                }
                                ItButton {
                                    variant: ItButtonVariant::Danger,
                                    size: ItButtonSize::Sm,
                                    leading_icon: IconId::Trash,
                                    onclick: move |_| {
                                        props.confirm_delete.set(false);
                                        match props.state.write().delete_custom_theme(&delete_id) {
                                            Ok(rem) => props.editor_banner.set(Some(ItSettingsBanner::new(
                                                ItAlertTone::Info,
                                                "Deleted custom theme",
                                                format!("Removed '{}'.", rem.name),
                                            ))),
                                            Err(err) => props.editor_banner.set(Some(ItSettingsBanner::new(
                                                ItAlertTone::Danger,
                                                "Delete failed",
                                                err,
                                            ))),
                                        }
                                    },
                                    "Confirm Delete"
                                }
                            }
                        },
                        "This permanently removes the custom theme from Studio state."
                    }
                }
                if error_count > 0 {
                    ItBanner {
                        tone: ItAlertTone::Danger,
                        heading: format!("{error_count} invalid hex value(s)"),
                        "Use exact 7-character #rrggbb hex notation. Valid slots remain active."
                    }
                }
                if let Some(b) = banner {
                    ItBanner { tone: b.tone, heading: b.heading, "{b.message}" }
                }
            }
        }
    }
}
