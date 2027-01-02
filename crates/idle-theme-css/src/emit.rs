//! Pure-Rust deterministic runtime CSS variable emitter for `:root` and scoped previews.

use core::fmt::Write as _;

use idle_theme_core::{AreaFillOpacity, HexColor, LineStrokeStyle, ResolvedTheme, ThemeKind};

use crate::LEGACY_ALIAS_CSS;
use crate::emit_modifiers::{
    write_corner_vars, write_density_vars, write_glass_vars, write_glow_vars,
    write_series_namespace,
};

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
    let selector = opts.scope.as_selector();
    let mut cap = 1024 + selector.len();
    if opts.emit_modifiers {
        cap += 3200;
    }
    if opts.series_namespace != SeriesNamespace::None {
        cap += 768;
    }
    if opts.emit_legacy_aliases {
        cap += LEGACY_ALIAS_CSS.len() + 2;
    }
    let mut out = String::with_capacity(cap);
    out.push_str(selector);
    out.push_str(" {\n");

    let scheme = match resolved.kind {
        ThemeKind::Dark => "  color-scheme: dark;\n",
        ThemeKind::Light => "  color-scheme: light;\n",
    };
    out.push_str(scheme);

    write_palette_vars(&mut out, resolved);
    write_vibe_vars(&mut out, resolved, opts.scope.sets_root_font_size());

    if opts.emit_modifiers {
        write_glass_vars(&mut out, resolved.glass, resolved.kind);
        write_glow_vars(&mut out, resolved.glow, resolved.kind);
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

fn push_hex_var(out: &mut String, prefix: &str, color: HexColor) {
    let buf = color.as_hex_array();
    out.push_str(prefix);
    if let Ok(hex) = core::str::from_utf8(&buf) {
        out.push_str(hex);
    } else {
        let _ = write!(out, "{}", HexColor::BLACK);
    }
    out.push_str(";\n");
}

fn write_palette_vars(out: &mut String, resolved: &ResolvedTheme) {
    let p = resolved.effective_palette();
    let inks = resolved.status_inks();
    let named = [
        ("  --it-bg-canvas: ", p.bg_canvas),
        ("  --it-bg-surface: ", p.bg_surface),
        ("  --it-bg-elevated: ", p.bg_elevated),
        ("  --it-border-default: ", p.border_default),
        ("  --it-text-primary: ", p.text_primary),
        ("  --it-text-secondary: ", p.text_secondary),
        ("  --it-text-muted: ", p.text_muted),
        ("  --it-accent-primary: ", p.accent_primary),
        ("  --it-accent-secondary: ", p.accent_secondary),
        ("  --it-accent-ink: ", resolved.accent_ink()),
        ("  --it-status-safe: ", p.status_safe),
        ("  --it-status-warn: ", p.status_warn),
        ("  --it-status-danger: ", p.status_danger),
        ("  --it-status-safe-ink: ", inks.safe),
        ("  --it-status-warn-ink: ", inks.warn),
        ("  --it-status-danger-ink: ", inks.danger),
    ];
    for (prefix, color) in named {
        push_hex_var(out, prefix, color);
    }
    const SERIES_PREFIXES: [&str; 8] = [
        "  --it-series-1: ",
        "  --it-series-2: ",
        "  --it-series-3: ",
        "  --it-series-4: ",
        "  --it-series-5: ",
        "  --it-series-6: ",
        "  --it-series-7: ",
        "  --it-series-8: ",
    ];
    for (prefix, color) in SERIES_PREFIXES.iter().zip(p.series()) {
        push_hex_var(out, prefix, color);
    }
}

fn write_vibe_vars(out: &mut String, resolved: &ResolvedTheme, set_root_font_size: bool) {
    out.push_str(match resolved.vibe.line_stroke {
        LineStrokeStyle::Crisp => "  --it-chart-stroke-width: 1.5px;\n",
        LineStrokeStyle::Bold => "  --it-chart-stroke-width: 2.5px;\n",
    });
    out.push_str(match resolved.vibe.area_fill {
        AreaFillOpacity::Off => "  --it-chart-area-opacity: 0%;\n",
        AreaFillOpacity::Subtle => "  --it-chart-area-opacity: 16%;\n",
        AreaFillOpacity::Vibrant => "  --it-chart-area-opacity: 28%;\n",
    });
    let scale = resolved.font_scale_pct;
    let _ = writeln!(out, "  --it-font-scale: {scale}%;");
    if set_root_font_size {
        let _ = writeln!(out, "  font-size: {scale}%;");
    }
}
