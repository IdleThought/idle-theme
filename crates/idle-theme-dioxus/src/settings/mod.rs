//! Unified 9-section `ItAppearanceSettingsPanel` and modular settings helpers.

pub mod controls;
pub mod dual_profile;
pub mod gallery;
pub mod panel;
mod panel_helpers;
mod panel_props;
pub mod preview;
pub mod studio_editor;
pub mod types;

pub use dual_profile::{
    ItDualProfileState, ItProfileAccentChange, ItProfileKind, ItProfileThemeSelection,
};
pub use panel::{ItAppearanceSettingsPanel, ItAppearanceSettingsPanelProps};
pub use types::{
    ItSettingsBanner, delete_custom_theme, display_name_for, duplicate_theme_for_studio,
    export_theme_to_json, import_custom_theme_from_json, series_slot_label, update_palette_slot,
    wcag_headline_badge,
};
