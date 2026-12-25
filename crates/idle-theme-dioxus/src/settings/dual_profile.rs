//! Dual-profile theme state, distinct-theme lockout logic, and typed callback payloads.

use idle_theme_core::{
    DEFAULT_DARK_THEME_ID, DEFAULT_LIGHT_THEME_ID, HexColor, ThemeConfig, ThemeKind,
    enforce_distinct_profile_themes, resolve_theme_alias,
};

const DEFAULT_KIT_DARK_THEME_ID: &str = "kit-violet-dark";
const DEFAULT_KIT_LIGHT_THEME_ID: &str = "kit-violet-light";

/// Profile selector option used by dual-profile applications (`idle-market`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItProfileKind {
    #[default]
    Standard,
    Kit31d,
}

impl ItProfileKind {
    /// Returns the canonical option value string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Kit31d => "kit-31d",
        }
    }

    /// Returns the human-readable profile label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Kit31d => "KIT (31d)",
        }
    }

    /// Returns the sibling profile variant.
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::Standard => Self::Kit31d,
            Self::Kit31d => Self::Standard,
        }
    }

    /// Parses a profile kind from its canonical option value string.
    #[must_use]
    pub fn from_option_str(value: &str) -> Self {
        match value {
            "kit-31d" => Self::Kit31d,
            _ => Self::Standard,
        }
    }
}

/// Dual-profile theme pairing state for apps with `supports_dual_profile == true`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItDualProfileState {
    /// Currently edited profile slot.
    pub active_profile: ItProfileKind,
    /// Dark theme ID assigned to the `Standard` profile.
    pub standard_theme_id: String,
    /// Dark theme ID assigned to the `KIT (31d)` profile.
    pub kit_theme_id: String,
    /// Optional light theme ID assigned to the `Standard` profile.
    pub standard_light_theme_id: Option<String>,
    /// Optional light theme ID assigned to the `KIT (31d)` profile.
    pub kit_light_theme_id: Option<String>,
    /// Optional accent hex override assigned to the `Standard` profile.
    pub standard_accent_override: Option<HexColor>,
    /// Optional accent hex override assigned to the `KIT (31d)` profile.
    pub kit_accent_override: Option<HexColor>,
    /// When `true`, theme cards used by the sibling profile are locked out.
    pub enforce_distinct_profile_themes: bool,
}

impl Default for ItDualProfileState {
    fn default() -> Self {
        Self {
            active_profile: ItProfileKind::Standard,
            standard_theme_id: DEFAULT_DARK_THEME_ID.to_string(),
            kit_theme_id: DEFAULT_KIT_DARK_THEME_ID.to_string(),
            standard_light_theme_id: Some(DEFAULT_LIGHT_THEME_ID.to_string()),
            kit_light_theme_id: Some(DEFAULT_KIT_LIGHT_THEME_ID.to_string()),
            standard_accent_override: None,
            kit_accent_override: None,
            enforce_distinct_profile_themes: true,
        }
    }
}

impl ItDualProfileState {
    /// Creates a dual-profile state with canonical light pair defaults and lockout enabled.
    #[must_use]
    pub fn new(
        active_profile: ItProfileKind,
        standard_theme_id: impl Into<String>,
        kit_theme_id: impl Into<String>,
    ) -> Self {
        Self {
            active_profile,
            standard_theme_id: standard_theme_id.into(),
            kit_theme_id: kit_theme_id.into(),
            standard_light_theme_id: Some(DEFAULT_LIGHT_THEME_ID.to_string()),
            kit_light_theme_id: Some(DEFAULT_KIT_LIGHT_THEME_ID.to_string()),
            standard_accent_override: None,
            kit_accent_override: None,
            enforce_distinct_profile_themes: true,
        }
    }

    /// Sets the light-mode theme pair for `Standard` and `KIT (31d)`.
    #[must_use]
    pub fn with_light_themes(
        mut self,
        standard_light: impl Into<String>,
        kit_light: impl Into<String>,
    ) -> Self {
        self.standard_light_theme_id = Some(standard_light.into());
        self.kit_light_theme_id = Some(kit_light.into());
        self
    }

    /// Sets per-profile custom accent hex overrides.
    #[must_use]
    pub const fn with_accent_overrides(
        mut self,
        standard: Option<HexColor>,
        kit: Option<HexColor>,
    ) -> Self {
        self.standard_accent_override = standard;
        self.kit_accent_override = kit;
        self
    }

    /// Configures whether sibling-profile theme cards are mechanically locked out.
    #[must_use]
    pub const fn with_enforce_distinct(mut self, enforce: bool) -> Self {
        self.enforce_distinct_profile_themes = enforce;
        self
    }

    /// Returns a copy with dark themes, light themes, and accent overrides swapped.
    #[must_use]
    pub fn swapped(&self) -> Self {
        Self {
            active_profile: self.active_profile,
            standard_theme_id: self.kit_theme_id.clone(),
            kit_theme_id: self.standard_theme_id.clone(),
            standard_light_theme_id: self.kit_light_theme_id.clone(),
            kit_light_theme_id: self.standard_light_theme_id.clone(),
            standard_accent_override: self.kit_accent_override,
            kit_accent_override: self.standard_accent_override,
            enforce_distinct_profile_themes: self.enforce_distinct_profile_themes,
        }
    }

    /// Returns the active profile's primary (dark) theme ID.
    #[must_use]
    pub fn active_theme_id(&self) -> &str {
        match self.active_profile {
            ItProfileKind::Standard => self.standard_theme_id.as_str(),
            ItProfileKind::Kit31d => self.kit_theme_id.as_str(),
        }
    }

    /// Returns the label and primary (dark) theme ID of the inactive profile.
    #[must_use]
    pub fn other_profile_theme_id(&self) -> (&'static str, &str) {
        let other = self.active_profile.other();
        (other.label(), self.theme_id_for(other, ThemeKind::Dark))
    }

    /// Returns the theme ID assigned to `profile` for `kind` (light falls back to primary).
    #[must_use]
    pub fn theme_id_for(&self, profile: ItProfileKind, kind: ThemeKind) -> &str {
        match (profile, kind) {
            (ItProfileKind::Standard, ThemeKind::Dark) => self.standard_theme_id.as_str(),
            (ItProfileKind::Kit31d, ThemeKind::Dark) => self.kit_theme_id.as_str(),
            (ItProfileKind::Standard, ThemeKind::Light) => self
                .standard_light_theme_id
                .as_deref()
                .unwrap_or(self.standard_theme_id.as_str()),
            (ItProfileKind::Kit31d, ThemeKind::Light) => self
                .kit_light_theme_id
                .as_deref()
                .unwrap_or(self.kit_theme_id.as_str()),
        }
    }

    /// Returns the active profile's theme ID for `kind`.
    #[must_use]
    pub fn active_theme_id_for_kind(&self, kind: ThemeKind) -> &str {
        self.theme_id_for(self.active_profile, kind)
    }

    /// Returns the sibling profile's label and theme ID for `kind`.
    #[must_use]
    pub fn other_profile_theme_id_for_kind(&self, kind: ThemeKind) -> (&'static str, &str) {
        let other = self.active_profile.other();
        (other.label(), self.theme_id_for(other, kind))
    }

    /// Returns `true` when the two profiles use distinct themes for `kind` (alias-resolved).
    #[must_use]
    pub fn is_distinct_for_kind(&self, kind: ThemeKind) -> bool {
        let std_id = resolve_theme_alias(self.theme_id_for(ItProfileKind::Standard, kind));
        let kit_id = resolve_theme_alias(self.theme_id_for(ItProfileKind::Kit31d, kind));
        std_id != kit_id
    }

    /// Returns the sibling profile label if `theme_id` is in use by it for `kind`.
    #[must_use]
    pub fn in_use_by_other_profile(&self, theme_id: &str, kind: ThemeKind) -> Option<&'static str> {
        let (other_label, other_id) = self.other_profile_theme_id_for_kind(kind);
        (resolve_theme_alias(other_id) == resolve_theme_alias(theme_id)).then_some(other_label)
    }

    /// Returns the sibling profile label when `theme_id` must be locked out for `kind`.
    #[must_use]
    pub fn locked_by_other_profile(&self, theme_id: &str, kind: ThemeKind) -> Option<&'static str> {
        self.enforce_distinct_profile_themes
            .then(|| self.in_use_by_other_profile(theme_id, kind))
            .flatten()
    }

    /// Returns the custom accent hex override for `profile`.
    #[must_use]
    pub const fn accent_override_for(&self, profile: ItProfileKind) -> Option<HexColor> {
        match profile {
            ItProfileKind::Standard => self.standard_accent_override,
            ItProfileKind::Kit31d => self.kit_accent_override,
        }
    }

    /// Returns the custom accent hex override for the active profile.
    #[must_use]
    pub const fn active_accent_override(&self) -> Option<HexColor> {
        self.accent_override_for(self.active_profile)
    }

    /// Sets or clears the custom accent hex override for `profile`.
    pub const fn set_accent_override(&mut self, profile: ItProfileKind, hex: Option<HexColor>) {
        match profile {
            ItProfileKind::Standard => self.standard_accent_override = hex,
            ItProfileKind::Kit31d => self.kit_accent_override = hex,
        }
    }

    /// Assigns `theme_id` to `profile` for `kind`, refusing collisions when enforced.
    pub fn set_theme_for_profile(
        &mut self,
        profile: ItProfileKind,
        theme_id: String,
        kind: ThemeKind,
    ) -> bool {
        if self.enforce_distinct_profile_themes {
            let sibling_id = self.theme_id_for(profile.other(), kind);
            if resolve_theme_alias(sibling_id) == resolve_theme_alias(&theme_id) {
                return false;
            }
        }
        match (profile, kind) {
            (ItProfileKind::Standard, ThemeKind::Dark) => self.standard_theme_id = theme_id,
            (ItProfileKind::Kit31d, ThemeKind::Dark) => self.kit_theme_id = theme_id,
            (ItProfileKind::Standard, ThemeKind::Light) => {
                self.standard_light_theme_id = Some(theme_id);
            }
            (ItProfileKind::Kit31d, ThemeKind::Light) => {
                self.kit_light_theme_id = Some(theme_id);
            }
        }
        true
    }

    /// Separates colliding dark/light pairs when `enforce_distinct_profile_themes` is enabled.
    pub fn enforce_distinct_pairs(&mut self) {
        if !self.enforce_distinct_profile_themes {
            return;
        }
        let _ = enforce_distinct_profile_themes(
            &self.standard_theme_id,
            &mut self.kit_theme_id,
            ThemeKind::Dark,
        );
        if let (Some(std_light), Some(kit_light)) = (
            self.standard_light_theme_id.as_deref(),
            self.kit_light_theme_id.as_mut(),
        ) {
            let _ = enforce_distinct_profile_themes(std_light, kit_light, ThemeKind::Light);
        }
    }

    /// Writes the active profile's dark (and optional light) theme IDs into `config`.
    pub fn apply_themes_to_config(&self, config: &mut ThemeConfig) {
        config.active_dark_theme_id = self
            .theme_id_for(self.active_profile, ThemeKind::Dark)
            .to_string();
        let light_opt = match self.active_profile {
            ItProfileKind::Standard => self.standard_light_theme_id.as_deref(),
            ItProfileKind::Kit31d => self.kit_light_theme_id.as_deref(),
        };
        if let Some(light_id) = light_opt {
            config.active_light_theme_id = light_id.to_string();
        }
    }

    /// Writes the active profile's theme IDs and accent override into `config`.
    pub fn apply_to_config(&self, config: &mut ThemeConfig) {
        self.apply_themes_to_config(config);
        config.vibe.accent_override = self.active_accent_override();
    }
}

/// Typed callback payload emitted when a dual-profile theme card is selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItProfileThemeSelection {
    /// Profile that received the new theme assignment.
    pub profile: ItProfileKind,
    /// Selected theme identifier.
    pub theme_id: String,
    /// Polarity of the selected theme.
    pub kind: ThemeKind,
    /// Updated dual-profile state after applying the selection.
    pub dual_profile: ItDualProfileState,
}

/// Typed callback payload emitted when a dual-profile accent swatch or override changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItProfileAccentChange {
    /// Profile that received the accent update.
    pub profile: ItProfileKind,
    /// Updated swatch identifier (`None` for theme default).
    pub accent_swatch_id: Option<String>,
    /// Updated custom accent hex override for `profile`.
    pub accent_override: Option<HexColor>,
    /// Updated dual-profile state after applying the accent override.
    pub dual_profile: ItDualProfileState,
}
