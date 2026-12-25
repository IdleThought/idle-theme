//! View 2 companion panel: JSON import/validation, Rust snippet export, and AppData save.

use dioxus::prelude::*;
use idle_theme_core::{ThemeDefinition, ThemeRegistry, find_builtin_theme};
use idle_theme_dioxus::{
    ItAlertTone, ItBanner, ItButton, ItButtonGroup, ItButtonSize, ItButtonVariant, ItCard,
    ItSegmented, ItSegmentedOption, ItSettingsBanner, ItTextarea,
};
use idle_theme_icons::IconId;

use crate::snippets::{format_rust_palette_const, format_theme_json};
use crate::state::StudioState;

/// Validates canonical or legacy (`series_price`/`series_cpu`) theme JSON before import.
pub fn validate_import_json(
    _registry: &ThemeRegistry,
    raw: &str,
) -> Result<ThemeDefinition, ItSettingsBanner> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ItSettingsBanner::new(
            ItAlertTone::Warn,
            "Empty JSON payload",
            "Paste a canonical or legacy ThemeDefinition JSON document to import.",
        ));
    }
    let mut parsed = ThemeDefinition::from_json_str(trimmed).map_err(|err| {
        ItSettingsBanner::new(
            ItAlertTone::Danger,
            "Invalid theme JSON",
            format!("Could not parse theme JSON: {err}"),
        )
    })?;
    if find_builtin_theme(parsed.id.as_str()).is_some() {
        return Err(ItSettingsBanner::new(
            ItAlertTone::Danger,
            "Built-in ID collision",
            format!(
                "Theme ID '{}' is reserved by a built-in preset. Choose a unique custom ID.",
                parsed.id
            ),
        ));
    }
    parsed.is_builtin = false;
    Ok(parsed)
}

/// JSON import/export, Rust palette snippet exporter, and gated AppData save card.
#[component]
pub fn EditorImportExportCard(
    mut state: Signal<StudioState>,
    edited_theme: ThemeDefinition,
    #[props(optional)] initial_import_json: Option<String>,
    editor_banner: Signal<Option<ItSettingsBanner>>,
) -> Element {
    let initial_error = initial_import_json
        .as_deref()
        .and_then(|raw| validate_import_json(&state.read().registry, raw).err());
    let mut import_draft = use_signal(|| initial_import_json.clone().unwrap_or_default());
    let mut import_banner = use_signal(|| initial_error);
    let mut export_mode = use_signal(|| "json".to_string());

    let json_text =
        format_theme_json(&edited_theme).unwrap_or_else(|err| format!("/* error: {err} */"));
    let rust_text = format_rust_palette_const(&edited_theme);
    let active_mode = export_mode.read().clone();
    let preview_text = if active_mode == "rust" {
        rust_text.clone()
    } else {
        json_text.clone()
    };
    let persist_enabled = state.read().persist_enabled();
    let theme_for_export = edited_theme.clone();
    let current_import_banner = import_banner.read().clone();

    rsx! {
        ItCard { heading: "JSON Import / Export & Rust Snippet".to_string(),
            div { class: "studio-stack-md",
                div { class: "studio-stack-sm",
                    span { class: "studio-popover-title", "Import Theme JSON (Canonical or Legacy)" }
                    ItTextarea {
                        value: import_draft.read().clone(),
                        aria_label: "Theme JSON import payload".to_string(),
                        placeholder: "Paste canonical or legacy theme JSON (supports series_price/series_cpu)".to_string(),
                        rows: 5,
                        oninput: move |evt: FormEvent| import_draft.set(evt.value()),
                    }
                    if let Some(banner) = current_import_banner {
                        ItBanner { tone: banner.tone, heading: banner.heading, "{banner.message}" }
                    }
                    ItButtonGroup { aria_label: "Import theme actions".to_string(),
                        ItButton {
                            variant: ItButtonVariant::Primary,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Upload,
                            onclick: move |_| {
                                let raw = import_draft.read().clone();
                                let validation = {
                                    let snap = state.read();
                                    validate_import_json(&snap.registry, &raw)
                                };
                                match validation {
                                    Ok(_) => match state.write().import_custom_theme(&raw) {
                                        Ok(imported) => {
                                            let msg = format!("Imported and activated '{}'.", imported.name);
                                            let ok_banner = ItSettingsBanner::new(
                                                ItAlertTone::Safe,
                                                "Theme imported",
                                                msg,
                                            );
                                            import_banner.set(Some(ok_banner.clone()));
                                            editor_banner.set(Some(ok_banner));
                                        }
                                        Err(err) => {
                                            import_banner.set(Some(ItSettingsBanner::new(
                                                ItAlertTone::Danger,
                                                "Import failed",
                                                err,
                                            )));
                                        }
                                    },
                                    Err(err_banner) => {
                                        import_banner.set(Some(err_banner));
                                    }
                                }
                            },
                            "Apply JSON Import"
                        }
                    }
                }
                div { class: "studio-stack-sm",
                    div { class: "studio-toolbar-row",
                        span { class: "studio-popover-title", "Export Preview" }
                        ItSegmented {
                            options: vec![
                                ItSegmentedOption { value: "json".into(), label: "Theme JSON".into(), icon: None, disabled: false },
                                ItSegmentedOption { value: "rust".into(), label: "Rust Snippet".into(), icon: None, disabled: false },
                            ],
                            value: active_mode,
                            aria_label: "Export format".to_string(),
                            on_change: move |val| export_mode.set(val),
                        }
                    }
                    ItTextarea {
                        value: preview_text,
                        aria_label: "Theme export preview".to_string(),
                        readonly: true,
                        rows: 9,
                    }
                    ItButtonGroup { aria_label: "Export actions".to_string(),
                        ItButton {
                            variant: ItButtonVariant::Primary,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Copy,
                            onclick: move |_| {
                                state.write().trigger_copy("theme JSON", json_text.clone());
                            },
                            "Copy Theme JSON"
                        }
                        ItButton {
                            variant: ItButtonVariant::Default,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Copy,
                            onclick: move |_| {
                                state.write().trigger_copy("Rust palette snippet", rust_text.clone());
                            },
                            "Copy Rust Palette Snippet"
                        }
                        ItButton {
                            variant: ItButtonVariant::Default,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Save,
                            disabled: !persist_enabled,
                            onclick: move |_| {
                                match state.write().export_theme_to_appdata(&theme_for_export) {
                                    Ok(_) => editor_banner.set(Some(ItSettingsBanner::new(
                                        ItAlertTone::Safe,
                                        "Exported to AppData",
                                        "Saved JSON into Studio AppData exports directory.",
                                    ))),
                                    Err(err) => editor_banner.set(Some(ItSettingsBanner::new(
                                        ItAlertTone::Danger,
                                        "Export failed",
                                        err,
                                    ))),
                                }
                            },
                            "Export JSON to AppData"
                        }
                    }
                }
            }
        }
    }
}
