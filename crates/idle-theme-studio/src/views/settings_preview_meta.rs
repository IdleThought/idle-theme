//! Profile metadata, key-value builders, and state transition helpers for View 6.

use idle_theme_core::{
    AppearanceMode, DEFAULT_DARK_THEME_ID, DEFAULT_LIGHT_THEME_ID, ThemeConfig, ThemeDefinition,
    ThemeKind, ThemeRegistry, enforce_distinct_profile_themes,
};
use idle_theme_css::SeriesNamespace;
use idle_theme_dioxus::{ItAlertTone, ItDualProfileState, ItKeyValueItem, ItProfileKind};

use crate::state::{AppProfileId, DualProfileRecord, StudioState};
use dioxus::prelude::*;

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
    pub profile: Option<AppProfileId>,
    pub sync_mode: SettingsSyncMode,
    pub os_prefers_dark: Option<bool>,
}

/// Local sandbox signals used when View 6 runs in [`SettingsSyncMode::IsolatedSandbox`].
#[derive(Clone, Copy, PartialEq)]
pub struct SandboxSignals {
    pub profile: Signal<AppProfileId>,
    pub config: Signal<ThemeConfig>,
    pub registry: Signal<ThemeRegistry>,
    pub dual: Signal<DualProfileRecord>,
    pub os_dark: Signal<bool>,
}

#[must_use]
pub const fn profile_tagline(profile: AppProfileId) -> &'static str {
    match profile {
        AppProfileId::IdleMarket => {
            "Dioxus desktop + tray daemon: Liquid glass, dual-profile (Standard / KIT 31d), market series labels."
        }
        AppProfileId::IdleResource => {
            "Dioxus desktop + pure-Rust Win32 GDI/SDF tray: Crisp default, telemetry series labels, tray palette sync."
        }
        AppProfileId::IdleSync => {
            "Tauri 2 + Vanilla TypeScript bridge: gaming-safe Crisp (0px blur) default, Compact chrome strips."
        }
        AppProfileId::IdleSimCraft => {
            "Dioxus desktop + Axum LiveView Docker server: cyan-pulse swatch default, legacy alias upgrade, COEP-safe."
        }
    }
}

#[must_use]
pub const fn profile_notes(profile: AppProfileId) -> &'static [&'static str] {
    const MARKET: &[&str] = &[
        "Liquid glass default (20px Plane 2 leaf blur) with Comfortable density.",
        "Dual-profile enabled: Standard vs KIT (31d) with enforce_distinct_profile_themes and one-click Swap Themes.",
        "Series labels map --it-series-1..8 to Market labels (Price, VWAP, Bull, SPY, Shadow, Volume, Bear, Signal).",
        "App label overrides: kit-violet-dark -> \"KIT Violet (31d Compliance)\", kit-violet-light -> \"KIT Violet Daylight (31d)\".",
    ];
    const RESOURCE: &[&str] = &[
        "Crisp (0px blur) default with Comfortable density; optional Liquid glass in main window and Compact Mini HUD zone.",
        "Series labels map --it-series-1..8 to Telemetry labels (CPU, RAM, GPU, Net Down, Net Up, Disk, Temp, Pinned).",
        "Tray & taskbar propagation: ResolvedTheme::effective_palette() feeds Win32 GDI/SDF --tray-only (<= 18 MiB RAM cap).",
    ];
    const SYNC: &[&str] = &[
        "Crisp (0px blur gaming-safe) default with Compact chrome-strip override (44px topbar / 40px strips via data-it-density=\"compact\").",
        "Single-profile Tauri 2 + Vanilla TypeScript bridge context (theme:updated broadcasts to shell and toast windows only).",
        "Retains both lime-spark and mint-frost swatches for persisted peers.json and groups.json tile colors.",
    ];
    const SIM_CRAFT: &[&str] = &[
        "Crisp default with Comfortable density and cyan-pulse as the initial accent swatch default.",
        "LegacyOrCanonicalTheme upgrades flat \"dark\" -> \"idle-midnight\" and \"light\" -> \"idle-daylight\" on first load.",
        "Domain CSS (domain_nikke.css) owns --status-cliff (excluded from LEGACY_ALIAS_CSS) under strict COEP: require-corp.",
    ];
    match profile {
        AppProfileId::IdleMarket => MARKET,
        AppProfileId::IdleResource => RESOURCE,
        AppProfileId::IdleSync => SYNC,
        AppProfileId::IdleSimCraft => SIM_CRAFT,
    }
}

#[must_use]
pub fn profile_key_values(profile: AppProfileId, config: &ThemeConfig) -> Vec<ItKeyValueItem> {
    let d = profile.defaults();
    let initial_swatch = d
        .default_accent_swatch_id
        .map_or("Theme Default", |id| id.as_str());
    let dual_label = if d.supports_dual_profile {
        "Enabled (Standard / KIT 31d)"
    } else {
        "Disabled (single profile)"
    };
    let ns_label = match profile.series_namespace() {
        SeriesNamespace::Market => "Market (--series-price..)",
        SeriesNamespace::Telemetry => "Telemetry (--series-cpu..)",
        SeriesNamespace::None => "Generic (Series 1..8)",
    };
    let active_accent = if config.vibe.accent_override.is_some() {
        "Custom hex override"
    } else {
        config
            .accent_swatch_id
            .as_deref()
            .unwrap_or("Theme Default")
    };
    let density_note = if matches!(profile, AppProfileId::IdleSync) {
        format!("{:?} (Compact strips)", d.density)
    } else {
        format!("{:?}", d.density)
    };
    let default_themes = format!("{DEFAULT_DARK_THEME_ID} / {DEFAULT_LIGHT_THEME_ID}");
    vec![
        kv("Default Themes", &default_themes),
        kv("Initial Swatch", initial_swatch),
        kv("Default Density", &density_note),
        kv("Default Glass", &format!("{:?}", d.glass)),
        kv("Glow / Corners", &format!("{:?} / {:?}", d.glow, d.corners)),
        kv("Dual Profile", dual_label),
        kv("Series Namespace", ns_label),
        kv("Active Swatch", active_accent),
    ]
}

pub fn apply_profile_switch(
    config: &mut ThemeConfig,
    dual: &mut DualProfileRecord,
    target: ItProfileKind,
    kind: ThemeKind,
) {
    dual.active_kit = target == ItProfileKind::Kit31d;
    let _ = enforce_distinct_profile_themes(&dual.standard_theme_id, &mut dual.kit_theme_id, kind);
    let selected_id = if dual.active_kit {
        dual.kit_theme_id.clone()
    } else {
        dual.standard_theme_id.clone()
    };
    apply_theme_id_for_kind(config, selected_id, kind);
}

pub fn apply_profile_swap(
    config: &mut ThemeConfig,
    dual: &mut DualProfileRecord,
    mut swapped: ItDualProfileState,
    kind: ThemeKind,
) {
    let _ = enforce_distinct_profile_themes(
        &swapped.standard_theme_id,
        &mut swapped.kit_theme_id,
        kind,
    );
    *dual = DualProfileRecord::from_dual_profile_state(&swapped);
    let selected_id = if dual.active_kit {
        dual.kit_theme_id.clone()
    } else {
        dual.standard_theme_id.clone()
    };
    apply_theme_id_for_kind(config, selected_id, kind);
}

pub fn sync_dual_from_config(dual: &mut DualProfileRecord, config: &ThemeConfig, kind: ThemeKind) {
    let active_id = config.active_theme_id_for_kind(kind).to_string();
    if dual.active_kit {
        dual.kit_theme_id = active_id;
    } else {
        dual.standard_theme_id = active_id;
    }
    let _ = enforce_distinct_profile_themes(&dual.standard_theme_id, &mut dual.kit_theme_id, kind);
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

fn apply_theme_id_for_kind(config: &mut ThemeConfig, theme_id: String, kind: ThemeKind) {
    match kind {
        ThemeKind::Dark => {
            config.appearance = AppearanceMode::Dark;
            config.active_dark_theme_id = theme_id;
        }
        ThemeKind::Light => {
            config.appearance = AppearanceMode::Light;
            config.active_light_theme_id = theme_id;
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
