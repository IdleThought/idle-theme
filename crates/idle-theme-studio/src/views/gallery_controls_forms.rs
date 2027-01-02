//! View 3 Category C companion card: inputs, select, slider, hotkey input, field, and setting row.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItCard, ItField, ItHotkeyInput, ItInput, ItSearchInput, ItSecretInput, ItSelect,
    ItSelectOption, ItSettingRow, ItSlider, ItSwitch, ItTextarea,
};
use idle_theme_icons::IconId;

use crate::views::gallery::GalleryControls;

/// Inputs, search, secret, textarea, select, detented slider, hotkey input, `ItField`, and `ItSettingRow`.
#[component]
pub fn InputsAndFormRowsCard(controls: GalleryControls) -> Element {
    let mut text_val = use_signal(|| "idle-studio-node-01".to_string());
    let mut search_val = use_signal(String::new);
    let mut secret_val = use_signal(String::new);
    let mut secret_mask = use_signal(|| Some("Configured (****1234)".to_string()));
    let mut note_val = use_signal(|| "Token-driven multiline note specimen.".to_string());
    let mut select_val = use_signal(|| "liquid".to_string());
    let mut slider_val = use_signal(|| 65.0_f64);
    let mut gain_pct = use_signal(|| 100.0_f64);
    let mut mute_key = use_signal(|| Some("Ctrl+Shift+M".to_string()));
    let mut ptt_key = use_signal(|| None::<String>);
    let mut mode = use_signal(|| "strict".to_string());
    let mut auto_sync = use_signal(|| true);
    let err_msg = controls
        .error
        .then(|| "Validation error: review field value.".to_string());

    rsx! {
        div { class: "studio-gallery-grid-wide",
            ItCard { heading: "Inputs, Select & Range Slider".to_string(),
                div { class: "studio-stack-sm",
                    ItInput {
                        id: "gallery-demo-input".to_string(),
                        value: text_val.read().clone(),
                        placeholder: "Enter host label...".to_string(),
                        aria_label: "Host label input".to_string(),
                        leading_icon: IconId::Terminal,
                        error: err_msg.clone(),
                        disabled: controls.disabled,
                        oninput: move |evt: FormEvent| text_val.set(evt.value()),
                    }
                    ItSearchInput {
                        value: search_val.read().clone(),
                        placeholder: "Filter gallery rows...".to_string(),
                        aria_label: "Gallery search input".to_string(),
                        disabled: controls.disabled,
                        oninput: move |evt: FormEvent| search_val.set(evt.value()),
                        on_clear: move |_| search_val.set(String::new()),
                    }
                    ItSecretInput {
                        id: "gallery-demo-secret".to_string(),
                        value: secret_val.read().clone(),
                        placeholder: "Enter webhook URL or API key...".to_string(),
                        configured_mask: secret_mask.read().clone(),
                        aria_label: "Webhook secret input".to_string(),
                        size: controls.btn_size,
                        invalid: controls.error,
                        error: err_msg.clone(),
                        disabled: controls.disabled,
                        on_input: move |next| secret_val.set(next),
                        on_clear: move |_| {
                            secret_val.set(String::new());
                            secret_mask.set(None);
                        },
                    }
                    ItTextarea {
                        id: "gallery-demo-textarea".to_string(),
                        value: note_val.read().clone(),
                        aria_label: "Gallery notes textarea".to_string(),
                        rows: 3,
                        spellcheck: true,
                        error: err_msg.clone(),
                        disabled: controls.disabled,
                        oninput: move |evt: FormEvent| note_val.set(evt.value()),
                    }
                    ItSelect {
                        id: "gallery-demo-select".to_string(),
                        options: vec![
                            ItSelectOption::new("liquid", "Liquid Glass (20px blur)"),
                            ItSelectOption::new("subtle", "Subtle Glass (12px blur)"),
                            ItSelectOption::new("crisp", "Crisp Solid (0px blur)"),
                        ],
                        value: select_val.read().clone(),
                        aria_label: "Glass preset select".to_string(),
                        error: err_msg,
                        disabled: controls.disabled,
                        onchange: move |evt: FormEvent| select_val.set(evt.value()),
                    }
                    ItSlider {
                        min: 0.0,
                        max: 100.0,
                        step: 5.0,
                        value: *slider_val.read(),
                        unit_label: "%".to_string(),
                        aria_label: "Intensity slider".to_string(),
                        disabled: controls.disabled,
                        oninput: move |evt: FormEvent| {
                            if let Ok(parsed) = evt.value().parse::<f64>() {
                                slider_val.set(parsed);
                            }
                        },
                    }
                    ItSlider {
                        min: 0.0,
                        max: 200.0,
                        step: 5.0,
                        value: *gain_pct.read(),
                        detent_pct: 50.0,
                        unit_label: "%".to_string(),
                        aria_label: "Output gain with unity detent".to_string(),
                        disabled: controls.disabled,
                        oninput: move |evt: FormEvent| {
                            if let Ok(parsed) = evt.value().parse::<f64>() {
                                gain_pct.set(parsed);
                            }
                        },
                    }
                }
            }
            ItCard { heading: "ItField, ItSettingRow & ItHotkeyInput".to_string(),
                div { class: "studio-stack-md",
                    ItField {
                        label: "Validation Mode".to_string(),
                        for_id: "form-mode".to_string(),
                        hint: "Select lint enforcement stage.".to_string(),
                        info: "Applied across all checked files.".to_string(),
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
                    div { class: "studio-gallery-row",
                        ItHotkeyInput {
                            value: mute_key.read().clone(),
                            size: controls.btn_size,
                            aria_label: "Mute shortcut".to_string(),
                            clear_aria_label: "Clear mute shortcut".to_string(),
                            disabled: controls.disabled,
                            on_change: move |next| mute_key.set(next),
                        }
                        ItHotkeyInput {
                            value: ptt_key.read().clone(),
                            size: controls.btn_size,
                            aria_label: "Push-to-talk shortcut".to_string(),
                            clear_aria_label: "Clear push-to-talk shortcut".to_string(),
                            disabled: controls.disabled,
                            on_change: move |next| ptt_key.set(next),
                        }
                    }
                }
            }
        }
    }
}
