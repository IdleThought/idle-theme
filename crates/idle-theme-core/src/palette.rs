//! Canonical 20-slot palette and theme definition models.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::color::HexColor;
use crate::config::ThemeKind;
#[cfg(feature = "json")]
use crate::error::ThemeError;
use crate::registry::ThemeId;

/// 20-slot semantic color palette shared across all 4 `Idle*` apps.
///
/// Series slots serialize canonically as `series_1`..`series_8` while accepting
/// both market (`series_price`..`series_signal`) and telemetry (`series_cpu`..`series_pinned`)
/// legacy JSON keys via `#[serde(alias = ...)]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ThemePalette {
    /// Plane 0 application backdrop.
    pub bg_canvas: HexColor,
    /// Plane 1 solid card/panel surface.
    pub bg_surface: HexColor,
    /// Elevated tile, modal, and popover surface.
    pub bg_elevated: HexColor,
    /// Default hairline border color.
    pub border_default: HexColor,
    /// Primary heading, body, and key-value foreground color.
    pub text_primary: HexColor,
    /// Secondary label and metadata foreground color.
    pub text_secondary: HexColor,
    /// Muted caption, timestamp, and hint foreground color.
    pub text_muted: HexColor,
    /// Primary interactive accent color.
    pub accent_primary: HexColor,
    /// Secondary accent and ambient glow pair color.
    pub accent_secondary: HexColor,
    /// Healthy / connected / pass semantic status color.
    pub status_safe: HexColor,
    /// Warning / degraded / pending semantic status color.
    pub status_warn: HexColor,
    /// Error / halted / destructive semantic status color.
    pub status_danger: HexColor,
    /// Data-visualization series 1 (`series_price`, `series_cpu`).
    #[serde(alias = "series_price", alias = "series_cpu")]
    pub series_1: HexColor,
    /// Data-visualization series 2 (`series_vwap`, `series_ram`).
    #[serde(alias = "series_vwap", alias = "series_ram")]
    pub series_2: HexColor,
    /// Data-visualization series 3 (`series_bull`, `series_gpu`).
    #[serde(alias = "series_bull", alias = "series_gpu")]
    pub series_3: HexColor,
    /// Data-visualization series 4 (`series_spy`, `series_net_down`).
    #[serde(alias = "series_spy", alias = "series_net_down")]
    pub series_4: HexColor,
    /// Data-visualization series 5 (`series_shadow`, `series_net_up`).
    #[serde(alias = "series_shadow", alias = "series_net_up")]
    pub series_5: HexColor,
    /// Data-visualization series 6 (`series_volume`, `series_disk`).
    #[serde(alias = "series_volume", alias = "series_disk")]
    pub series_6: HexColor,
    /// Data-visualization series 7 (`series_bear`, `series_temp`).
    #[serde(alias = "series_bear", alias = "series_temp")]
    pub series_7: HexColor,
    /// Data-visualization series 8 (`series_signal`, `series_pinned`).
    #[serde(alias = "series_signal", alias = "series_pinned")]
    pub series_8: HexColor,
}

impl ThemePalette {
    /// Returns the 8 data-visualization series colors in canonical slot order.
    #[must_use]
    pub const fn series(&self) -> [HexColor; 8] {
        [
            self.series_1,
            self.series_2,
            self.series_3,
            self.series_4,
            self.series_5,
            self.series_6,
            self.series_7,
            self.series_8,
        ]
    }

    /// Replaces the 8 data-visualization series colors in canonical slot order.
    pub const fn set_series(&mut self, series: [HexColor; 8]) {
        self.series_1 = series[0];
        self.series_2 = series[1];
        self.series_3 = series[2];
        self.series_4 = series[3];
        self.series_5 = series[4];
        self.series_6 = series[5];
        self.series_7 = series[6];
        self.series_8 = series[7];
    }

    /// Returns all 20 canonical slot names paired with their colors.
    #[must_use]
    pub const fn slots(&self) -> [(&'static str, HexColor); 20] {
        [
            ("bg_canvas", self.bg_canvas),
            ("bg_surface", self.bg_surface),
            ("bg_elevated", self.bg_elevated),
            ("border_default", self.border_default),
            ("text_primary", self.text_primary),
            ("text_secondary", self.text_secondary),
            ("text_muted", self.text_muted),
            ("accent_primary", self.accent_primary),
            ("accent_secondary", self.accent_secondary),
            ("status_safe", self.status_safe),
            ("status_warn", self.status_warn),
            ("status_danger", self.status_danger),
            ("series_1", self.series_1),
            ("series_2", self.series_2),
            ("series_3", self.series_3),
            ("series_4", self.series_4),
            ("series_5", self.series_5),
            ("series_6", self.series_6),
            ("series_7", self.series_7),
            ("series_8", self.series_8),
        ]
    }
}

/// Complete theme metadata and 20-slot palette definition.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ThemeDefinition {
    /// Validated theme identifier.
    pub id: ThemeId,
    /// Human-readable display name.
    pub name: Cow<'static, str>,
    /// Polarity (`dark` or `light`); also accepts `"polarity"` in JSON.
    #[serde(alias = "polarity")]
    pub kind: ThemeKind,
    /// 20-slot color palette.
    pub palette: ThemePalette,
    /// `true` for locked built-in themes; also accepts legacy `"builtin"` key in JSON.
    #[serde(default, alias = "builtin")]
    pub is_builtin: bool,
}

impl ThemeDefinition {
    /// Parses a `ThemeDefinition` from a JSON string (`json` feature).
    #[cfg(feature = "json")]
    pub fn from_json_str(json: &str) -> Result<Self, ThemeError> {
        let def: Self = serde_json::from_str(json)?;
        Ok(def)
    }

    /// Serializes this `ThemeDefinition` as pretty-printed JSON (`json` feature).
    #[cfg(feature = "json")]
    pub fn to_json_pretty(&self) -> Result<String, ThemeError> {
        let out = serde_json::to_string_pretty(self)?;
        Ok(out)
    }
}
