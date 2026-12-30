//! Core crate for the `idle-theme` design system.
//! Pure-Rust color math, canonical themes, accent swatches, config, and WCAG 2.1 engine.

#![forbid(unsafe_code)]

pub mod color;
pub mod config;
pub mod error;
pub mod palette;
pub mod palettes_dark;
pub mod palettes_light;
pub mod registry;
pub mod resolve;
pub mod swatches;
pub mod tooltip_config;
pub mod wcag;

pub use color::{HexColor, Rgb8, Rgba8};
pub use config::{
    AmbientGlowLevel, AppThemeDefaults, AppearanceMode, AreaFillOpacity, ChartColorMode,
    CornerStyle, DEFAULT_APP_THEME_DEFAULTS, Density, FONT_SCALE_DEFAULT_PCT, FONT_SCALE_MAX_PCT,
    FONT_SCALE_MIN_PCT, GlassIntensity, IDLE_MARKET_DEFAULTS, IDLE_ORCHESTRATION_DEFAULTS,
    IDLE_RESOURCE_DEFAULTS, IDLE_SIM_CRAFT_DEFAULTS, IDLE_SYNC_DEFAULTS, LegacyOrCanonicalTheme,
    LineStrokeStyle, ThemeConfig, ThemeKind, ThemePolarity, VibeTweaks,
};
pub use error::ThemeError;
pub use palette::{ThemeDefinition, ThemePalette};
pub use palettes_dark::DARK_THEMES;
pub use palettes_light::LIGHT_THEMES;
pub use registry::{
    BUILTIN_THEMES, DEFAULT_DARK_THEME_ID, DEFAULT_LIGHT_THEME_ID, ThemeId, ThemeRegistry,
    builtin_themes, find_builtin_theme, resolve_theme_alias, slugify_theme_id, validate_theme_id,
};
#[cfg(feature = "json")]
pub use registry::{load_config_json, save_config_json};
pub use resolve::{
    ResolvedTheme, StatusInks, apply_vibe_tweaks, enforce_distinct_profile_themes, resolve_theme,
};
pub use swatches::{
    AccentSwatch, AccentSwatchId, BUILTIN_SWATCHES, find_swatch, resolve_legacy_swatch,
    resolve_legacy_swatch_hex, resolve_swatch_id,
};
pub use tooltip_config::{
    DEFAULT_TOOLTIP_MAX_WIDTH_PX, DEFAULT_TOOLTIP_MULTILINE_MAX_WIDTH_PX, ItTooltipConfig,
    MAX_TOOLTIP_MAX_WIDTH_PX, MIN_TOOLTIP_MAX_WIDTH_PX,
};
pub use wcag::{
    AccentContrastMeter, ContrastPair, ThemeContrastReport, WCAG_LINEAR_THRESHOLD, WcagGrade,
    WcagLevel, WcagReport, accent_ink_for_color, contrast_ratio, evaluate_accent_meter,
    evaluate_palette_wcag, evaluate_theme_wcag, relative_luminance, round2,
};
