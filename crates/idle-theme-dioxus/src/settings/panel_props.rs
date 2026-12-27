//! Properties struct and `PartialEq` implementation for `ItAppearanceSettingsPanel`.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use idle_theme_core::{AppThemeDefaults, ThemeConfig, ThemeDefinition, ThemeRegistry};
use idle_theme_css::SeriesNamespace;

use super::dual_profile::{
    ItDualProfileState, ItProfileAccentChange, ItProfileKind, ItProfileThemeSelection,
};
use super::types::ItSettingsBanner;

/// Properties for [`super::panel::ItAppearanceSettingsPanel`].
#[derive(Props, Clone)]
pub struct ItAppearanceSettingsPanelProps {
    /// Controlled configuration; omit to operate uncontrolled or read from `ItThemeProvider`.
    #[props(optional)]
    pub config: Option<ThemeConfig>,
    /// Controlled registry holding built-in and custom themes.
    #[props(optional)]
    pub registry: Option<ThemeRegistry>,
    /// Optional custom themes slice merged into the effective registry.
    #[props(optional)]
    pub custom_themes: Option<Vec<ThemeDefinition>>,
    /// Optional app defaults override; falls back to `ItThemeProvider` or `AppThemeDefaults::default()`.
    #[props(optional)]
    pub defaults: Option<AppThemeDefaults>,
    /// Optional host-supplied OS dark-mode flag.
    #[props(optional)]
    pub os_prefers_dark: Option<bool>,
    /// Optional chart series alias namespace controlling editor and preview labels.
    #[props(optional)]
    pub series_namespace: Option<SeriesNamespace>,
    /// Optional display label overrides keyed by canonical theme ID.
    #[props(optional)]
    pub theme_label_overrides: Option<BTreeMap<String, String>>,
    /// Optional dual-profile state for apps with `supports_dual_profile == true`.
    #[props(optional)]
    pub dual_profile: Option<ItDualProfileState>,
    /// Optional initial state for the inline reset confirmation banner.
    #[props(default)]
    pub confirm_reset_open: bool,
    /// Optional custom theme ID displaying inline 2-step delete confirmation.
    #[props(optional)]
    pub confirm_delete_theme_id: Option<String>,
    /// Optional pre-populated JSON import buffer for the Studio editor.
    #[props(optional)]
    pub initial_import_json: Option<String>,
    /// Optional external banner rendered inside the Custom Theme Studio section.
    #[props(optional)]
    pub status_banner: Option<ItSettingsBanner>,
    /// Invoked whenever the user changes appearance, theme, accent, density, glass, or vibe tweaks.
    #[props(optional)]
    pub on_change: Option<EventHandler<ThemeConfig>>,
    /// Invoked when a custom theme is created, duplicated, imported, or edited.
    #[props(optional)]
    pub on_save_custom: Option<EventHandler<ThemeDefinition>>,
    /// Invoked when a custom theme is deleted.
    #[props(optional)]
    pub on_delete_custom: Option<EventHandler<String>>,
    /// Invoked when the user confirms resetting back to `ThemeConfig::default_for(defaults)`.
    #[props(optional)]
    pub on_reset_defaults: Option<EventHandler<ThemeConfig>>,
    /// Invoked when the user switches the active dual-profile tab.
    #[props(optional)]
    pub on_select_profile: Option<EventHandler<ItProfileKind>>,
    /// Invoked when the user swaps themes between dual profiles.
    #[props(optional)]
    pub on_swap_profiles: Option<EventHandler<ItDualProfileState>>,
    /// Invoked with full profile context when a theme card is selected in dual-profile mode.
    #[props(optional)]
    pub on_select_theme_for_profile: Option<EventHandler<ItProfileThemeSelection>>,
    /// Invoked with full profile context when swatch or custom accent changes in dual-profile mode.
    #[props(optional)]
    pub on_change_profile_accent: Option<EventHandler<ItProfileAccentChange>>,
    /// Optional extra CSS classes appended to `.it-settings-panel`.
    #[props(optional, into)]
    pub class: Option<String>,
}

impl PartialEq for ItAppearanceSettingsPanelProps {
    fn eq(&self, other: &Self) -> bool {
        let same_reg = match (&self.registry, &other.registry) {
            (Some(a), Some(b)) => a.custom_themes() == b.custom_themes(),
            (None, None) => true,
            _ => false,
        };
        self.config == other.config
            && same_reg
            && self.custom_themes == other.custom_themes
            && self.defaults == other.defaults
            && self.os_prefers_dark == other.os_prefers_dark
            && self.series_namespace == other.series_namespace
            && self.theme_label_overrides == other.theme_label_overrides
            && self.dual_profile == other.dual_profile
            && self.confirm_reset_open == other.confirm_reset_open
            && self.confirm_delete_theme_id == other.confirm_delete_theme_id
            && self.initial_import_json == other.initial_import_json
            && self.status_banner == other.status_banner
            && self.class == other.class
    }
}
