//! WCAG 2.1 relative luminance, contrast ratio, and theme reporting.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::color::{HexColor, Rgb8};
use crate::palette::{ThemeDefinition, ThemePalette};

/// WCAG 2.1 sRGB linearization threshold.
pub const WCAG_LINEAR_THRESHOLD: f64 = 0.04045;

/// WCAG 2.1 contrast classification ordered from lowest to highest level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WcagGrade {
    /// Below `3.0:1`.
    Fail,
    /// `3.0:1 <= ratio < 4.5:1` (large text / UI components).
    AaLarge,
    /// `4.5:1 <= ratio < 7.0:1` (normal text AA).
    Aa,
    /// `>= 7.0:1` (enhanced AAA).
    Aaa,
}

/// Alias matching `WcagLevel` terminology.
pub type WcagLevel = WcagGrade;

impl WcagGrade {
    /// Classifies a contrast ratio using WCAG 2.1 thresholds.
    #[must_use]
    pub fn from_ratio(ratio: f64) -> Self {
        if ratio >= 7.0 {
            Self::Aaa
        } else if ratio >= 4.5 {
            Self::Aa
        } else if ratio >= 3.0 {
            Self::AaLarge
        } else {
            Self::Fail
        }
    }

    /// Returns `true` when the grade meets WCAG AA large-text (`>= 3.0:1`).
    #[must_use]
    pub const fn passes_aa_large(self) -> bool {
        matches!(self, Self::AaLarge | Self::Aa | Self::Aaa)
    }

    /// Returns `true` when the grade meets WCAG AA normal-text (`>= 4.5:1`).
    #[must_use]
    pub const fn passes_aa(self) -> bool {
        matches!(self, Self::Aa | Self::Aaa)
    }

    /// Returns `true` when the grade meets WCAG AAA (`>= 7.0:1`).
    #[must_use]
    pub const fn passes_aaa(self) -> bool {
        matches!(self, Self::Aaa)
    }

    /// Returns the short uppercase badge label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fail => "FAIL",
            Self::AaLarge => "AA-LG",
            Self::Aa => "AA",
            Self::Aaa => "AAA",
        }
    }
}

/// Computes the WCAG 2.1 linearized channel value for an 8-bit sRGB component.
fn linearize_channel(channel: u8) -> f64 {
    let s = f64::from(channel) / 255.0;
    if s <= WCAG_LINEAR_THRESHOLD {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

/// Computes the WCAG 2.1 relative luminance (`0.0..=1.0`) of an `Rgb8`.
#[must_use]
pub fn relative_luminance(color: Rgb8) -> f64 {
    0.2126 * linearize_channel(color.r)
        + 0.7152 * linearize_channel(color.g)
        + 0.0722 * linearize_channel(color.b)
}

/// Computes the WCAG 2.1 contrast ratio (`1.0..=21.0`) between two colors.
#[must_use]
pub fn contrast_ratio(a: Rgb8, b: Rgb8) -> f64 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (lighter, darker) = if la >= lb { (la, lb) } else { (lb, la) };
    (lighter + 0.05) / (darker + 0.05)
}

/// Rounds a floating-point value to 2 decimal places.
#[must_use]
pub fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Picks the higher-contrast foreground ink (`#120d24` or `#ffffff`) for a solid fill color.
#[must_use]
pub fn accent_ink_for_color(bg: Rgb8) -> HexColor {
    let dark_ratio = contrast_ratio(bg, HexColor::DARK_INK.as_rgb());
    let light_ratio = contrast_ratio(bg, HexColor::WHITE.as_rgb());
    if dark_ratio >= light_ratio {
        HexColor::DARK_INK
    } else {
        HexColor::WHITE
    }
}

/// A labeled contrast measurement pair.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContrastPair {
    /// Human-readable description of the foreground/background pair.
    pub label: Cow<'static, str>,
    /// Computed WCAG 2.1 contrast ratio (`1.0..=21.0`).
    pub ratio: f64,
    /// Computed WCAG grade for `ratio`.
    pub grade: WcagGrade,
}

impl ContrastPair {
    /// Builds a `ContrastPair` from a static label and computed ratio.
    #[must_use]
    pub fn new(label: &'static str, ratio: f64) -> Self {
        Self {
            label: Cow::Borrowed(label),
            ratio,
            grade: WcagGrade::from_ratio(ratio),
        }
    }

    /// Returns `ratio` rounded to 2 decimal places.
    #[must_use]
    pub fn rounded_ratio(&self) -> f64 {
        round2(self.ratio)
    }
}

/// Two-part accent contrast readout used by theme settings panels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccentContrastMeter {
    /// Contrast of the accent color rendered as text/UI on `bg_surface`.
    pub on_surface: ContrastPair,
    /// Contrast of the recommended ink rendered on a solid accent fill.
    pub ink_on_accent: ContrastPair,
    /// Recommended foreground ink (`#120d24` or `#ffffff`) for the accent fill.
    pub recommended_ink: HexColor,
}

impl AccentContrastMeter {
    /// Returns `true` when both pairs meet WCAG AA (`>= 4.5:1`).
    #[must_use]
    pub const fn passes_aa(&self) -> bool {
        self.on_surface.grade.passes_aa() && self.ink_on_accent.grade.passes_aa()
    }

    /// Returns `true` when both pairs meet WCAG AAA (`>= 7.0:1`).
    #[must_use]
    pub const fn passes_aaa(&self) -> bool {
        self.on_surface.grade.passes_aaa() && self.ink_on_accent.grade.passes_aaa()
    }

    /// Returns the lower of the two contrast ratios.
    #[must_use]
    pub fn min_ratio(&self) -> f64 {
        self.on_surface.ratio.min(self.ink_on_accent.ratio)
    }
}

/// Full 13-pair WCAG 2.1 contrast report for a theme palette.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WcagReport {
    /// `text_primary` on `bg_canvas`.
    pub text_primary_on_canvas: ContrastPair,
    /// `text_primary` on `bg_surface`.
    pub text_primary_on_surface: ContrastPair,
    /// `text_primary` on `bg_elevated`.
    pub text_primary_on_elevated: ContrastPair,
    /// `text_secondary` on `bg_surface`.
    pub text_secondary_on_surface: ContrastPair,
    /// `text_muted` on `bg_canvas`.
    pub text_muted_on_canvas: ContrastPair,
    /// `text_muted` on `bg_surface`.
    pub text_muted_on_surface: ContrastPair,
    /// `text_muted` on `bg_elevated`.
    pub text_muted_on_elevated: ContrastPair,
    /// `accent_primary` on `bg_surface`.
    pub accent_on_surface: ContrastPair,
    /// `accent_primary` on `bg_elevated`.
    pub accent_on_elevated: ContrastPair,
    /// Auto-selected ink on `accent_primary`.
    pub accent_ink_on_accent: ContrastPair,
    /// `status_safe` on `bg_surface`.
    pub status_safe_on_surface: ContrastPair,
    /// `status_warn` on `bg_surface`.
    pub status_warn_on_surface: ContrastPair,
    /// `status_danger` on `bg_surface`.
    pub status_danger_on_surface: ContrastPair,
}

/// Spec alias for `WcagReport`.
pub type ThemeContrastReport = WcagReport;

impl WcagReport {
    /// Returns all 13 evaluated contrast pairs in deterministic order.
    #[must_use]
    pub fn pairs(&self) -> [&ContrastPair; 13] {
        [
            &self.text_primary_on_canvas,
            &self.text_primary_on_surface,
            &self.text_primary_on_elevated,
            &self.text_secondary_on_surface,
            &self.text_muted_on_canvas,
            &self.text_muted_on_surface,
            &self.text_muted_on_elevated,
            &self.accent_on_surface,
            &self.accent_on_elevated,
            &self.accent_ink_on_accent,
            &self.status_safe_on_surface,
            &self.status_warn_on_surface,
            &self.status_danger_on_surface,
        ]
    }

    /// Returns the lowest contrast ratio across all 13 pairs.
    #[must_use]
    pub fn min_ratio(&self) -> f64 {
        self.pairs()
            .into_iter()
            .map(|p| p.ratio)
            .fold(f64::INFINITY, f64::min)
    }

    /// Returns the highest contrast ratio across all 13 pairs.
    #[must_use]
    pub fn max_ratio(&self) -> f64 {
        self.pairs()
            .into_iter()
            .map(|p| p.ratio)
            .fold(0.0_f64, f64::max)
    }

    /// Returns `true` if all 13 pairs meet WCAG AA (`>= 4.5:1`).
    #[must_use]
    pub fn all_pass_aa(&self) -> bool {
        self.pairs().into_iter().all(|p| p.grade.passes_aa())
    }

    /// Returns `true` if `text_primary` meets WCAG AAA (`>= 7.0:1`) on all 3 surfaces.
    #[must_use]
    pub const fn text_primary_passes_aaa(&self) -> bool {
        self.text_primary_on_canvas.grade.passes_aaa()
            && self.text_primary_on_surface.grade.passes_aaa()
            && self.text_primary_on_elevated.grade.passes_aaa()
    }

    /// Returns every contrast pair falling below WCAG AA (`< 4.5:1`).
    #[must_use]
    pub fn failing_aa_pairs(&self) -> Vec<&ContrastPair> {
        self.pairs()
            .into_iter()
            .filter(|p| !p.grade.passes_aa())
            .collect()
    }
}

/// Evaluates the 2-part accent contrast meter against a surface color.
#[must_use]
pub fn evaluate_accent_meter(accent: Rgb8, surface: Rgb8) -> AccentContrastMeter {
    let recommended_ink = accent_ink_for_color(accent);
    AccentContrastMeter {
        on_surface: ContrastPair::new("accent_on_surface", contrast_ratio(accent, surface)),
        ink_on_accent: ContrastPair::new(
            "accent_ink_on_accent",
            contrast_ratio(recommended_ink.as_rgb(), accent),
        ),
        recommended_ink,
    }
}

/// Evaluates the full 13-pair WCAG 2.1 report for a `ThemePalette`.
#[must_use]
pub fn evaluate_palette_wcag(palette: &ThemePalette) -> WcagReport {
    let canvas = palette.bg_canvas.as_rgb();
    let surface = palette.bg_surface.as_rgb();
    let elevated = palette.bg_elevated.as_rgb();
    let tp = palette.text_primary.as_rgb();
    let ts = palette.text_secondary.as_rgb();
    let tm = palette.text_muted.as_rgb();
    let accent = palette.accent_primary.as_rgb();
    let accent_ink = accent_ink_for_color(accent).as_rgb();

    WcagReport {
        text_primary_on_canvas: ContrastPair::new(
            "text_primary_on_canvas",
            contrast_ratio(tp, canvas),
        ),
        text_primary_on_surface: ContrastPair::new(
            "text_primary_on_surface",
            contrast_ratio(tp, surface),
        ),
        text_primary_on_elevated: ContrastPair::new(
            "text_primary_on_elevated",
            contrast_ratio(tp, elevated),
        ),
        text_secondary_on_surface: ContrastPair::new(
            "text_secondary_on_surface",
            contrast_ratio(ts, surface),
        ),
        text_muted_on_canvas: ContrastPair::new("text_muted_on_canvas", contrast_ratio(tm, canvas)),
        text_muted_on_surface: ContrastPair::new(
            "text_muted_on_surface",
            contrast_ratio(tm, surface),
        ),
        text_muted_on_elevated: ContrastPair::new(
            "text_muted_on_elevated",
            contrast_ratio(tm, elevated),
        ),
        accent_on_surface: ContrastPair::new("accent_on_surface", contrast_ratio(accent, surface)),
        accent_on_elevated: ContrastPair::new(
            "accent_on_elevated",
            contrast_ratio(accent, elevated),
        ),
        accent_ink_on_accent: ContrastPair::new(
            "accent_ink_on_accent",
            contrast_ratio(accent_ink, accent),
        ),
        status_safe_on_surface: ContrastPair::new(
            "status_safe_on_surface",
            contrast_ratio(palette.status_safe.as_rgb(), surface),
        ),
        status_warn_on_surface: ContrastPair::new(
            "status_warn_on_surface",
            contrast_ratio(palette.status_warn.as_rgb(), surface),
        ),
        status_danger_on_surface: ContrastPair::new(
            "status_danger_on_surface",
            contrast_ratio(palette.status_danger.as_rgb(), surface),
        ),
    }
}

/// Evaluates the full 13-pair WCAG 2.1 report for a `ThemeDefinition`.
#[must_use]
pub fn evaluate_theme_wcag(theme: &ThemeDefinition) -> WcagReport {
    evaluate_palette_wcag(&theme.palette)
}
