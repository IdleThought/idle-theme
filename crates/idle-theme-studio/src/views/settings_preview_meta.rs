//! Host capability metadata, key-value builders, and state transition helpers for View 6.

use dioxus::prelude::*;
use idle_theme_core::{
    DEFAULT_APP_THEME_DEFAULTS, DEFAULT_DARK_THEME_ID, DEFAULT_LIGHT_THEME_ID, ThemeConfig,
    ThemeDefinition, ThemeKind, ThemeRegistry,
};
use idle_theme_dioxus::{ItAlertTone, ItDualProfileState, ItKeyValueItem, ItProfileKind};

use crate::state::{DualProfileRecord, SeriesLabelPreset, StudioState};

/// Controls whether View 6 drives the global Studio shell or runs in an isolated sandbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SettingsSyncMode {
    #[default]
    SyncShell,
    IsolatedSandbox,
}

impl SettingsSyncMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SyncShell => "sync-shell",
            Self::IsolatedSandbox => "isolated-sandbox",
        }
    }

    #[must_use]
    pub fn from_str_id(id: &str) -> Self {
        match id {
            "isolated-sandbox" => Self::IsolatedSandbox,
            _ => Self::SyncShell,
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SyncShell => "Sync with Studio Shell",
            Self::IsolatedSandbox => "Isolated Sandbox",
        }
    }
}

/// Optional initialization overrides for [`super::settings_preview::SettingsPreviewPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SettingsPreviewInit {
    pub sync_mode: SettingsSyncMode,
    pub dual_profile_enabled: Option<bool>,
    pub series_labels: Option<SeriesLabelPreset>,
    pub os_prefers_dark: Option<bool>,
}

/// Local sandbox signals used when View 6 runs in [`SettingsSyncMode::IsolatedSandbox`].
#[derive(Clone, Copy, PartialEq)]
pub struct SandboxSignals {
    pub dual_enabled: Signal<bool>,
    pub series_labels: Signal<SeriesLabelPreset>,
    pub config: Signal<ThemeConfig>,
    pub registry: Signal<ThemeRegistry>,
    pub dual: Signal<DualProfileRecord>,
    pub os_dark: Signal<bool>,
}

/// Summarizes active generic host capability settings for the View 6 overview strip.
#[must_use]
pub fn host_capability_key_values(
    dual_enabled: bool,
    series_labels: SeriesLabelPreset,
    config: &ThemeConfig,
) -> Vec<ItKeyValueItem> {
    let d = DEFAULT_APP_THEME_DEFAULTS;
    let dual_label = if dual_enabled {
        "Enabled (Standard / KIT 31d)"
    } else {
        "Disabled (single profile)"
    };
    let active_accent = if config.vibe.accent_override.is_some() {
        "Custom hex override"
    } else {
        config
            .accent_swatch_id
            .as_deref()
            .unwrap_or("Theme Default")
    };
    let default_themes = format!("{DEFAULT_DARK_THEME_ID} / {DEFAULT_LIGHT_THEME_ID}");
    vec![
        kv("Default Themes", &default_themes),
        kv("Default Density", &format!("{:?}", d.density)),
        kv("Default Glass", &format!("{:?}", d.glass)),
        kv("Glow / Corners", &format!("{:?} / {:?}", d.glow, d.corners)),
        kv("Dual Profiles", dual_label),
        kv("Series Labels", series_labels.namespace_summary()),
        kv("Active Swatch", active_accent),
    ]
}

pub fn apply_profile_switch(
    config: &mut ThemeConfig,
    dual: &mut DualProfileRecord,
    target: ItProfileKind,
    _kind: ThemeKind,
) {
    let mut dp = dual.to_dual_profile_state();
    dp.active_profile = target;
    dp.enforce_distinct_pairs();
    dp.apply_to_config(config);
    *dual = DualProfileRecord::from_dual_profile_state(&dp);
}

pub fn apply_profile_swap(
    config: &mut ThemeConfig,
    dual: &mut DualProfileRecord,
    mut swapped: ItDualProfileState,
    _kind: ThemeKind,
) {
    swapped.enforce_distinct_pairs();
    swapped.apply_to_config(config);
    *dual = DualProfileRecord::from_dual_profile_state(&swapped);
}

pub fn sync_dual_from_config(dual: &mut DualProfileRecord, config: &ThemeConfig, kind: ThemeKind) {
    let mut dp = dual.to_dual_profile_state();
    let active_id = config.active_theme_id_for_kind(kind).to_string();
    let _ = dp.set_theme_for_profile(dp.active_profile, active_id, kind);
    dp.set_accent_override(dp.active_profile, config.vibe.accent_override);
    dp.enforce_distinct_pairs();
    *dual = DualProfileRecord::from_dual_profile_state(&dp);
}

pub fn store_dual_record(
    mut state: Signal<StudioState>,
    synced: bool,
    mut sb: SandboxSignals,
    dp: ItDualProfileState,
) {
    let record = DualProfileRecord::from_dual_profile_state(&dp);
    if synced {
        let mut w = state.write();
        w.dual_profile = record;
        w.persist_now();
    } else {
        sb.dual.set(record);
    }
}

#[must_use]
pub fn describe_config_change(prev: &ThemeConfig, next: &ThemeConfig) -> Option<String> {
    if prev.appearance != next.appearance {
        return Some(format!("Appearance set to {:?}", next.appearance));
    }
    if prev.active_dark_theme_id != next.active_dark_theme_id {
        return Some(format!("Dark theme set to '{}'", next.active_dark_theme_id));
    }
    if prev.active_light_theme_id != next.active_light_theme_id {
        return Some(format!(
            "Light theme set to '{}'",
            next.active_light_theme_id
        ));
    }
    if prev.density != next.density {
        return Some(format!("Density set to {:?}", next.density));
    }
    if prev.glass != next.glass {
        return Some(format!("Glass set to {:?}", next.glass));
    }
    if prev.glow != next.glow {
        return Some(format!("Ambient glow set to {:?}", next.glow));
    }
    if prev.corners != next.corners {
        return Some(format!("Corners set to {:?}", next.corners));
    }
    if prev.accent_swatch_id != next.accent_swatch_id {
        let swatch = next.accent_swatch_id.as_deref().unwrap_or("Theme Default");
        return Some(format!("Accent swatch set to '{swatch}'"));
    }
    if prev.vibe.accent_override != next.vibe.accent_override {
        return Some("Custom accent override updated".to_string());
    }
    if prev.vibe.oled_pure_black != next.vibe.oled_pure_black {
        return Some(if next.vibe.oled_pure_black {
            "OLED Pure Black enabled".to_string()
        } else {
            "OLED Pure Black disabled".to_string()
        });
    }
    if prev.vibe.chart_color_mode != next.vibe.chart_color_mode
        || prev.vibe.line_stroke != next.vibe.line_stroke
        || prev.vibe.area_fill != next.vibe.area_fill
    {
        return Some("Chart vibe tweak updated".to_string());
    }
    None
}

pub fn handle_cfg_change(
    mut state: Signal<StudioState>,
    synced: bool,
    mut sb: SandboxSignals,
    next: ThemeConfig,
    supports_dual: bool,
    kind: ThemeKind,
) {
    if synced {
        let mut w = state.write();
        let note = describe_config_change(&w.config, &next);
        w.config = next.clone();
        if supports_dual {
            sync_dual_from_config(&mut w.dual_profile, &next, kind);
        }
        w.persist_now();
        if let Some(msg) = note {
            w.push_toast(ItAlertTone::Info, "Appearance updated", Some(msg));
        }
    } else {
        let note = describe_config_change(&sb.config.peek(), &next);
        sb.config.set(next.clone());
        if supports_dual {
            let mut dp = sb.dual.peek().clone();
            sync_dual_from_config(&mut dp, &next, kind);
            sb.dual.set(dp);
        }
        if let Some(msg) = note {
            state
                .write()
                .push_toast(ItAlertTone::Info, "Sandbox updated", Some(msg));
        }
    }
}

pub fn handle_save_custom(
    mut state: Signal<StudioState>,
    synced: bool,
    mut sb: SandboxSignals,
    def: ThemeDefinition,
) {
    let name = def.name.to_string();
    if synced {
        let res = state.write().upsert_custom_theme(def);
        let mut w = state.write();
        match res {
            Ok(()) => w.push_toast(
                ItAlertTone::Safe,
                "Custom theme saved",
                Some(format!("Stored '{name}' in Studio registry.")),
            ),
            Err(err) => w.push_toast(ItAlertTone::Danger, "Save failed", Some(err)),
        }
    } else {
        let mut reg = sb.registry.peek().clone();
        match reg.upsert_custom(def) {
            Ok(()) => {
                sb.registry.set(reg);
                state.write().push_toast(
                    ItAlertTone::Safe,
                    "Sandbox theme saved",
                    Some(format!("Stored '{name}' in isolated registry.")),
                );
            }
            Err(err) => {
                state
                    .write()
                    .push_toast(ItAlertTone::Danger, "Save failed", Some(err.to_string()))
            }
        }
    }
}

pub fn handle_delete_custom(
    mut state: Signal<StudioState>,
    synced: bool,
    mut sb: SandboxSignals,
    id: String,
) {
    if synced {
        let res = state.write().delete_custom_theme(&id);
        if let Err(err) = res {
            state
                .write()
                .push_toast(ItAlertTone::Danger, "Delete failed", Some(err));
        }
    } else {
        let mut reg = sb.registry.peek().clone();
        match reg.remove_custom(&id) {
            Ok(removed) => {
                sb.registry.set(reg);
                state.write().push_toast(
                    ItAlertTone::Info,
                    "Sandbox theme deleted",
                    Some(format!("Removed '{}'.", removed.name)),
                );
            }
            Err(err) => state.write().push_toast(
                ItAlertTone::Danger,
                "Delete failed",
                Some(err.to_string()),
            ),
        }
    }
}

fn kv(key: &str, value: &str) -> ItKeyValueItem {
    ItKeyValueItem {
        key: key.to_string(),
        value: value.to_string(),
        numeric: false,
    }
}
