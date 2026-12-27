//! Central reactive workbench state and mutation helpers.

use std::path::{Path, PathBuf};

use idle_theme_core::{
    AppThemeDefaults, AppearanceMode, DEFAULT_DARK_THEME_ID, DEFAULT_LIGHT_THEME_ID, Density,
    GlassIntensity, HexColor, ResolvedTheme, ThemeConfig, ThemeDefinition, ThemeKind,
    ThemeRegistry, resolve_theme,
};
use idle_theme_css::SeriesNamespace;
use idle_theme_dioxus::{
    ItAlertTone, delete_custom_theme as remove_custom_theme, duplicate_theme_for_studio,
    import_custom_theme_from_json,
};

use crate::clipboard::{ClipboardResult, copy_text_to_clipboard};
use crate::persistence::{
    StudioPersistedState, export_theme_to_dir, resolve_exports_dir, save_persisted_state,
};

pub use crate::state_types::{
    CopyFallbackState, DualProfileRecord, PersistenceStatus, SeriesLabelPreset, StudioBootContext,
    StudioView, ToastItem, host_defaults_for,
};

const MAX_TOASTS: usize = 4;

/// Complete reactive runtime state for the Studio workbench.
#[derive(Debug, Clone)]
pub struct StudioState {
    pub active_view: StudioView,
    pub sidebar_collapsed: bool,
    pub config: ThemeConfig,
    pub registry: ThemeRegistry,
    pub dual_profile_enabled: bool,
    pub series_labels: SeriesLabelPreset,
    pub dual_profile: DualProfileRecord,
    pub inspect_spacing: bool,
    pub simulate_reduced_motion: bool,
    pub simulate_reduced_transparency: bool,
    pub os_prefers_dark_sim: bool,
    pub a11y_popover_open: bool,
    pub toasts: Vec<ToastItem>,
    pub copy_fallback: Option<CopyFallbackState>,
    pub persistence_status: PersistenceStatus,
    state_path: Option<PathBuf>,
    persist_enabled: bool,
    next_toast_id: u64,
}

impl StudioState {
    /// Builds runtime state from boot context without performing disk writes.
    #[must_use]
    pub fn from_boot(boot: StudioBootContext) -> Self {
        let mut registry = ThemeRegistry::new();
        for custom in boot.initial.custom_themes {
            let _ = registry.upsert_custom(custom);
        }
        let persistence_status = if boot.persist_enabled && boot.state_path.is_some() {
            PersistenceStatus::Saved
        } else {
            PersistenceStatus::SessionOnly
        };
        let mut state = Self {
            active_view: boot.initial.active_view,
            sidebar_collapsed: boot.initial.sidebar_collapsed,
            config: boot.initial.config,
            registry,
            dual_profile_enabled: boot.initial.dual_profile_enabled,
            series_labels: boot.initial.series_labels,
            dual_profile: boot.initial.dual_profile,
            inspect_spacing: boot.initial.inspect_spacing,
            simulate_reduced_motion: boot.initial.simulate_reduced_motion,
            simulate_reduced_transparency: boot.initial.simulate_reduced_transparency,
            os_prefers_dark_sim: boot.initial.os_prefers_dark_sim,
            a11y_popover_open: false,
            toasts: Vec::new(),
            copy_fallback: None,
            persistence_status,
            state_path: boot.state_path,
            persist_enabled: boot.persist_enabled,
            next_toast_id: 1,
        };
        if let Some(notice) = boot.startup_notice {
            state.push_toast(ItAlertTone::Warn, "State recovered", Some(notice));
        }
        state
    }

    /// Snapshots persistable fields for atomic JSON storage.
    #[must_use]
    pub fn to_persisted(&self) -> StudioPersistedState {
        StudioPersistedState {
            schema_version: crate::persistence::STUDIO_SCHEMA_VERSION,
            active_view: self.active_view,
            sidebar_collapsed: self.sidebar_collapsed,
            config: self.config.clone(),
            custom_themes: self.registry.custom_themes().to_vec(),
            dual_profile_enabled: self.dual_profile_enabled,
            series_labels: self.series_labels,
            dual_profile: self.dual_profile.clone(),
            inspect_spacing: self.inspect_spacing,
            simulate_reduced_motion: self.simulate_reduced_motion,
            simulate_reduced_transparency: self.simulate_reduced_transparency,
            os_prefers_dark_sim: self.os_prefers_dark_sim,
        }
    }

    /// Returns generic [`AppThemeDefaults`] reflecting the active dual-profile toggle.
    #[must_use]
    pub const fn host_defaults(&self) -> AppThemeDefaults {
        host_defaults_for(self.dual_profile_enabled)
    }

    /// Returns the active chart series alias namespace for Studio views.
    #[must_use]
    pub const fn series_namespace(&self) -> SeriesNamespace {
        self.series_labels.to_series_namespace()
    }

    /// Resolves the live theme snapshot using current config, registry, and OS simulation.
    #[must_use]
    pub fn resolved_theme(&self) -> ResolvedTheme {
        resolve_theme(
            &self.config,
            &self.registry,
            self.host_defaults(),
            self.os_prefers_dark_sim,
        )
    }

    /// Persists state if persistence is enabled and a state path is configured.
    pub fn persist_now(&mut self) {
        if !self.persist_enabled {
            self.persistence_status = PersistenceStatus::SessionOnly;
            return;
        }
        let Some(path) = self.state_path.as_deref() else {
            self.persistence_status = PersistenceStatus::SessionOnly;
            return;
        };
        match save_persisted_state(path, &self.to_persisted()) {
            Ok(()) => self.persistence_status = PersistenceStatus::Saved,
            Err(err) => {
                self.persistence_status = PersistenceStatus::SaveError;
                self.push_toast(ItAlertTone::Danger, "Persistence failed", Some(err));
            }
        }
    }

    pub fn push_toast(
        &mut self,
        tone: ItAlertTone,
        heading: impl Into<String>,
        body: Option<String>,
    ) {
        let id = self.next_toast_id;
        self.next_toast_id = self.next_toast_id.saturating_add(1);
        self.toasts.push(ToastItem {
            id,
            tone,
            heading: heading.into(),
            body,
        });
        if self.toasts.len() > MAX_TOASTS {
            let overflow = self.toasts.len() - MAX_TOASTS;
            self.toasts.drain(0..overflow);
        }
    }

    pub fn dismiss_toast(&mut self, id: u64) {
        self.toasts.retain(|t| t.id != id);
    }

    pub fn set_active_view(&mut self, view: StudioView) {
        self.active_view = view;
        self.persist_now();
    }

    pub fn toggle_sidebar(&mut self) {
        self.sidebar_collapsed = !self.sidebar_collapsed;
        self.persist_now();
    }

    pub fn select_theme(&mut self, theme_id: &str) {
        if let Some(def) = self.registry.get(theme_id) {
            match def.kind {
                ThemeKind::Dark => {
                    self.config.appearance = AppearanceMode::Dark;
                    self.config.active_dark_theme_id = def.id.to_string();
                }
                ThemeKind::Light => {
                    self.config.appearance = AppearanceMode::Light;
                    self.config.active_light_theme_id = def.id.to_string();
                }
            }
            self.persist_now();
        }
    }

    pub fn toggle_polarity(&mut self) {
        let current = self.resolved_theme().kind;
        match current {
            ThemeKind::Dark => {
                self.config.appearance = AppearanceMode::Light;
                if self.config.active_light_theme_id.is_empty() {
                    self.config.active_light_theme_id = DEFAULT_LIGHT_THEME_ID.to_string();
                }
            }
            ThemeKind::Light => {
                self.config.appearance = AppearanceMode::Dark;
                if self.config.active_dark_theme_id.is_empty() {
                    self.config.active_dark_theme_id = DEFAULT_DARK_THEME_ID.to_string();
                }
            }
        }
        self.persist_now();
    }

    pub fn set_density(&mut self, density: Density) {
        self.config.density = density;
        self.persist_now();
    }

    pub fn set_glass(&mut self, glass: GlassIntensity) {
        self.config.glass = glass;
        self.persist_now();
    }

    pub fn toggle_inspect_spacing(&mut self) {
        self.inspect_spacing = !self.inspect_spacing;
        self.persist_now();
    }

    pub fn set_reduced_motion(&mut self, enabled: bool) {
        self.simulate_reduced_motion = enabled;
        self.persist_now();
    }

    pub fn set_reduced_transparency(&mut self, enabled: bool) {
        self.simulate_reduced_transparency = enabled;
        self.persist_now();
    }

    pub fn trigger_copy(&mut self, label: impl Into<String>, content: String) {
        let label = label.into();
        match copy_text_to_clipboard(&content) {
            ClipboardResult::Copied => {
                self.push_toast(ItAlertTone::Safe, format!("Copied {label}"), None);
            }
            ClipboardResult::FallbackInline => {
                self.copy_fallback = Some(CopyFallbackState {
                    label: label.clone(),
                    content,
                });
                self.push_toast(
                    ItAlertTone::Info,
                    format!("{label} ready to copy"),
                    Some("Clipboard unavailable; select text from the dialog.".to_string()),
                );
            }
        }
    }

    pub fn close_copy_fallback(&mut self) {
        self.copy_fallback = None;
    }

    /// Returns whether disk persistence and AppData exports are enabled for this session.
    #[must_use]
    pub const fn persist_enabled(&self) -> bool {
        self.persist_enabled
    }

    /// Resolves the AppData export directory when persistence is enabled.
    #[must_use]
    pub fn exports_dir(&self) -> Option<PathBuf> {
        if !self.persist_enabled {
            return None;
        }
        self.state_path
            .as_deref()
            .and_then(Path::parent)
            .filter(|dir| !dir.as_os_str().is_empty())
            .map(|dir| dir.join("exports"))
            .or_else(resolve_exports_dir)
    }

    /// Activates the given theme definition matching its polarity and persists state.
    pub fn activate_theme_def(&mut self, def: &ThemeDefinition) {
        match def.kind {
            ThemeKind::Dark => {
                self.config.appearance = AppearanceMode::Dark;
                self.config.active_dark_theme_id = def.id.to_string();
            }
            ThemeKind::Light => {
                self.config.appearance = AppearanceMode::Light;
                self.config.active_light_theme_id = def.id.to_string();
            }
        }
        self.persist_now();
    }

    /// Duplicates `source_id` into an editable custom theme and activates it.
    pub fn duplicate_theme_as_custom(
        &mut self,
        source_id: &str,
    ) -> Result<ThemeDefinition, String> {
        let created = duplicate_theme_for_studio(&mut self.registry, source_id, None)
            .map_err(|err| err.to_string())?;
        self.activate_theme_def(&created);
        self.push_toast(
            ItAlertTone::Safe,
            "Duplicated as custom theme",
            Some(format!("Now editing '{}'.", created.name)),
        );
        Ok(created)
    }

    /// Upserts a custom theme, keeps active polarity synchronized, and persists state.
    pub fn upsert_custom_theme(&mut self, def: ThemeDefinition) -> Result<(), String> {
        let id = def.id.as_str().to_string();
        let active_id = self.resolved_theme().theme_id().to_string();
        let matches_active = active_id == id
            || self.config.active_dark_theme_id == id
            || self.config.active_light_theme_id == id;
        self.registry
            .upsert_custom(def.clone())
            .map_err(|err| err.to_string())?;
        if matches_active {
            self.activate_theme_def(&def);
        } else {
            self.persist_now();
        }
        Ok(())
    }

    /// Deletes a custom theme and resets active selection if it was active.
    pub fn delete_custom_theme(&mut self, id: &str) -> Result<ThemeDefinition, String> {
        let removed = remove_custom_theme(&mut self.registry, id).map_err(|err| err.to_string())?;
        if self.config.active_dark_theme_id == id {
            self.config.active_dark_theme_id = DEFAULT_DARK_THEME_ID.to_string();
        }
        if self.config.active_light_theme_id == id {
            self.config.active_light_theme_id = DEFAULT_LIGHT_THEME_ID.to_string();
        }
        self.persist_now();
        self.push_toast(
            ItAlertTone::Info,
            "Custom theme deleted",
            Some(format!("Removed '{}'.", removed.name)),
        );
        Ok(removed)
    }

    /// Parses and imports a custom theme JSON payload, activating it on success.
    pub fn import_custom_theme(&mut self, json: &str) -> Result<ThemeDefinition, String> {
        let imported = import_custom_theme_from_json(&mut self.registry, json)
            .map_err(|err| err.to_string())?;
        self.activate_theme_def(&imported);
        self.push_toast(
            ItAlertTone::Safe,
            "Custom theme imported",
            Some(format!("Activated '{}'.", imported.name)),
        );
        Ok(imported)
    }

    /// Selects a curated polarity-aware accent swatch (clearing custom hex override).
    pub fn set_accent_swatch(&mut self, swatch_id: Option<String>) {
        self.config.accent_swatch_id = swatch_id;
        self.config.vibe.accent_override = None;
        self.persist_now();
    }

    /// Sets or clears the custom accent hex override.
    pub fn set_accent_override(&mut self, hex: Option<HexColor>) {
        self.config.vibe.accent_override = hex;
        self.persist_now();
    }

    /// Writes `def` as JSON into the Studio AppData exports folder when persistence is enabled.
    pub fn export_theme_to_appdata(&mut self, def: &ThemeDefinition) -> Result<PathBuf, String> {
        let Some(dir) = self.exports_dir() else {
            return Err("AppData exports are disabled in session-only mode.".to_string());
        };
        let path = export_theme_to_dir(&dir, def)?;
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("theme.json");
        self.push_toast(
            ItAlertTone::Safe,
            "Exported theme JSON",
            Some(format!("Saved {file_name} to Studio AppData exports.")),
        );
        Ok(path)
    }
}
