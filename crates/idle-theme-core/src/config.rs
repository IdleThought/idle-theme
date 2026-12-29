//! Theme configuration enums, vibe tweaks, app defaults, and legacy config decoding.

use serde::{Deserialize, Serialize};

use crate::color::HexColor;
use crate::registry::{DEFAULT_DARK_THEME_ID, DEFAULT_LIGHT_THEME_ID, resolve_theme_alias};
use crate::swatches::AccentSwatchId;

/// Minimum supported UI font scale percentage.
pub const FONT_SCALE_MIN_PCT: u16 = 85;
/// Maximum supported UI font scale percentage.
pub const FONT_SCALE_MAX_PCT: u16 = 135;
/// Default UI font scale percentage.
pub const FONT_SCALE_DEFAULT_PCT: u16 = 100;

/// Theme polarity (`dark` or `light`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeKind {
    /// Dark backdrop with light text.
    #[default]
    Dark,
    /// Light backdrop with dark text.
    Light,
}

/// Alias matching `ThemePolarity` terminology.
pub type ThemePolarity = ThemeKind;

impl ThemeKind {
    /// Returns `"dark"` or `"light"`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }
}

/// User-selected appearance mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppearanceMode {
    #[default]
    Dark,
    Light,
    #[serde(alias = "system")]
    FollowWindows,
}

/// Surface material and blur intensity tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GlassIntensity {
    Liquid,
    Subtle,
    #[default]
    Crisp,
}

/// Ambient radial glow strength behind Plane 0 canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AmbientGlowLevel {
    #[default]
    Off,
    Subtle,
    Vivid,
}

/// Corner radius style preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CornerStyle {
    Sharp,
    #[default]
    Modern,
    Soft,
}

/// Spatial layout density preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    #[default]
    Comfortable,
    Compact,
}

/// Data-visualization line stroke thickness preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineStrokeStyle {
    /// `1.5px` stroke width.
    #[default]
    Crisp,
    /// `2.5px` stroke width.
    Bold,
}

impl LineStrokeStyle {
    /// Returns the stroke width in logical pixels.
    #[must_use]
    pub const fn stroke_width_px(self) -> f32 {
        match self {
            Self::Crisp => 1.5,
            Self::Bold => 2.5,
        }
    }
}

/// Data-visualization area fill opacity preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AreaFillOpacity {
    /// `0%` (line only).
    Off,
    /// `16%` fill opacity.
    #[default]
    Subtle,
    /// `28%` fill opacity.
    Vibrant,
}

impl AreaFillOpacity {
    /// Returns the opacity percentage (`0`, `16`, or `28`).
    #[must_use]
    pub const fn opacity_pct(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::Subtle => 16,
            Self::Vibrant => 28,
        }
    }
}

/// Multi-series chart palette mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChartColorMode {
    /// Use the theme's 8 distinct series slots.
    #[default]
    MultiColor,
    /// Derive an 8-step ramp from the effective primary accent and text tones.
    Monochrome,
}

const fn default_font_scale() -> u16 {
    FONT_SCALE_DEFAULT_PCT
}

/// Fine-grained visual and chart tweaks applied on top of a base theme palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct VibeTweaks {
    /// Forces `bg_canvas` to `#000000` on dark themes.
    pub oled_pure_black: bool,
    /// Optional arbitrary accent color override (takes precedence over swatch ID).
    pub accent_override: Option<HexColor>,
    /// Multi-color or monochrome chart series mode.
    pub chart_color_mode: ChartColorMode,
    /// Chart line stroke thickness.
    pub line_stroke: LineStrokeStyle,
    /// Chart area fill opacity.
    pub area_fill: AreaFillOpacity,
    /// Root UI font scaling percentage (`85..=135`).
    #[serde(default = "default_font_scale")]
    pub ui_font_scale_pct: u16,
}

impl Default for VibeTweaks {
    fn default() -> Self {
        Self {
            oled_pure_black: false,
            accent_override: None,
            chart_color_mode: ChartColorMode::MultiColor,
            line_stroke: LineStrokeStyle::Crisp,
            area_fill: AreaFillOpacity::Subtle,
            ui_font_scale_pct: FONT_SCALE_DEFAULT_PCT,
        }
    }
}

impl VibeTweaks {
    /// Clamps a font scale percentage into `85..=135`.
    #[must_use]
    pub const fn clamp_font_scale(pct: u16) -> u16 {
        if pct < FONT_SCALE_MIN_PCT {
            FONT_SCALE_MIN_PCT
        } else if pct > FONT_SCALE_MAX_PCT {
            FONT_SCALE_MAX_PCT
        } else {
            pct
        }
    }
    /// Returns `ui_font_scale_pct` clamped into `85..=135`.
    #[must_use]
    pub const fn effective_font_scale_pct(&self) -> u16 {
        Self::clamp_font_scale(self.ui_font_scale_pct)
    }
    /// Sets `ui_font_scale_pct` clamped into `85..=135`.
    pub const fn set_font_scale_pct(&mut self, pct: u16) {
        self.ui_font_scale_pct = Self::clamp_font_scale(pct);
    }
}

/// Per-application default appearance settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AppThemeDefaults {
    /// Default glass material tier.
    pub glass: GlassIntensity,
    /// Default ambient glow level.
    pub glow: AmbientGlowLevel,
    /// Default corner style preset.
    pub corners: CornerStyle,
    /// Default spatial density preset.
    pub density: Density,
    /// Enables the dual-profile theme switcher (`Standard` vs `KIT (31d)`).
    pub supports_dual_profile: bool,
    /// Optional initial accent swatch ID applied on fresh config creation.
    pub default_accent_swatch_id: Option<AccentSwatchId>,
}

/// Canonical app-agnostic default appearance profile.
pub const DEFAULT_APP_THEME_DEFAULTS: AppThemeDefaults = AppThemeDefaults {
    glass: GlassIntensity::Crisp,
    glow: AmbientGlowLevel::Off,
    corners: CornerStyle::Modern,
    density: Density::Comfortable,
    supports_dual_profile: false,
    default_accent_swatch_id: None,
};
/// Default profile for `idle-market`.
pub const IDLE_MARKET_DEFAULTS: AppThemeDefaults = AppThemeDefaults {
    glass: GlassIntensity::Liquid,
    glow: AmbientGlowLevel::Subtle,
    corners: CornerStyle::Modern,
    density: Density::Comfortable,
    supports_dual_profile: true,
    default_accent_swatch_id: None,
};
/// Default profile for `idle-resource`.
pub const IDLE_RESOURCE_DEFAULTS: AppThemeDefaults = DEFAULT_APP_THEME_DEFAULTS;
/// Default profile for `idle-sync`.
pub const IDLE_SYNC_DEFAULTS: AppThemeDefaults = AppThemeDefaults {
    glass: GlassIntensity::Crisp,
    glow: AmbientGlowLevel::Subtle,
    corners: CornerStyle::Modern,
    density: Density::Comfortable,
    supports_dual_profile: false,
    default_accent_swatch_id: None,
};
/// Default profile for `idle-sim-craft` (starts on `cyan-pulse` sky-blue accent).
pub const IDLE_SIM_CRAFT_DEFAULTS: AppThemeDefaults = AppThemeDefaults {
    glass: GlassIntensity::Crisp,
    glow: AmbientGlowLevel::Off,
    corners: CornerStyle::Modern,
    density: Density::Comfortable,
    supports_dual_profile: false,
    default_accent_swatch_id: Some(AccentSwatchId::CyanPulse),
};
/// Default profile for `idle-orchestration`.
pub const IDLE_ORCHESTRATION_DEFAULTS: AppThemeDefaults = AppThemeDefaults {
    glass: GlassIntensity::Crisp,
    glow: AmbientGlowLevel::Subtle,
    corners: CornerStyle::Modern,
    density: Density::Comfortable,
    supports_dual_profile: false,
    default_accent_swatch_id: None,
};

impl Default for AppThemeDefaults {
    fn default() -> Self {
        DEFAULT_APP_THEME_DEFAULTS
    }
}

fn default_dark_theme_id() -> String {
    DEFAULT_DARK_THEME_ID.to_string()
}

fn default_light_theme_id() -> String {
    DEFAULT_LIGHT_THEME_ID.to_string()
}

/// Canonical persisted theme configuration shared across all `Idle*` apps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThemeConfig {
    /// Selected dark, light, or follow-OS mode.
    pub appearance: AppearanceMode,
    /// Active theme ID when resolved polarity is dark.
    #[serde(default = "default_dark_theme_id")]
    pub active_dark_theme_id: String,
    /// Active theme ID when resolved polarity is light.
    #[serde(default = "default_light_theme_id")]
    pub active_light_theme_id: String,
    /// Optional polarity-aware accent swatch ID (including `mint-frost` and `lime-spark`).
    pub accent_swatch_id: Option<String>,
    /// Material blur tier.
    pub glass: GlassIntensity,
    /// Ambient glow level.
    pub glow: AmbientGlowLevel,
    /// Corner radius preset.
    pub corners: CornerStyle,
    /// Spatial layout density preset.
    pub density: Density,
    /// Fine-grained visual and chart tweaks.
    pub vibe: VibeTweaks,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self::default_for(DEFAULT_APP_THEME_DEFAULTS)
    }
}

impl ThemeConfig {
    /// Builds a default `ThemeConfig` initialized with `defaults`.
    #[must_use]
    pub fn default_for(defaults: AppThemeDefaults) -> Self {
        Self {
            appearance: AppearanceMode::Dark,
            active_dark_theme_id: default_dark_theme_id(),
            active_light_theme_id: default_light_theme_id(),
            accent_swatch_id: defaults
                .default_accent_swatch_id
                .map(|id| id.as_str().to_string()),
            glass: defaults.glass,
            glow: defaults.glow,
            corners: defaults.corners,
            density: defaults.density,
            vibe: VibeTweaks::default(),
        }
    }

    /// Upgrades a legacy flat `"dark"` / `"light"` (or alias theme ID) into a canonical config.
    #[must_use]
    pub fn from_legacy_mode(mode: &str, defaults: AppThemeDefaults) -> Self {
        let mut config = Self::default_for(defaults);
        let normalized = mode.trim().to_ascii_lowercase();
        match normalized.as_str() {
            "light" => {
                config.appearance = AppearanceMode::Light;
                config.active_light_theme_id = resolve_theme_alias("light").to_string();
            }
            "follow_windows" | "follow-windows" | "system" => {
                config.appearance = AppearanceMode::FollowWindows;
            }
            _ => {
                config.appearance = AppearanceMode::Dark;
                config.active_dark_theme_id = resolve_theme_alias("dark").to_string();
            }
        }
        config
    }

    /// Returns the configured theme ID for the requested polarity.
    #[must_use]
    pub fn active_theme_id_for_kind(&self, kind: ThemeKind) -> &str {
        match kind {
            ThemeKind::Dark => self.active_dark_theme_id.as_str(),
            ThemeKind::Light => self.active_light_theme_id.as_str(),
        }
    }

    /// Resets this config to `defaults`.
    pub fn reset_to_defaults(&mut self, defaults: AppThemeDefaults) {
        *self = Self::default_for(defaults);
    }
}

/// Backward-compatible serde union accepting either a legacy flat string (`"dark"`/`"light"`)
/// or a full canonical `ThemeConfig` object (used by `idle-sim-craft`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum LegacyOrCanonicalTheme {
    /// Legacy string mode (`"dark"` or `"light"`).
    Legacy(String),
    /// Canonical nested `ThemeConfig` object.
    Canonical(Box<ThemeConfig>),
}

impl LegacyOrCanonicalTheme {
    /// Converts into a canonical `ThemeConfig`, applying `defaults` when upgrading legacy strings.
    #[must_use]
    pub fn into_theme_config(self, defaults: AppThemeDefaults) -> ThemeConfig {
        match self {
            Self::Legacy(mode) => ThemeConfig::from_legacy_mode(&mode, defaults),
            Self::Canonical(cfg) => *cfg,
        }
    }
}
