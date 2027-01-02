//! Atomic local app-data persistence and corrupt-file quarantine for Studio state.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use idle_theme_core::{
    AppThemeDefaults, ThemeConfig, ThemeDefinition, find_builtin_theme, validate_theme_id,
};
use serde::{Deserialize, Serialize};

use crate::state::{DualProfileRecord, SeriesLabelPreset, StudioView, host_defaults_for};

/// Persisted JSON schema version for `studio_state.json`.
pub const STUDIO_SCHEMA_VERSION: u32 = 1;

const STATE_FILE_NAME: &str = "studio_state.json";
const EXPORTS_DIR_NAME: &str = "exports";
const APP_DIR_NAME: &str = "idle-theme-studio";

const fn default_schema_version() -> u32 {
    STUDIO_SCHEMA_VERSION
}

const fn default_true() -> bool {
    true
}

/// Serializable desktop workbench state stored under local app-data storage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StudioPersistedState {
    /// Schema revision checked on load (`STUDIO_SCHEMA_VERSION`).
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    /// Active sidebar view.
    pub active_view: StudioView,
    /// Whether the left navigation rail is collapsed.
    pub sidebar_collapsed: bool,
    /// Active appearance/theme configuration.
    pub config: ThemeConfig,
    /// User-created custom themes (built-ins are never duplicated here).
    pub custom_themes: Vec<ThemeDefinition>,
    /// Enables the optional dual-profile theme switcher inside View 6.
    pub dual_profile_enabled: bool,
    /// Optional chart series label preset previewed across Studio views.
    pub series_labels: SeriesLabelPreset,
    /// Dual-profile theme mapping used when dual profiles are enabled.
    pub dual_profile: DualProfileRecord,
    /// Whether the Spacing & Padding Overlay Inspector is active.
    pub inspect_spacing: bool,
    /// Simulated `prefers-reduced-motion` override.
    pub simulate_reduced_motion: bool,
    /// Simulated `prefers-reduced-transparency` override.
    pub simulate_reduced_transparency: bool,
    /// Simulated OS dark-mode flag for `AppearanceMode::FollowWindows`.
    #[serde(default = "default_true")]
    pub os_prefers_dark_sim: bool,
}

impl StudioPersistedState {
    /// Returns generic [`AppThemeDefaults`] reflecting the persisted dual-profile toggle.
    #[must_use]
    pub const fn host_defaults(&self) -> AppThemeDefaults {
        host_defaults_for(self.dual_profile_enabled)
    }
}

impl Default for StudioPersistedState {
    fn default() -> Self {
        Self {
            schema_version: STUDIO_SCHEMA_VERSION,
            active_view: StudioView::OverviewTokens,
            sidebar_collapsed: false,
            config: ThemeConfig::default(),
            custom_themes: Vec::new(),
            dual_profile_enabled: false,
            series_labels: SeriesLabelPreset::Generic,
            dual_profile: DualProfileRecord::default(),
            inspect_spacing: false,
            simulate_reduced_motion: false,
            simulate_reduced_transparency: false,
            os_prefers_dark_sim: true,
        }
    }
}

/// Outcome returned when loading persisted Studio state from disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadStateOutcome {
    /// Loaded state, or clean defaults if missing/corrupt.
    pub state: StudioPersistedState,
    /// `true` when an existing file was unreadable or had an unsupported schema version.
    pub recovered_from_corrupt: bool,
    /// Optional human-readable warning message surfaced as a startup toast.
    pub notice: Option<String>,
}

/// Resolves the OS-appropriate local app-data directory using pure `std::env`.
#[must_use]
pub fn resolve_data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("LOCALAPPDATA")
            .filter(|v| !v.is_empty())
            .map(|root| PathBuf::from(root).join(APP_DIR_NAME))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
            return Some(PathBuf::from(xdg).join(APP_DIR_NAME));
        }
        std::env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .map(|home| PathBuf::from(home).join(".config").join(APP_DIR_NAME))
    }
}

/// Resolves the default `studio_state.json` path under local app-data storage.
#[must_use]
pub fn resolve_state_path() -> Option<PathBuf> {
    resolve_data_dir().map(|dir| dir.join(STATE_FILE_NAME))
}

/// Resolves the explicit user export directory under local app-data storage.
#[must_use]
pub fn resolve_exports_dir() -> Option<PathBuf> {
    resolve_data_dir().map(|dir| dir.join(EXPORTS_DIR_NAME))
}

/// Returns `<path>.corrupt` (preserving the original filename, e.g., `studio_state.json.corrupt`).
#[must_use]
pub fn corrupt_backup_path(path: &Path) -> PathBuf {
    append_suffix(path, ".corrupt")
}

/// Returns the sibling temp file path `<path>.tmp` used for atomic write-temp-rename.
#[must_use]
pub fn temp_state_path(path: &Path) -> PathBuf {
    append_suffix(path, ".tmp")
}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(suffix);
    PathBuf::from(name)
}

/// Atomically writes `state` as pretty UTF-8 JSON (LF-only) to `path` via temp-file rename.
pub fn save_persisted_state(path: &Path, state: &StudioPersistedState) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|err| format!("create data dir failed: {err}"))?;
    }
    let mut owned;
    let to_serialize = if state.schema_version == STUDIO_SCHEMA_VERSION {
        state
    } else {
        owned = state.clone();
        owned.schema_version = STUDIO_SCHEMA_VERSION;
        &owned
    };
    let mut json = serde_json::to_string_pretty(to_serialize)
        .map_err(|err| format!("serialize studio state failed: {err}"))?;
    if !json.ends_with('\n') {
        json.push('\n');
    }
    let tmp_path = temp_state_path(path);
    {
        let mut file =
            File::create(&tmp_path).map_err(|err| format!("create temp state failed: {err}"))?;
        file.write_all(json.as_bytes())
            .map_err(|err| format!("write temp state failed: {err}"))?;
        file.sync_all()
            .map_err(|err| format!("sync temp state failed: {err}"))?;
    }
    fs::rename(&tmp_path, path).map_err(|err| {
        let _ = fs::remove_file(&tmp_path);
        format!("replace state file failed: {err}")
    })
}

/// Loads persisted state from `path`, quarantining corrupt or incompatible files as `.corrupt`.
#[must_use]
pub fn load_persisted_state(path: Option<&Path>) -> LoadStateOutcome {
    let Some(target) = path else {
        return LoadStateOutcome {
            state: StudioPersistedState::default(),
            recovered_from_corrupt: false,
            notice: None,
        };
    };
    if !target.exists() {
        return LoadStateOutcome {
            state: StudioPersistedState::default(),
            recovered_from_corrupt: false,
            notice: None,
        };
    }
    let text = match fs::read_to_string(target) {
        Ok(content) => content,
        Err(err) => {
            return quarantine_and_default(target, format!("Could not read state file: {err}"));
        }
    };
    let mut parsed: StudioPersistedState = match serde_json::from_str(&text) {
        Ok(state) => state,
        Err(err) => {
            return quarantine_and_default(target, format!("Saved state JSON was invalid: {err}"));
        }
    };
    if parsed.schema_version != STUDIO_SCHEMA_VERSION {
        return quarantine_and_default(
            target,
            format!(
                "Unsupported state schema version {} (expected {STUDIO_SCHEMA_VERSION})",
                parsed.schema_version
            ),
        );
    }
    parsed
        .custom_themes
        .retain(|def| find_builtin_theme(def.id.as_str()).is_none());
    LoadStateOutcome {
        state: parsed,
        recovered_from_corrupt: false,
        notice: None,
    }
}

/// Atomically exports a `ThemeDefinition` JSON file into `exports_dir/<id>.json`.
pub fn export_theme_to_dir(exports_dir: &Path, def: &ThemeDefinition) -> Result<PathBuf, String> {
    validate_theme_id(def.id.as_str()).map_err(|err| format!("invalid theme id: {err}"))?;
    let mut json = crate::snippets::format_theme_json(def)?;
    if !json.ends_with('\n') {
        json.push('\n');
    }
    fs::create_dir_all(exports_dir).map_err(|err| format!("create exports dir failed: {err}"))?;
    let target = exports_dir.join(format!("{}.json", def.id.as_str()));
    let tmp_path = temp_state_path(&target);
    {
        let mut file =
            File::create(&tmp_path).map_err(|err| format!("create temp export failed: {err}"))?;
        file.write_all(json.as_bytes())
            .map_err(|err| format!("write temp export failed: {err}"))?;
        file.sync_all()
            .map_err(|err| format!("sync temp export failed: {err}"))?;
    }
    fs::rename(&tmp_path, &target).map_err(|err| {
        let _ = fs::remove_file(&tmp_path);
        format!("replace export file failed: {err}")
    })?;
    Ok(target)
}

fn quarantine_and_default(target: &Path, reason: String) -> LoadStateOutcome {
    let backup = corrupt_backup_path(target);
    let _ = fs::remove_file(&backup);
    let moved = fs::rename(target, &backup).is_ok();
    let notice = if moved {
        format!("{reason}. Quarantined backup to .corrupt and reset to defaults.")
    } else {
        format!("{reason}. Reset to defaults.")
    };
    LoadStateOutcome {
        state: StudioPersistedState::default(),
        recovered_from_corrupt: true,
        notice: Some(notice),
    }
}

impl crate::state::StudioState {
    /// Resolves the AppData export directory when persistence is enabled.
    #[must_use]
    pub fn exports_dir(&self) -> Option<PathBuf> {
        if !self.persist_enabled() {
            return None;
        }
        self.state_path()
            .and_then(Path::parent)
            .filter(|dir| !dir.as_os_str().is_empty())
            .map(|dir| dir.join(EXPORTS_DIR_NAME))
            .or_else(resolve_exports_dir)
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
            idle_theme_dioxus::ItAlertTone::Safe,
            "Exported theme JSON",
            Some(format!("Saved {file_name} to Studio AppData exports.")),
        );
        Ok(path)
    }
}
