//! Runtime theme resolution, vibe/swatch propagation, and zero-alloc pixel accessors.

use crate::color::{HexColor, Rgb8, Rgba8};
use crate::config::{
    AmbientGlowLevel, AppThemeDefaults, AppearanceMode, ChartColorMode, CornerStyle, Density,
    GlassIntensity, ThemeConfig, ThemeKind, VibeTweaks,
};
use crate::palette::ThemePalette;
use crate::registry::{ThemeRegistry, resolve_theme_alias};
use crate::swatches::{AccentSwatchId, resolve_swatch_id};
use crate::wcag::{
    AccentContrastMeter, WcagReport, accent_ink_for_color, evaluate_accent_meter,
    evaluate_palette_wcag,
};

/// Contrast-selected foreground inks for solid semantic status fills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StatusInks {
    /// Foreground ink for `status_safe` fills.
    pub safe: HexColor,
    /// Foreground ink for `status_warn` fills.
    pub warn: HexColor,
    /// Foreground ink for `status_danger` fills.
    pub danger: HexColor,
}

/// Fully resolved, compact (`<= 256` bytes) runtime theme snapshot.
///
/// All hot-path RGB/RGBA/BGRA pixel accessors are zero-allocation `Copy` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedTheme {
    /// Polarity resolved from `AppearanceMode` and `os_prefers_dark`.
    pub kind: ThemeKind,
    /// Original un-tweaked palette from the selected theme.
    pub base_palette: ThemePalette,
    /// Effective palette with `oled_pure_black`, swatch/override accent, and chart mode applied.
    pub effective_palette: ThemePalette,
    /// Active material blur intensity.
    pub glass: GlassIntensity,
    /// Active ambient glow intensity.
    pub glow: AmbientGlowLevel,
    /// Active corner radius preset.
    pub corners: CornerStyle,
    /// Active layout density preset.
    pub density: Density,
    /// Active vibe tweaks (with clamped `ui_font_scale_pct`).
    pub vibe: VibeTweaks,
    /// Resolved polarity-aware accent swatch, if active.
    pub accent_swatch: Option<AccentSwatchId>,
    /// Effective UI font scale percentage (`85..=135`).
    pub font_scale_pct: u16,
    id_buf: [u8; 64],
    id_len: u8,
}

impl ResolvedTheme {
    /// Returns the resolved theme identifier string without allocation.
    #[must_use]
    pub fn theme_id(&self) -> &str {
        let len = (self.id_len as usize).min(self.id_buf.len());
        core::str::from_utf8(&self.id_buf[..len]).unwrap_or("idle-midnight")
    }

    /// Returns the effective palette after applying vibe tweaks and accent overrides.
    #[must_use]
    pub const fn effective_palette(&self) -> &ThemePalette {
        &self.effective_palette
    }

    /// Returns the original base palette before vibe tweaks or accent overrides.
    #[must_use]
    pub const fn base_palette(&self) -> &ThemePalette {
        &self.base_palette
    }

    /// Returns the effective canvas color as `Rgb8`.
    #[must_use]
    pub const fn canvas_rgb(&self) -> Rgb8 {
        self.effective_palette.bg_canvas.as_rgb()
    }

    /// Returns the effective canvas color as `[r, g, b]`.
    #[must_use]
    pub const fn canvas_rgb_array(&self) -> [u8; 3] {
        self.effective_palette.bg_canvas.as_rgb_array()
    }

    /// Returns the opaque effective canvas color as `[r, g, b, 255]`.
    #[must_use]
    pub const fn canvas_rgba(&self) -> [u8; 4] {
        self.effective_palette.bg_canvas.as_rgba_array(255)
    }

    /// Returns the opaque effective canvas color as `Rgba8`.
    #[must_use]
    pub const fn canvas_rgba8(&self) -> Rgba8 {
        self.effective_palette.bg_canvas.as_rgba(255)
    }

    /// Returns the opaque effective canvas color as `(r, g, b, 255)`.
    #[must_use]
    pub const fn canvas_rgba_tuple(&self) -> (u8, u8, u8, u8) {
        self.effective_palette.bg_canvas.as_rgba_tuple(255)
    }

    /// Returns the auto-selected ink for solid `accent_primary` fills.
    #[must_use]
    pub fn accent_ink(&self) -> HexColor {
        accent_ink_for_color(self.effective_palette.accent_primary.as_rgb())
    }

    /// Returns auto-selected inks for solid safe, warn, and danger fills.
    #[must_use]
    pub fn status_inks(&self) -> StatusInks {
        StatusInks {
            safe: accent_ink_for_color(self.effective_palette.status_safe.as_rgb()),
            warn: accent_ink_for_color(self.effective_palette.status_warn.as_rgb()),
            danger: accent_ink_for_color(self.effective_palette.status_danger.as_rgb()),
        }
    }

    /// Computes the live 2-part accent contrast meter for the effective palette.
    #[must_use]
    pub fn accent_contrast_meter(&self) -> AccentContrastMeter {
        evaluate_accent_meter(
            self.effective_palette.accent_primary.as_rgb(),
            self.effective_palette.bg_surface.as_rgb(),
        )
    }

    /// Computes the full 13-pair WCAG 2.1 report for the effective palette.
    #[must_use]
    pub fn wcag_report(&self) -> WcagReport {
        evaluate_palette_wcag(&self.effective_palette)
    }
}

/// Applies `oled_pure_black`, polarity-aware accent swatch, `accent_override`, and
/// `ChartColorMode::Monochrome` directly into a `Copy` `ThemePalette`.
#[must_use]
pub const fn apply_vibe_tweaks(
    base: ThemePalette,
    kind: ThemeKind,
    swatch: Option<AccentSwatchId>,
    vibe: VibeTweaks,
) -> ThemePalette {
    let mut palette = base;

    if vibe.oled_pure_black && matches!(kind, ThemeKind::Dark) {
        palette.bg_canvas = HexColor::BLACK;
    }

    if let Some(override_hex) = vibe.accent_override {
        palette.accent_primary = override_hex;
    } else if let Some(swatch_id) = swatch {
        palette.accent_primary = swatch_id.swatch().color_for_kind(kind);
    }

    if matches!(vibe.chart_color_mode, ChartColorMode::Monochrome) {
        let a = palette.accent_primary.as_rgb();
        let tp = palette.text_primary.as_rgb();
        let ts = palette.text_secondary.as_rgb();
        let tm = palette.text_muted.as_rgb();
        palette.set_series([
            palette.accent_primary,
            a.blend(tp, 72).to_hex(),
            a.blend(ts, 62).to_hex(),
            tp.to_hex(),
            a.blend(tm, 48).to_hex(),
            ts.to_hex(),
            a.blend(palette.bg_surface.as_rgb(), 68).to_hex(),
            tm.to_hex(),
        ]);
    }

    palette
}

/// Resolves a `ThemeConfig` against `registry`, `defaults`, and OS dark-mode state.
#[must_use]
pub fn resolve_theme(
    config: &ThemeConfig,
    registry: &ThemeRegistry,
    _defaults: AppThemeDefaults,
    os_prefers_dark: bool,
) -> ResolvedTheme {
    let kind = match config.appearance {
        AppearanceMode::Dark => ThemeKind::Dark,
        AppearanceMode::Light => ThemeKind::Light,
        AppearanceMode::FollowWindows => {
            if os_prefers_dark {
                ThemeKind::Dark
            } else {
                ThemeKind::Light
            }
        }
    };

    let requested_id = config.active_theme_id_for_kind(kind);
    let definition = registry.get_by_kind_or_default(requested_id, kind);

    let accent_swatch = config
        .accent_swatch_id
        .as_deref()
        .and_then(resolve_swatch_id);

    let mut vibe = config.vibe;
    let font_scale_pct = vibe.effective_font_scale_pct();
    vibe.ui_font_scale_pct = font_scale_pct;

    let base_palette = definition.palette;
    let effective_palette = apply_vibe_tweaks(base_palette, kind, accent_swatch, vibe);

    let id_bytes = definition.id.as_str().as_bytes();
    let id_len = id_bytes.len().min(64);
    let mut id_buf = [0u8; 64];
    id_buf[..id_len].copy_from_slice(&id_bytes[..id_len]);

    ResolvedTheme {
        kind,
        base_palette,
        effective_palette,
        glass: config.glass,
        glow: config.glow,
        corners: config.corners,
        density: config.density,
        vibe,
        accent_swatch,
        font_scale_pct,
        id_buf,
        id_len: id_len as u8,
    }
}

/// Ensures dual-profile apps (`idle-market`) do not assign the exact same theme ID to both
/// `Standard` and `KIT (31d)` profiles. Returns `true` if `kit_id` was adjusted.
pub fn enforce_distinct_profile_themes(
    standard_id: &str,
    kit_id: &mut String,
    kind: ThemeKind,
) -> bool {
    let std_resolved = resolve_theme_alias(standard_id);
    let kit_resolved = resolve_theme_alias(kit_id);
    if std_resolved != kit_resolved {
        return false;
    }

    let (preferred, fallback) = match kind {
        ThemeKind::Dark => ("kit-violet-dark", "idle-midnight"),
        ThemeKind::Light => ("kit-violet-light", "idle-daylight"),
    };
    let next = if std_resolved == preferred {
        fallback
    } else {
        preferred
    };
    kit_id.clear();
    kit_id.push_str(next);
    true
}
