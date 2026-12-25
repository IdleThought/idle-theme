//! Shared state types, labels, and pure CRUD/JSON helpers for `ItAppearanceSettingsPanel`.

use std::collections::BTreeMap;

use idle_theme_core::{
    AmbientGlowLevel, CornerStyle, Density, GlassIntensity, HexColor, ThemeDefinition, ThemeError,
    ThemeKind, ThemePalette, ThemeRegistry, find_builtin_theme, slugify_theme_id,
};
use idle_theme_css::SeriesNamespace;
use idle_theme_icons::IconId;

use crate::data::ItTone;
use crate::feedback::ItAlertTone;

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
    /// Theme ID assigned to the `Standard` profile.
    pub standard_theme_id: String,
    /// Theme ID assigned to the `KIT (31d)` profile.
    pub kit_theme_id: String,
}

impl ItDualProfileState {
    /// Returns a copy with `standard_theme_id` and `kit_theme_id` swapped.
    #[must_use]
    pub fn swapped(&self) -> Self {
        Self {
            active_profile: self.active_profile,
            standard_theme_id: self.kit_theme_id.clone(),
            kit_theme_id: self.standard_theme_id.clone(),
        }
    }

    /// Returns the active profile's theme ID.
    #[must_use]
    pub fn active_theme_id(&self) -> &str {
        match self.active_profile {
            ItProfileKind::Standard => self.standard_theme_id.as_str(),
            ItProfileKind::Kit31d => self.kit_theme_id.as_str(),
        }
    }

    /// Returns the label and theme ID of the inactive profile.
    #[must_use]
    pub fn other_profile_theme_id(&self) -> (&'static str, &str) {
        match self.active_profile {
            ItProfileKind::Standard => (ItProfileKind::Kit31d.label(), self.kit_theme_id.as_str()),
            ItProfileKind::Kit31d => (
                ItProfileKind::Standard.label(),
                self.standard_theme_id.as_str(),
            ),
        }
    }
}

/// Structured status banner payload surfaced inside the Custom Theme Studio section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItSettingsBanner {
    /// Alert severity tone.
    pub tone: ItAlertTone,
    /// Short summary heading.
    pub heading: String,
    /// Detailed human-readable message.
    pub message: String,
}

impl ItSettingsBanner {
    /// Creates a new status banner payload.
    #[must_use]
    pub fn new(tone: ItAlertTone, heading: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            tone,
            heading: heading.into(),
            message: message.into(),
        }
    }
}

/// Resolves an overridden display label for `id`, falling back to `default_name`.
#[must_use]
pub fn display_name_for<'a>(
    overrides: &'a BTreeMap<String, String>,
    id: &str,
    default_name: &'a str,
) -> &'a str {
    overrides
        .get(id)
        .map(String::as_str)
        .unwrap_or(default_name)
}

/// Maps a WCAG 2.1 contrast ratio to its headline badge tone, icon, and label.
#[must_use]
pub fn wcag_headline_badge(min_ratio: f64) -> (ItTone, IconId, &'static str) {
    if min_ratio >= 7.0 {
        (ItTone::Safe, IconId::Check, "AAA")
    } else if min_ratio >= 4.5 {
        (ItTone::Safe, IconId::Check, "AA")
    } else {
        (ItTone::Warn, IconId::AlertTriangle, "LOW")
    }
}

/// Exports any theme in `registry` as pretty-printed canonical JSON.
pub fn export_theme_to_json(
    registry: &ThemeRegistry,
    theme_id: &str,
) -> Result<String, ThemeError> {
    registry.export_theme_json(theme_id)
}

/// Imports a custom theme JSON payload (supporting canonical and legacy series aliases).
pub fn import_custom_theme_from_json(
    registry: &mut ThemeRegistry,
    json: &str,
) -> Result<ThemeDefinition, ThemeError> {
    registry.import_custom_json(json)
}

/// Duplicates any built-in or custom theme under a collision-free custom ID and name.
pub fn duplicate_theme_for_studio(
    registry: &mut ThemeRegistry,
    source_id: &str,
    requested_name: Option<&str>,
) -> Result<ThemeDefinition, ThemeError> {
    let source = registry
        .get(source_id)
        .ok_or_else(|| ThemeError::ThemeNotFound {
            id: source_id.to_string(),
        })?;
    let base_name = requested_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("{} Copy", source.name));
    let base_slug = slugify_theme_id(&base_name)?;

    let mut attempt = 1usize;
    let unique_id = loop {
        let suffix = if attempt == 1 {
            "-custom".to_string()
        } else {
            format!("-custom-{attempt}")
        };
        let max_prefix = 64usize.saturating_sub(suffix.len());
        let mut prefix = base_slug.as_str();
        if prefix.len() > max_prefix {
            prefix = &prefix[..max_prefix];
        }
        let prefix = prefix.trim_end_matches('-');
        let candidate_str = if prefix.is_empty() {
            format!("theme{suffix}")
        } else {
            format!("{prefix}{suffix}")
        };
        let candidate = idle_theme_core::ThemeId::new(candidate_str)?;
        let exists = find_builtin_theme(candidate.as_str()).is_some()
            || registry.get(candidate.as_str()).is_some();
        if !exists {
            break candidate;
        }
        attempt += 1;
    };

    registry.duplicate_as_custom(source_id, unique_id, base_name)
}

/// Deletes a custom theme from `registry` (rejecting built-in or missing IDs).
pub fn delete_custom_theme(
    registry: &mut ThemeRegistry,
    id: &str,
) -> Result<ThemeDefinition, ThemeError> {
    registry.remove_custom(id)
}

/// Updates one canonical slot (`bg_canvas`..`series_8`) in `palette`, returning `true` if matched.
pub fn update_palette_slot(palette: &mut ThemePalette, slot_key: &str, color: HexColor) -> bool {
    match slot_key {
        "bg_canvas" => palette.bg_canvas = color,
        "bg_surface" => palette.bg_surface = color,
        "bg_elevated" => palette.bg_elevated = color,
        "border_default" => palette.border_default = color,
        "text_primary" => palette.text_primary = color,
        "text_secondary" => palette.text_secondary = color,
        "text_muted" => palette.text_muted = color,
        "accent_primary" => palette.accent_primary = color,
        "accent_secondary" => palette.accent_secondary = color,
        "status_safe" => palette.status_safe = color,
        "status_warn" => palette.status_warn = color,
        "status_danger" => palette.status_danger = color,
        "series_1" => palette.series_1 = color,
        "series_2" => palette.series_2 = color,
        "series_3" => palette.series_3 = color,
        "series_4" => palette.series_4 = color,
        "series_5" => palette.series_5 = color,
        "series_6" => palette.series_6 = color,
        "series_7" => palette.series_7 = color,
        "series_8" => palette.series_8 = color,
        _ => return false,
    }
    true
}

/// Returns the human-readable series label for slot `0..8` under `ns`.
#[must_use]
pub const fn series_slot_label(index: usize, ns: SeriesNamespace) -> &'static str {
    const GENERIC: [&str; 8] = [
        "Series 1", "Series 2", "Series 3", "Series 4", "Series 5", "Series 6", "Series 7",
        "Series 8",
    ];
    const MARKET: [&str; 8] = [
        "Price", "VWAP", "Bull", "SPY", "Shadow", "Volume", "Bear", "Signal",
    ];
    const TELEMETRY: [&str; 8] = [
        "CPU", "RAM", "GPU", "Net Down", "Net Up", "Disk", "Temp", "Pinned",
    ];
    let table = match ns {
        SeriesNamespace::None => &GENERIC,
        SeriesNamespace::Market => &MARKET,
        SeriesNamespace::Telemetry => &TELEMETRY,
    };
    if index < table.len() {
        table[index]
    } else {
        "Series"
    }
}

pub(crate) const fn glass_label(glass: GlassIntensity) -> &'static str {
    match glass {
        GlassIntensity::Liquid => "Liquid",
        GlassIntensity::Subtle => "Subtle",
        GlassIntensity::Crisp => "Crisp",
    }
}

pub(crate) const fn glow_label(glow: AmbientGlowLevel) -> &'static str {
    match glow {
        AmbientGlowLevel::Off => "Off",
        AmbientGlowLevel::Subtle => "Subtle",
        AmbientGlowLevel::Vivid => "Vivid",
    }
}

pub(crate) const fn corners_label(corners: CornerStyle) -> &'static str {
    match corners {
        CornerStyle::Sharp => "Sharp",
        CornerStyle::Modern => "Modern",
        CornerStyle::Soft => "Soft",
    }
}

pub(crate) const fn density_label(density: Density) -> &'static str {
    match density {
        Density::Comfortable => "Comfortable",
        Density::Compact => "Compact",
    }
}

pub(crate) const fn kind_attr(kind: ThemeKind) -> &'static str {
    match kind {
        ThemeKind::Dark => "dark",
        ThemeKind::Light => "light",
    }
}

pub(crate) const fn glass_attr(glass: GlassIntensity) -> &'static str {
    match glass {
        GlassIntensity::Liquid => "liquid",
        GlassIntensity::Subtle => "subtle",
        GlassIntensity::Crisp => "crisp",
    }
}

pub(crate) const fn glow_attr(glow: AmbientGlowLevel) -> &'static str {
    match glow {
        AmbientGlowLevel::Off => "off",
        AmbientGlowLevel::Subtle => "subtle",
        AmbientGlowLevel::Vivid => "vivid",
    }
}

pub(crate) const fn corners_attr(corners: CornerStyle) -> &'static str {
    match corners {
        CornerStyle::Sharp => "sharp",
        CornerStyle::Modern => "modern",
        CornerStyle::Soft => "soft",
    }
}
