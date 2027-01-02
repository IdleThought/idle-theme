//! View 3 specimens for Category C (`Actions & Controls`).

use dioxus::prelude::*;
use idle_theme_core::{HexColor, ThemeKind};
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonGroup, ItButtonSize, ItButtonVariant, ItCard, ItCheckbox,
    ItColorPicker, ItIconButton, ItIconButtonVariant, ItInput, ItPanel, ItRadioCard, ItRadioGroup,
    ItSearchInput, ItSecretInput, ItSegmented, ItSegmentedOption, ItSelect, ItSelectOption,
    ItSlideConfirmVariant, ItSlideToConfirm, ItSlider, ItSwitch, ItTextarea, ItThemeToggle, ItTone,
    use_it_theme,
};
use idle_theme_icons::IconId;

use crate::views::gallery::GalleryControls;
use crate::views::gallery_composable::FormLayoutCard;
use crate::views::gallery_signal::SignalAudioCard;

/// Category C — Interactive controls honoring live disabled, loading, error, size, and icon toggles.
#[component]
pub fn ControlsSection(
    controls: GalleryControls,
    #[props(default)] init_context_menu_open: bool,
) -> Element {
    rsx! {
        div { class: "studio-stack-md",
            ItPanel {
                heading: "Actions & Controls".to_string(),
                description: "All 6 ItButton variants, ItIconButton tooltips, ItThemeToggle, segmented/switch/checkbox/radio controls, form inputs, slider, slide-to-confirm, and color picker.".to_string(),
                ButtonsAndChoicesCard { controls }
                BadgeOpticalStripCard { controls }
                div { class: "studio-gallery-grid-wide",
                    InputsAndRangeCard { controls }
                    SpecialControlsCard { controls }
                }
                SignalAudioCard { controls, init_context_menu_open }
                FormLayoutCard { controls }
            }
        }
    }
}

#[component]
fn ButtonsAndChoicesCard(controls: GalleryControls) -> Element {
    let mut seg_val = use_signal(|| "balanced".to_string());
    let mut switch_on = use_signal(|| true);
    let mut checked = use_signal(|| true);
    let mut unchecked = use_signal(|| false);
    let mut radio_choice = use_signal(|| "standard".to_string());
    let mut toggle_kind = use_signal(|| ThemeKind::Dark);
    let (lead, trail) = controls.icon_slot.slots_for(IconId::Zap);

    let variants = [
        (ItButtonVariant::Default, "Default"),
        (ItButtonVariant::Primary, "Primary"),
        (ItButtonVariant::Danger, "Danger"),
        (ItButtonVariant::Warn, "Warn"),
        (ItButtonVariant::Safe, "Safe"),
        (ItButtonVariant::Ghost, "Ghost"),
    ];

    rsx! {
        ItCard { heading: "Buttons, Icon Buttons & Selection Controls".to_string(),
            div { class: "studio-stack-md",
                ItButtonGroup { aria_label: "All button variants".to_string(),
                    for (variant, label) in variants {
                        ItButton {
                            key: "{label}",
                            variant,
                            size: controls.btn_size,
                            leading_icon: lead,
                            trailing_icon: trail,
                            loading: controls.loading,
                            disabled: controls.disabled,
                            "{label}"
                        }
                    }
                }
                div { class: "studio-gallery-row",
                    ItIconButton {
                        icon: IconId::Settings,
                        aria_label: "Settings specimen".to_string(),
                        variant: ItIconButtonVariant::Default,
                        size: controls.btn_size,
                        disabled: controls.disabled,
                        tooltip: "Default icon button".to_string(),
                    }
                    ItIconButton {
                        icon: IconId::Copy,
                        aria_label: "Copy specimen".to_string(),
                        variant: ItIconButtonVariant::Ghost,
                        size: controls.btn_size,
                        disabled: controls.disabled,
                        tooltip: "Ghost icon button".to_string(),
                    }
                    ItIconButton {
                        icon: IconId::Trash,
                        aria_label: "Delete specimen".to_string(),
                        variant: ItIconButtonVariant::Danger,
                        size: controls.btn_size,
                        disabled: controls.disabled,
                        tooltip: "Danger icon button".to_string(),
                    }
                    ItThemeToggle {
                        kind: Some(*toggle_kind.read()),
                        variant: ItIconButtonVariant::Default,
                        size: controls.btn_size,
                        disabled: controls.disabled,
                        on_toggle: move |next| toggle_kind.set(next),
                    }
                    ItThemeToggle {
                        kind: Some(*toggle_kind.read()),
                        variant: ItIconButtonVariant::Ghost,
                        size: controls.btn_size,
                        disabled: controls.disabled,
                        on_toggle: move |next| toggle_kind.set(next),
                    }
                    ItSegmented {
                        options: vec![
                            seg_option("quiet", "Quiet", controls.disabled),
                            seg_option("balanced", "Balanced", controls.disabled),
                            seg_option("vivid", "Vivid", controls.disabled),
                        ],
                        value: seg_val.read().clone(),
                        aria_label: "Profile intensity".to_string(),
                        on_change: move |v| seg_val.set(v),
                    }
                    ItSwitch {
                        checked: *switch_on.read(),
                        label: "Auto-refresh".to_string(),
                        disabled: controls.disabled,
                        on_toggle: move |val| switch_on.set(val),
                    }
                }
                div { class: "studio-gallery-row",
                    ItCheckbox {
                        label: "Unchecked".to_string(),
                        checked: *unchecked.read(),
                        disabled: controls.disabled,
                        onchange: move |_| {
                            let next = !*unchecked.read();
                            unchecked.set(next);
                        },
                    }
                    ItCheckbox {
                        label: "Checked".to_string(),
                        checked: *checked.read(),
                        disabled: controls.disabled,
                        onchange: move |_| {
                            let next = !*checked.read();
                            checked.set(next);
                        },
                    }
                    ItCheckbox {
                        label: "Indeterminate".to_string(),
                        indeterminate: true,
                        disabled: controls.disabled,
                    }
                }
                ItRadioGroup { aria_label: "Sync preset".to_string(),
                    ItRadioCard {
                        selected: *radio_choice.read() == "standard",
                        heading: "Standard Preset".to_string(),
                        description: "Balanced contrast and spacing defaults.".to_string(),
                        badge: rsx! { ItBadge { tone: ItTone::Safe, "Recommended" } },
                        disabled: controls.disabled,
                        onclick: move |_| radio_choice.set("standard".to_string()),
                    }
                    ItRadioCard {
                        selected: *radio_choice.read() == "dense",
                        heading: "Compact Preset".to_string(),
                        description: "Tighter control heights for dense telemetry tables.".to_string(),
                        badge: rsx! { ItBadge { tone: ItTone::Neutral, "28px" } },
                        disabled: controls.disabled,
                        onclick: move |_| radio_choice.set("dense".to_string()),
                    }
                }
            }
        }
    }
}

#[component]
fn BadgeOpticalStripCard(controls: GalleryControls) -> Element {
    let counts = [
        ("Friends", "1", ItTone::Neutral),
        ("Activity", "3", ItTone::Accent),
        ("Inbox", "12", ItTone::Info),
        ("Alerts", "99+", ItTone::Warn),
    ];
    rsx! {
        ItCard { heading: "Badge & Count Pill Optical Centering".to_string(),
            div { class: "studio-stack-sm",
                div { class: "studio-gallery-row",
                    for (_, count, tone) in counts {
                        ItBadge { key: "s-{count}", tone, numeric: true, class: "is-pill", "{count}" }
                    }
                    ItBadge { tone: ItTone::Safe, leading_icon: IconId::ShieldCheck, numeric: true, "AA 5.36:1" }
                }
                div { class: "studio-gallery-row",
                    for (label, count, tone) in counts {
                        ItButton { key: "b-{label}", size: ItButtonSize::Sm, disabled: controls.disabled, class: "is-pill",
                            span { "{label}" }
                            ItBadge { tone, numeric: true, class: "is-pill", "{count}" }
                        }
                    }
                    ItButton { size: ItButtonSize::Sm, disabled: controls.disabled, class: "is-pill",
                        span { "Contrast" }
                        ItBadge { tone: ItTone::Safe, leading_icon: IconId::ShieldCheck, numeric: true, "AA 5.36:1" }
                    }
                }
            }
        }
    }
}

#[component]
fn InputsAndRangeCard(controls: GalleryControls) -> Element {
    let mut text_val = use_signal(|| "idle-studio-node-01".to_string());
    let mut search_val = use_signal(String::new);
    let mut secret_val = use_signal(String::new);
    let mut secret_mask = use_signal(|| Some("Configured (****1234)".to_string()));
    let mut note_val = use_signal(|| "Token-driven multiline note specimen.".to_string());
    let mut select_val = use_signal(|| "liquid".to_string());
    let mut slider_val = use_signal(|| 65.0_f64);
    let err_msg = controls
        .error
        .then(|| "Validation error: review field value.".to_string());

    rsx! {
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
                        select_opt("liquid", "Liquid Glass (20px blur)"),
                        select_opt("subtle", "Subtle Glass (12px blur)"),
                        select_opt("crisp", "Crisp Solid (0px blur)"),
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
            }
        }
    }
}

#[component]
fn SpecialControlsCard(controls: GalleryControls) -> Element {
    let mut confirmed_default = use_signal(|| false);
    let mut confirmed_danger = use_signal(|| false);
    let mut swatch_id = use_signal(|| Some("cyan-pulse".to_string()));
    let mut custom_hex = use_signal(|| None::<HexColor>);
    let ctx = use_it_theme();
    let surface_bg = ctx.resolved.effective_palette.bg_surface;

    rsx! {
        ItCard { heading: "ItSlideToConfirm & ItColorPicker".to_string(),
            div { class: "studio-stack-md",
                div { class: "studio-stack-sm",
                    ItSlideToConfirm {
                        label: "Confirm Snapshot".to_string(),
                        variant: ItSlideConfirmVariant::Default,
                        confirmed: *confirmed_default.read(),
                        disabled: controls.disabled,
                        on_confirm: move |_| confirmed_default.set(true),
                    }
                    ItSlideToConfirm {
                        label: "Reset Cache".to_string(),
                        variant: ItSlideConfirmVariant::Danger,
                        confirmed: *confirmed_danger.read(),
                        disabled: controls.disabled,
                        on_confirm: move |_| confirmed_danger.set(true),
                    }
                    if *confirmed_default.read() || *confirmed_danger.read() {
                        ItButton {
                            variant: ItButtonVariant::Ghost,
                            size: ItButtonSize::Sm,
                            disabled: controls.disabled,
                            onclick: move |_| {
                                confirmed_default.set(false);
                                confirmed_danger.set(false);
                            },
                            "Reset Confirmations"
                        }
                    }
                }
                ItColorPicker {
                    selected_swatch_id: swatch_id.read().clone(),
                    custom_hex: *custom_hex.read(),
                    kind: Some(ctx.resolved.kind),
                    surface_bg: Some(surface_bg),
                    on_select_swatch: move |next: Option<String>| {
                        swatch_id.set(next);
                        custom_hex.set(None);
                    },
                    on_change_hex: move |raw: String| {
                        let trimmed = raw.trim();
                        if trimmed.is_empty() {
                            custom_hex.set(None);
                        } else if let Ok(hex) = HexColor::parse(trimmed) {
                            custom_hex.set(Some(hex));
                        }
                    },
                }
            }
        }
    }
}

fn seg_option(value: &str, label: &str, disabled: bool) -> ItSegmentedOption {
    ItSegmentedOption {
        value: value.to_string(),
        label: label.to_string(),
        icon: None,
        disabled,
    }
}

fn select_opt(value: &str, label: &str) -> ItSelectOption {
    ItSelectOption {
        value: value.to_string(),
        label: label.to_string(),
        disabled: false,
    }
}
