//! Pure-Rust deterministic runtime CSS variable emitter for `:root` and scoped previews.

use core::fmt::Write as _;

use idle_theme_core::{
    AmbientGlowLevel, CornerStyle, Density, GlassIntensity, ResolvedTheme, ThemeKind,
};

use crate::LEGACY_ALIAS_CSS;

/// Target CSS selector scope for emitted theme variables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ScopeTarget<'a> {
    /// Emits declarations on `:root`.
    #[default]
    Root,
    /// Emits declarations on `.it-preview-scope`.
    PreviewScope,
    /// Emits declarations on `:root, .it-preview-scope`.
    RootAndPreview,
    /// Emits declarations on a caller-provided CSS selector.
    Selector(&'a str),
}

impl ScopeTarget<'_> {
    /// Returns the CSS selector header for this scope target.
    #[must_use]
    pub const fn as_selector(&self) -> &str {
        match *self {
            Self::Root => ":root",
            Self::PreviewScope => ".it-preview-scope",
            Self::RootAndPreview => ":root, .it-preview-scope",
            Self::Selector(sel) => sel,
        }
    }

    const fn sets_root_font_size(self) -> bool {
        matches!(self, Self::Root | Self::RootAndPreview)
    }
}

/// Optional domain-specific chart series variable alias namespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SeriesNamespace {
    /// Emit only canonical `--it-series-1..8`.
    #[default]
    None,
    /// Also emit `idle-market` aliases (`--series-price..signal` + `-fill`).
    Market,
    /// Also emit `idle-resource` aliases (`--series-cpu..pinned` + `-fill`).
    Telemetry,
}

/// Options controlling [`emit_theme_css`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EmitOptions<'a> {
    /// CSS selector target (`:root`, `.it-preview-scope`, or custom selector).
    pub scope: ScopeTarget<'a>,
    /// Optional domain chart alias namespace.
    pub series_namespace: SeriesNamespace,
    /// Appends opt-in [`LEGACY_ALIAS_CSS`] (never includes `--status-cliff`).
    pub emit_legacy_aliases: bool,
    /// Emits active glass, glow, corner, and density variable overrides.
    pub emit_modifiers: bool,
}

impl Default for EmitOptions<'_> {
    fn default() -> Self {
        Self::root()
    }
}

impl<'a> EmitOptions<'a> {
    /// Targets `:root` with canonical `--it-*` tokens only.
    #[must_use]
    pub const fn root() -> Self {
        Self::new(ScopeTarget::Root, SeriesNamespace::None)
    }
    /// Targets `.it-preview-scope` for cross-polarity live previews.
    #[must_use]
    pub const fn preview_scope() -> Self {
        Self::new(ScopeTarget::PreviewScope, SeriesNamespace::None)
    }
    /// Targets `:root, .it-preview-scope`.
    #[must_use]
    pub const fn root_and_preview() -> Self {
        Self::new(ScopeTarget::RootAndPreview, SeriesNamespace::None)
    }
    /// Targets `:root` with `idle-market` `--series-*` aliases enabled.
    #[must_use]
    pub const fn root_market() -> Self {
        Self::new(ScopeTarget::Root, SeriesNamespace::Market)
    }
    /// Targets `:root` with `idle-resource` `--series-*` aliases enabled.
    #[must_use]
    pub const fn root_telemetry() -> Self {
        Self::new(ScopeTarget::Root, SeriesNamespace::Telemetry)
    }
    /// Targets a custom CSS selector.
    #[must_use]
    pub const fn for_selector(selector: &'a str) -> Self {
        Self::new(ScopeTarget::Selector(selector), SeriesNamespace::None)
    }
    const fn new(scope: ScopeTarget<'a>, series_namespace: SeriesNamespace) -> Self {
        Self {
            scope,
            series_namespace,
            emit_legacy_aliases: false,
            emit_modifiers: true,
        }
    }
}

/// Emits deterministic runtime CSS custom properties for `resolved` according to `opts`.
#[must_use]
pub fn emit_theme_css(resolved: &ResolvedTheme, opts: &EmitOptions<'_>) -> String {
    let mut out = String::with_capacity(2048);
    let selector = opts.scope.as_selector();
    let _ = writeln!(out, "{selector} {{");

    let scheme = match resolved.kind {
        ThemeKind::Dark => "dark",
        ThemeKind::Light => "light",
    };
    let _ = writeln!(out, "  color-scheme: {scheme};");

    write_palette_vars(&mut out, resolved);
    write_vibe_vars(&mut out, resolved, opts.scope.sets_root_font_size());

    if opts.emit_modifiers {
        write_glass_vars(&mut out, resolved.glass);
        write_glow_vars(&mut out, resolved.glow);
        write_corner_vars(&mut out, resolved.corners);
        write_density_vars(&mut out, resolved.density);
    }

    write_series_namespace(&mut out, opts.series_namespace);
    out.push_str("}\n");

    if opts.emit_legacy_aliases {
        out.push('\n');
        out.push_str(LEGACY_ALIAS_CSS);
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }

    out
}

/// Convenience helper emitting scoped CSS variables onto `selector`.
#[must_use]
pub fn emit_scoped_theme_css(resolved: &ResolvedTheme, selector: &str) -> String {
    emit_theme_css(resolved, &EmitOptions::for_selector(selector))
}

fn write_palette_vars(out: &mut String, resolved: &ResolvedTheme) {
    let p = resolved.effective_palette();
    let inks = resolved.status_inks();
    let named = [
        ("bg-canvas", p.bg_canvas),
        ("bg-surface", p.bg_surface),
        ("bg-elevated", p.bg_elevated),
        ("border-default", p.border_default),
        ("text-primary", p.text_primary),
        ("text-secondary", p.text_secondary),
        ("text-muted", p.text_muted),
        ("accent-primary", p.accent_primary),
        ("accent-secondary", p.accent_secondary),
        ("accent-ink", resolved.accent_ink()),
        ("status-safe", p.status_safe),
        ("status-warn", p.status_warn),
        ("status-danger", p.status_danger),
        ("status-safe-ink", inks.safe),
        ("status-warn-ink", inks.warn),
        ("status-danger-ink", inks.danger),
    ];
    for (name, color) in named {
        let _ = writeln!(out, "  --it-{name}: {color};");
    }
    for (idx, color) in p.series().iter().enumerate() {
        let _ = writeln!(out, "  --it-series-{}: {color};", idx + 1);
    }
}

fn write_vibe_vars(out: &mut String, resolved: &ResolvedTheme, set_root_font_size: bool) {
    let stroke = resolved.vibe.line_stroke.stroke_width_px();
    let area_pct = resolved.vibe.area_fill.opacity_pct();
    let scale = resolved.font_scale_pct;
    let _ = writeln!(out, "  --it-chart-stroke-width: {stroke}px;");
    let _ = writeln!(out, "  --it-chart-area-opacity: {area_pct}%;");
    let _ = writeln!(out, "  --it-font-scale: {scale}%;");
    if set_root_font_size {
        let _ = writeln!(out, "  font-size: {scale}%;");
    }
}

fn write_glass_vars(out: &mut String, glass: GlassIntensity) {
    match glass {
        GlassIntensity::Crisp => {
            out.push_str(
                "  --it-glass-surface: var(--it-bg-surface);\n\
                 \x20 --it-glass-surface-elevated: var(--it-bg-elevated);\n\
                 \x20 --it-glass-recessed: var(--it-bg-canvas);\n\
                 \x20 --it-glass-chrome: var(--it-bg-surface);\n\
                 \x20 --it-glass-popover: var(--it-bg-elevated);\n\
                 \x20 --it-glass-rim-highlight: transparent;\n\
                 \x20 --it-glass-sheen: none;\n\
                 \x20 --it-glass-blur: 0px;\n\
                 \x20 --it-glass-saturate: 100%;\n\
                 \x20 --it-shadow-card: none;\n\
                 \x20 --it-shadow-popover: inset 0 1px 0 color-mix(in oklch, var(--it-text-primary) 9%, transparent), 0 8px 24px -4px color-mix(in oklch, var(--it-bg-canvas) 65%, transparent);\n\
                 \x20 --it-shadow-modal: inset 0 1px 0 color-mix(in oklch, var(--it-text-primary) 9%, transparent), 0 18px 48px -8px color-mix(in oklch, var(--it-bg-canvas) 76%, transparent);\n",
            );
        }
        GlassIntensity::Subtle => {
            out.push_str(
                "  --it-glass-surface: color-mix(in oklch, var(--it-bg-surface) 86%, transparent);\n\
                 \x20 --it-glass-surface-elevated: color-mix(in oklch, var(--it-bg-elevated) 90%, transparent);\n\
                 \x20 --it-glass-recessed: color-mix(in oklch, var(--it-bg-canvas) 74%, var(--it-bg-surface));\n\
                 \x20 --it-glass-chrome: color-mix(in oklch, var(--it-bg-surface) 80%, transparent);\n\
                 \x20 --it-glass-popover: color-mix(in oklch, var(--it-bg-elevated) 88%, transparent);\n\
                 \x20 --it-glass-rim-highlight: color-mix(in oklch, var(--it-text-primary) 12%, transparent);\n\
                 \x20 --it-glass-sheen: linear-gradient(180deg, color-mix(in oklch, var(--it-text-primary) 3%, transparent), transparent);\n\
                 \x20 --it-glass-blur: 12px;\n\
                 \x20 --it-glass-saturate: 145%;\n\
                 \x20 --it-shadow-card: inset 0 1px 0 var(--it-glass-rim-highlight), inset 0 0 0 1px color-mix(in oklch, var(--it-text-primary) 7%, transparent), 0 10px 28px -10px color-mix(in oklch, var(--it-bg-canvas) 50%, transparent);\n\
                 \x20 --it-shadow-popover: inset 0 1px 0 var(--it-glass-rim-highlight), 0 14px 36px -8px color-mix(in oklch, var(--it-bg-canvas) 72%, transparent);\n\
                 \x20 --it-shadow-modal: inset 0 1px 0 var(--it-glass-rim-highlight), 0 20px 56px -12px color-mix(in oklch, var(--it-bg-canvas) 82%, transparent);\n",
            );
        }
        GlassIntensity::Liquid => {
            out.push_str(
                "  --it-glass-surface: color-mix(in oklch, var(--it-bg-surface) 72%, transparent);\n\
                 \x20 --it-glass-surface-elevated: color-mix(in oklch, var(--it-bg-elevated) 78%, transparent);\n\
                 \x20 --it-glass-recessed: color-mix(in oklch, var(--it-bg-canvas) 62%, var(--it-bg-surface));\n\
                 \x20 --it-glass-chrome: color-mix(in oklch, var(--it-bg-surface) 62%, transparent);\n\
                 \x20 --it-glass-popover: color-mix(in oklch, var(--it-bg-elevated) 76%, transparent);\n\
                 \x20 --it-glass-rim-highlight: color-mix(in oklch, var(--it-text-primary) 22%, transparent);\n\
                 \x20 --it-glass-sheen: linear-gradient(180deg, color-mix(in oklch, var(--it-text-primary) 8%, transparent), transparent);\n\
                 \x20 --it-glass-blur: 20px;\n\
                 \x20 --it-glass-saturate: 180%;\n\
                 \x20 --it-shadow-card: inset 0 1px 0 var(--it-glass-rim-highlight), inset 0 0 0 1px color-mix(in oklch, var(--it-text-primary) 7%, transparent), 0 10px 28px -10px color-mix(in oklch, var(--it-bg-canvas) 50%, transparent);\n\
                 \x20 --it-shadow-popover: inset 0 1px 0 var(--it-glass-rim-highlight), 0 14px 36px -8px color-mix(in oklch, var(--it-bg-canvas) 72%, transparent);\n\
                 \x20 --it-shadow-modal: inset 0 1px 0 var(--it-glass-rim-highlight), 0 20px 56px -12px color-mix(in oklch, var(--it-bg-canvas) 82%, transparent);\n",
            );
        }
    }
}

fn write_glow_vars(out: &mut String, glow: AmbientGlowLevel) {
    match glow {
        AmbientGlowLevel::Off => {
            out.push_str("  --it-ambient-glow-opacity: 0;\n");
        }
        AmbientGlowLevel::Subtle => {
            out.push_str(
                "  --it-ambient-glow-primary: color-mix(in oklch, var(--it-accent-primary) 20%, transparent);\n\
                 \x20 --it-ambient-glow-secondary: color-mix(in oklch, var(--it-accent-secondary) 14%, transparent);\n\
                 \x20 --it-ambient-glow-opacity: 1;\n",
            );
        }
        AmbientGlowLevel::Vivid => {
            out.push_str(
                "  --it-ambient-glow-primary: color-mix(in oklch, var(--it-accent-primary) 32%, transparent);\n\
                 \x20 --it-ambient-glow-secondary: color-mix(in oklch, var(--it-accent-secondary) 22%, transparent);\n\
                 \x20 --it-ambient-glow-opacity: 1;\n",
            );
        }
    }
}

fn write_corner_vars(out: &mut String, corners: CornerStyle) {
    let (xs, sm, md, lg) = match corners {
        CornerStyle::Sharp => (2, 4, 6, 8),
        CornerStyle::Modern => (4, 6, 10, 14),
        CornerStyle::Soft => (6, 10, 14, 20),
    };
    let _ = writeln!(out, "  --it-radius-xs: {xs}px;");
    let _ = writeln!(out, "  --it-radius-sm: {sm}px;");
    let _ = writeln!(out, "  --it-radius-md: {md}px;");
    let _ = writeln!(out, "  --it-radius-lg: {lg}px;");
}

fn write_density_vars(out: &mut String, density: Density) {
    let c = matches!(density, Density::Compact);
    let pick = |comf: &'static str, comp: &'static str| if c { comp } else { comf };
    let rows = [
        (
            "control-h",
            pick("max(34px, 2.125rem)", "max(28px, 1.75rem)"),
        ),
        ("btn-h", "var(--it-control-h)"),
        ("input-h", "var(--it-control-h)"),
        (
            "control-h-sm",
            pick("max(28px, 1.75rem)", "max(24px, 1.5rem)"),
        ),
        ("btn-pad", pick("0 14px", "0 10px")),
        ("btn-pad-sm", pick("0 10px", "0 8px")),
        ("btn-gap", pick("8px", "6px")),
        ("icon-btn-size", pick("34px", "28px")),
        ("icon-btn-size-sm", pick("28px", "24px")),
        ("input-pad", pick("0 12px", "0 10px")),
        ("select-pad", pick("0 30px 0 12px", "0 26px 0 10px")),
        ("topbar-h", pick("52px", "44px")),
        ("topbar-pad", pick("0 16px", "0 12px")),
        ("sidebar-w", pick("216px", "188px")),
        ("sidebar-w-collapsed", pick("60px", "52px")),
        ("nav-item-h", pick("36px", "30px")),
        ("nav-item-pad", pick("0 10px", "0 8px")),
        ("nav-item-gap", pick("10px", "8px")),
        ("footer-h", pick("28px", "24px")),
        ("footer-pad", pick("0 12px", "0 10px")),
        ("strip-h", pick("40px", "36px")),
        ("strip-pad", pick("0 12px", "0 10px")),
        ("card-pad", pick("16px", "12px")),
        ("card-gap", pick("12px", "8px")),
        ("kpi-pad", pick("12px 14px", "8px 10px")),
        ("page-gap", pick("16px", "12px")),
        ("table-row-h", pick("38px", "30px")),
        ("table-head-h", pick("34px", "28px")),
        ("table-cell-y", pick("8px", "5px")),
        ("table-cell-x", pick("12px", "10px")),
        (
            "table-cell-pad",
            "var(--it-table-cell-y) var(--it-table-cell-x)",
        ),
        ("modal-pad", pick("20px 24px", "16px 20px")),
        ("drawer-w", pick("340px", "320px")),
        ("drawer-w-overlay", pick("420px", "380px")),
        ("disclosure-pad", pick("10px 12px", "8px 10px")),
        ("tab-pad", pick("0 12px", "0 10px")),
        ("radio-card-pad", pick("14px 16px", "10px 12px")),
        ("badge-pad", pick("2px 8px", "1px 6px")),
        ("banner-pad", pick("10px 14px", "8px 12px")),
        ("empty-pad", pick("24px 16px", "16px 12px")),
        ("segmented-btn-h", pick("28px", "22px")),
        ("scrollbar-size", pick("8px", "6px")),
        ("swatch-size", pick("28px", "22px")),
        ("dot-size", pick("8px", "6px")),
    ];
    for (name, val) in rows {
        let _ = writeln!(out, "  --it-{name}: {val};");
    }
}

fn write_series_namespace(out: &mut String, ns: SeriesNamespace) {
    let names: [&str; 8] = match ns {
        SeriesNamespace::None => return,
        SeriesNamespace::Market => [
            "price", "vwap", "bull", "spy", "shadow", "volume", "bear", "signal",
        ],
        SeriesNamespace::Telemetry => [
            "cpu", "ram", "gpu", "net-down", "net-up", "disk", "temp", "pinned",
        ],
    };
    for (idx, name) in names.iter().enumerate() {
        let slot = idx + 1;
        let _ = writeln!(out, "  --series-{name}: var(--it-series-{slot});");
        let _ = writeln!(out, "  --series-{name}-fill: var(--it-series-{slot}-fill);");
    }
}
