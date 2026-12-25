//! Internal helpers and header/profile subcomponents for `ItAppearanceSettingsPanel`.

use dioxus::prelude::*;
use idle_theme_core::{
    AppThemeDefaults, AppearanceMode, HexColor, ThemeConfig, ThemeDefinition, ThemeKind,
    ThemeRegistry, enforce_distinct_profile_themes,
};
use idle_theme_icons::IconId;

use crate::containers::ItCard;
use crate::controls_buttons::{
    ItButton, ItButtonGroup, ItButtonSize, ItButtonVariant, ItSegmented, ItSegmentedOption,
};
use crate::data::{ItBadge, ItTone};
use crate::feedback::{ItAlertTone, ItBanner};

use super::types::{
    ItDualProfileState, ItProfileKind, ItSettingsBanner, delete_custom_theme,
    duplicate_theme_for_studio, import_custom_theme_from_json, wcag_headline_badge,
};

/// Section 1: Header row with live WCAG pill and inline reset-to-defaults confirmation.
#[component]
pub(crate) fn PanelHeaderSection(
    wcag_min: f64,
    confirm_reset_open: bool,
    on_request_reset: EventHandler<()>,
    on_cancel_reset: EventHandler<()>,
    on_confirm_reset: EventHandler<()>,
) -> Element {
    let (wcag_tone, wcag_icon, wcag_label) = wcag_headline_badge(wcag_min);
    let badge_text = format!("{wcag_label} {wcag_min:.1}:1");

    rsx! {
        div { class: "it-settings-header",
            div { class: "it-btn-group",
                h2 { class: "it-panel-title", "Appearance & Theme" }
                ItBadge { tone: wcag_tone, leading_icon: wcag_icon,
                    span { class: "it-num", "{badge_text}" }
                }
            }
            ItButton {
                variant: ItButtonVariant::Ghost,
                size: ItButtonSize::Sm,
                leading_icon: IconId::Refresh,
                onclick: move |_| on_request_reset.call(()),
                "Reset to App Defaults"
            }
        }
        if confirm_reset_open {
            ItBanner {
                tone: ItAlertTone::Warn,
                heading: "Reset appearance settings?",
                actions: rsx! {
                    ItButtonGroup { aria_label: "Reset confirmation",
                        ItButton {
                            variant: ItButtonVariant::Ghost,
                            size: ItButtonSize::Sm,
                            onclick: move |_| on_cancel_reset.call(()),
                            "Cancel"
                        }
                        ItButton {
                            variant: ItButtonVariant::Danger,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Refresh,
                            onclick: move |_| on_confirm_reset.call(()),
                            "Confirm Reset"
                        }
                    }
                },
                "Restores theme, accent, density, glass, and vibe tweaks to app defaults."
            }
        }
    }
}

/// Section 2: Optional dual-profile theme switcher (`Standard` | `KIT (31d)`).
#[component]
pub(crate) fn DualProfileSection(
    state: ItDualProfileState,
    kind: ThemeKind,
    on_select: EventHandler<ItProfileKind>,
    on_swap: EventHandler<()>,
) -> Element {
    let distinct = state.standard_theme_id != state.kit_theme_id;
    let invariant_note = if distinct {
        "Distinct profile themes active"
    } else {
        "Profiles will be separated automatically"
    };
    let polarity_note = match kind {
        ThemeKind::Dark => "Dark profile pair",
        ThemeKind::Light => "Light profile pair",
    };

    rsx! {
        ItCard {
            heading: "Theme Profiles",
            actions: rsx! {
                ItButton {
                    variant: ItButtonVariant::Default,
                    size: ItButtonSize::Sm,
                    leading_icon: IconId::ArrowLeftRight,
                    onclick: move |_| on_swap.call(()),
                    "Swap Themes"
                }
            },
            div { class: "it-settings-profile-bar",
                ItSegmented {
                    options: vec![
                        ItSegmentedOption {
                            value: ItProfileKind::Standard.as_str().to_string(),
                            label: ItProfileKind::Standard.label().to_string(),
                            icon: None,
                            disabled: false,
                        },
                        ItSegmentedOption {
                            value: ItProfileKind::Kit31d.as_str().to_string(),
                            label: ItProfileKind::Kit31d.label().to_string(),
                            icon: None,
                            disabled: false,
                        },
                    ],
                    value: state.active_profile.as_str(),
                    aria_label: "Theme profile",
                    on_change: move |val: String| on_select.call(ItProfileKind::from_option_str(&val)),
                }
                ItBadge {
                    tone: if distinct { ItTone::Safe } else { ItTone::Warn },
                    leading_icon: if distinct {
                        IconId::Check
                    } else {
                        IconId::AlertTriangle
                    },
                    "{invariant_note}"
                }
            }
            p { class: "it-settings-meta", "{polarity_note} kept distinct across Standard and KIT (31d)." }
        }
    }
}

pub(crate) fn build_effective_registry(
    base: Option<&ThemeRegistry>,
    extra_custom: Option<&[ThemeDefinition]>,
) -> ThemeRegistry {
    let mut reg = base.cloned().unwrap_or_default();
    if let Some(extras) = extra_custom {
        for def in extras {
            let _ = reg.upsert_custom(def.clone());
        }
    }
    reg
}

pub(crate) fn default_dual_profile(
    config: &ThemeConfig,
    os_prefers_dark: bool,
) -> ItDualProfileState {
    let kind = match config.appearance {
        AppearanceMode::Dark => ThemeKind::Dark,
        AppearanceMode::Light => ThemeKind::Light,
        AppearanceMode::FollowWindows => {
            if os_prefers_dark {
                ThemeKind::Dark
            } else {
                ThemeKind::Light
            }
        }
    };
    let standard_theme_id = config.active_theme_id_for_kind(kind).to_string();
    let mut kit_theme_id = standard_theme_id.clone();
    let _ = enforce_distinct_profile_themes(&standard_theme_id, &mut kit_theme_id, kind);
    ItDualProfileState {
        active_profile: ItProfileKind::Standard,
        standard_theme_id,
        kit_theme_id,
    }
}

pub(crate) fn apply_theme_selection(
    mut cfg: ThemeConfig,
    id: String,
    kind: ThemeKind,
    defaults: AppThemeDefaults,
    dual: &mut ItDualProfileState,
) -> ThemeConfig {
    match kind {
        ThemeKind::Dark => {
            cfg.active_dark_theme_id = id.clone();
            cfg.appearance = AppearanceMode::Dark;
        }
        ThemeKind::Light => {
            cfg.active_light_theme_id = id.clone();
            cfg.appearance = AppearanceMode::Light;
        }
    }
    if defaults.supports_dual_profile {
        match dual.active_profile {
            ItProfileKind::Standard => dual.standard_theme_id = id,
            ItProfileKind::Kit31d => dual.kit_theme_id = id,
        }
        let _ =
            enforce_distinct_profile_themes(&dual.standard_theme_id, &mut dual.kit_theme_id, kind);
    }
    cfg
}

pub(crate) fn activate_theme_in_config(mut cfg: ThemeConfig, def: &ThemeDefinition) -> ThemeConfig {
    let new_id = def.id.as_str().to_string();
    match def.kind {
        ThemeKind::Dark => {
            cfg.active_dark_theme_id = new_id;
            cfg.appearance = AppearanceMode::Dark;
        }
        ThemeKind::Light => {
            cfg.active_light_theme_id = new_id;
            cfg.appearance = AppearanceMode::Light;
        }
    }
    cfg
}

pub(crate) fn handle_duplicate_action(
    reg: &mut ThemeRegistry,
    source_id: &str,
    current_cfg: ThemeConfig,
) -> (Result<(ThemeDefinition, ThemeConfig), ()>, ItSettingsBanner) {
    match duplicate_theme_for_studio(reg, source_id, None) {
        Ok(created) => {
            let next = activate_theme_in_config(current_cfg, &created);
            let banner = ItSettingsBanner::new(
                ItAlertTone::Safe,
                "Duplicated theme",
                format!("Created editable custom theme '{}'.", created.name),
            );
            (Ok((created, next)), banner)
        }
        Err(err) => (
            Err(()),
            ItSettingsBanner::new(ItAlertTone::Danger, "Duplicate failed", err.to_string()),
        ),
    }
}

pub(crate) fn handle_import_action(
    reg: &mut ThemeRegistry,
    payload: &str,
    current_cfg: ThemeConfig,
) -> (Result<(ThemeDefinition, ThemeConfig), ()>, ItSettingsBanner) {
    match import_custom_theme_from_json(reg, payload) {
        Ok(imported) => {
            let next = activate_theme_in_config(current_cfg, &imported);
            let banner = ItSettingsBanner::new(
                ItAlertTone::Safe,
                "Theme imported",
                format!("Imported custom theme '{}'.", imported.name),
            );
            (Ok((imported, next)), banner)
        }
        Err(err) => (
            Err(()),
            ItSettingsBanner::new(ItAlertTone::Danger, "Import failed", err.to_string()),
        ),
    }
}

pub(crate) fn handle_delete_action(
    reg: &mut ThemeRegistry,
    id: &str,
    mut current_cfg: ThemeConfig,
) -> (Result<ThemeConfig, ()>, ItSettingsBanner) {
    match delete_custom_theme(reg, id) {
        Ok(removed) => {
            match removed.kind {
                ThemeKind::Dark => current_cfg.active_dark_theme_id = "idle-midnight".to_string(),
                ThemeKind::Light => current_cfg.active_light_theme_id = "idle-daylight".to_string(),
            }
            let banner = ItSettingsBanner::new(
                ItAlertTone::Info,
                "Custom theme deleted",
                format!("Removed '{}'.", removed.name),
            );
            (Ok(current_cfg), banner)
        }
        Err(err) => (
            Err(()),
            ItSettingsBanner::new(ItAlertTone::Danger, "Delete failed", err.to_string()),
        ),
    }
}

pub(crate) fn emit_cfg(
    mut local_config: Signal<ThemeConfig>,
    on_change: Option<EventHandler<ThemeConfig>>,
    next: ThemeConfig,
) {
    local_config.set(next.clone());
    if let Some(handler) = on_change {
        handler.call(next);
    }
}

pub(crate) fn handle_hex_change(
    raw: &str,
    local_config: Signal<ThemeConfig>,
    mut hex_error: Signal<Option<String>>,
    on_change: Option<EventHandler<ThemeConfig>>,
) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        hex_error.set(None);
        let mut next = local_config.peek().clone();
        next.vibe.accent_override = None;
        emit_cfg(local_config, on_change, next);
    } else {
        match HexColor::parse(trimmed) {
            Ok(color) => {
                hex_error.set(None);
                let mut next = local_config.peek().clone();
                next.vibe.accent_override = Some(color);
                emit_cfg(local_config, on_change, next);
            }
            Err(err) => hex_error.set(Some(err.to_string())),
        }
    }
}
