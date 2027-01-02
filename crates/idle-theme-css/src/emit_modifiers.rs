//! Polarity-aware glass intensity, shadow, glow, corner, density, and series emitters.

use idle_theme_core::{AmbientGlowLevel, CornerStyle, Density, GlassIntensity, ThemeKind};

use crate::emit::SeriesNamespace;

const DARK_GLASS_SHADOWS: &str = "  --it-shadow-card: inset 0 1px 0 var(--it-glass-rim-highlight), 0 10px 28px -10px color-mix(in oklch, var(--it-bg-canvas) 50%, transparent);\n\
     \x20 --it-shadow-popover: inset 0 1px 0 var(--it-glass-rim-highlight), 0 14px 36px -8px color-mix(in oklch, var(--it-bg-canvas) 72%, transparent);\n\
     \x20 --it-shadow-modal: inset 0 1px 0 var(--it-glass-rim-highlight), 0 20px 56px -12px color-mix(in oklch, var(--it-bg-canvas) 82%, transparent);\n";

const LIGHT_GLASS_SHADOWS: &str = "  --it-shadow-card: inset 0 1px 0 var(--it-glass-rim-highlight), 0 8px 24px -8px color-mix(in oklch, var(--it-text-primary) 10%, transparent);\n\
     \x20 --it-shadow-popover: inset 0 1px 0 var(--it-glass-rim-highlight), 0 12px 32px -6px color-mix(in oklch, var(--it-text-primary) 16%, transparent);\n\
     \x20 --it-shadow-modal: inset 0 1px 0 var(--it-glass-rim-highlight), 0 18px 48px -8px color-mix(in oklch, var(--it-text-primary) 22%, transparent);\n";

pub(crate) fn write_glass_vars(out: &mut String, glass: GlassIntensity, kind: ThemeKind) {
    match (glass, kind) {
        (GlassIntensity::Crisp, ThemeKind::Dark) => out.push_str(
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
        ),
        (GlassIntensity::Crisp, ThemeKind::Light) => out.push_str(
            "  --it-glass-surface: var(--it-bg-surface);\n\
             \x20 --it-glass-surface-elevated: var(--it-bg-elevated);\n\
             \x20 --it-glass-recessed: var(--it-bg-canvas);\n\
             \x20 --it-glass-chrome: var(--it-bg-surface);\n\
             \x20 --it-glass-popover: var(--it-bg-surface);\n\
             \x20 --it-glass-rim-highlight: transparent;\n\
             \x20 --it-glass-sheen: none;\n\
             \x20 --it-glass-blur: 0px;\n\
             \x20 --it-glass-saturate: 100%;\n\
             \x20 --it-shadow-card: none;\n\
             \x20 --it-shadow-popover: inset 0 1px 0 color-mix(in oklch, var(--it-bg-surface) 80%, transparent), 0 8px 24px -4px color-mix(in oklch, var(--it-text-primary) 14%, transparent);\n\
             \x20 --it-shadow-modal: inset 0 1px 0 color-mix(in oklch, var(--it-bg-surface) 80%, transparent), 0 18px 48px -8px color-mix(in oklch, var(--it-text-primary) 20%, transparent);\n",
        ),
        (GlassIntensity::Subtle, ThemeKind::Dark) => {
            out.push_str(
                "  --it-glass-surface: color-mix(in oklch, var(--it-bg-surface) 86%, transparent);\n\
                 \x20 --it-glass-surface-elevated: color-mix(in oklch, var(--it-bg-elevated) 90%, transparent);\n\
                 \x20 --it-glass-recessed: color-mix(in oklch, var(--it-bg-canvas) 74%, var(--it-bg-surface));\n\
                 \x20 --it-glass-chrome: color-mix(in oklch, var(--it-bg-surface) 80%, transparent);\n\
                 \x20 --it-glass-popover: color-mix(in oklch, var(--it-bg-elevated) 88%, transparent);\n\
                 \x20 --it-glass-rim-highlight: color-mix(in oklch, var(--it-text-primary) 12%, transparent);\n\
                 \x20 --it-glass-sheen: linear-gradient(180deg, color-mix(in oklch, var(--it-text-primary) 3%, transparent), transparent);\n\
                 \x20 --it-glass-blur: 12px;\n\
                 \x20 --it-glass-saturate: 145%;\n",
            );
            out.push_str(DARK_GLASS_SHADOWS);
        }
        (GlassIntensity::Subtle, ThemeKind::Light) => {
            out.push_str(
                "  --it-glass-surface: color-mix(in oklch, var(--it-bg-surface) 90%, transparent);\n\
                 \x20 --it-glass-surface-elevated: color-mix(in oklch, var(--it-bg-elevated) 92%, transparent);\n\
                 \x20 --it-glass-recessed: color-mix(in oklch, var(--it-bg-canvas) 74%, var(--it-bg-surface));\n\
                 \x20 --it-glass-chrome: color-mix(in oklch, var(--it-bg-surface) 86%, transparent);\n\
                 \x20 --it-glass-popover: color-mix(in oklch, var(--it-bg-surface) 92%, transparent);\n\
                 \x20 --it-glass-rim-highlight: color-mix(in oklch, var(--it-bg-surface) 75%, transparent);\n\
                 \x20 --it-glass-sheen: linear-gradient(180deg, color-mix(in oklch, var(--it-bg-surface) 50%, transparent), transparent);\n\
                 \x20 --it-glass-blur: 12px;\n\
                 \x20 --it-glass-saturate: 145%;\n",
            );
            out.push_str(LIGHT_GLASS_SHADOWS);
        }
        (GlassIntensity::Liquid, ThemeKind::Dark) => {
            out.push_str(
                "  --it-glass-surface: color-mix(in oklch, var(--it-bg-surface) 72%, transparent);\n\
                 \x20 --it-glass-surface-elevated: color-mix(in oklch, var(--it-bg-elevated) 78%, transparent);\n\
                 \x20 --it-glass-recessed: color-mix(in oklch, var(--it-bg-canvas) 62%, var(--it-bg-surface));\n\
                 \x20 --it-glass-chrome: color-mix(in oklch, var(--it-bg-surface) 62%, transparent);\n\
                 \x20 --it-glass-popover: color-mix(in oklch, var(--it-bg-elevated) 76%, transparent);\n\
                 \x20 --it-glass-rim-highlight: color-mix(in oklch, var(--it-text-primary) 22%, transparent);\n\
                 \x20 --it-glass-sheen: linear-gradient(180deg, color-mix(in oklch, var(--it-text-primary) 8%, transparent), transparent);\n\
                 \x20 --it-glass-blur: 20px;\n\
                 \x20 --it-glass-saturate: 180%;\n",
            );
            out.push_str(DARK_GLASS_SHADOWS);
        }
        (GlassIntensity::Liquid, ThemeKind::Light) => {
            out.push_str(
                "  --it-glass-surface: color-mix(in oklch, var(--it-bg-surface) 84%, transparent);\n\
                 \x20 --it-glass-surface-elevated: color-mix(in oklch, var(--it-bg-elevated) 88%, transparent);\n\
                 \x20 --it-glass-recessed: color-mix(in oklch, var(--it-bg-canvas) 62%, var(--it-bg-surface));\n\
                 \x20 --it-glass-chrome: color-mix(in oklch, var(--it-bg-surface) 78%, transparent);\n\
                 \x20 --it-glass-popover: color-mix(in oklch, var(--it-bg-surface) 88%, transparent);\n\
                 \x20 --it-glass-rim-highlight: color-mix(in oklch, var(--it-bg-surface) 90%, transparent);\n\
                 \x20 --it-glass-sheen: linear-gradient(180deg, color-mix(in oklch, var(--it-bg-surface) 65%, transparent), transparent);\n\
                 \x20 --it-glass-blur: 20px;\n\
                 \x20 --it-glass-saturate: 180%;\n",
            );
            out.push_str(LIGHT_GLASS_SHADOWS);
        }
    }
}

pub(crate) fn write_glow_vars(out: &mut String, glow: AmbientGlowLevel, kind: ThemeKind) {
    let css = match (glow, kind) {
        (AmbientGlowLevel::Off, _) => "  --it-ambient-glow-opacity: 0;\n",
        (AmbientGlowLevel::Subtle, ThemeKind::Dark) => {
            "  --it-ambient-glow-primary: color-mix(in oklch, var(--it-accent-primary) 20%, transparent);\n\
             \x20 --it-ambient-glow-secondary: color-mix(in oklch, var(--it-accent-secondary) 14%, transparent);\n\
             \x20 --it-ambient-glow-opacity: 1;\n"
        }
        (AmbientGlowLevel::Subtle, ThemeKind::Light) => {
            "  --it-ambient-glow-primary: color-mix(in oklch, var(--it-accent-primary) 12%, transparent);\n\
             \x20 --it-ambient-glow-secondary: color-mix(in oklch, var(--it-accent-secondary) 8%, transparent);\n\
             \x20 --it-ambient-glow-opacity: 1;\n"
        }
        (AmbientGlowLevel::Vivid, ThemeKind::Dark) => {
            "  --it-ambient-glow-primary: color-mix(in oklch, var(--it-accent-primary) 32%, transparent);\n\
             \x20 --it-ambient-glow-secondary: color-mix(in oklch, var(--it-accent-secondary) 22%, transparent);\n\
             \x20 --it-ambient-glow-opacity: 1;\n"
        }
        (AmbientGlowLevel::Vivid, ThemeKind::Light) => {
            "  --it-ambient-glow-primary: color-mix(in oklch, var(--it-accent-primary) 18%, transparent);\n\
             \x20 --it-ambient-glow-secondary: color-mix(in oklch, var(--it-accent-secondary) 12%, transparent);\n\
             \x20 --it-ambient-glow-opacity: 1;\n"
        }
    };
    out.push_str(css);
}

pub(crate) fn write_corner_vars(out: &mut String, corners: CornerStyle) {
    let css = match corners {
        CornerStyle::Sharp => {
            "  --it-radius-xs: 2px;\n\
             \x20 --it-radius-sm: 4px;\n\
             \x20 --it-radius-md: 6px;\n\
             \x20 --it-radius-lg: 8px;\n"
        }
        CornerStyle::Modern => {
            "  --it-radius-xs: 4px;\n\
             \x20 --it-radius-sm: 6px;\n\
             \x20 --it-radius-md: 10px;\n\
             \x20 --it-radius-lg: 14px;\n"
        }
        CornerStyle::Soft => {
            "  --it-radius-xs: 6px;\n\
             \x20 --it-radius-sm: 10px;\n\
             \x20 --it-radius-md: 14px;\n\
             \x20 --it-radius-lg: 20px;\n"
        }
    };
    out.push_str(css);
}

const COMFORTABLE_DENSITY_VARS: &str = "\
  --it-control-h: max(34px, 2.125rem);\n\
  --it-btn-h: var(--it-control-h);\n\
  --it-input-h: var(--it-control-h);\n\
  --it-control-h-sm: max(28px, 1.75rem);\n\
  --it-btn-pad: 4px 14px;\n\
  --it-btn-pad-sm: 2px 10px;\n\
  --it-btn-gap: 8px;\n\
  --it-icon-btn-size: 34px;\n\
  --it-icon-btn-size-sm: 28px;\n\
  --it-input-pad: 0 12px;\n\
  --it-select-pad: 0 30px 0 12px;\n\
  --it-topbar-h: 52px;\n\
  --it-topbar-pad: 4px 16px;\n\
  --it-sidebar-w: 256px;\n\
  --it-sidebar-w-collapsed: 60px;\n\
  --it-sidebar-w-wide: 280px;\n\
  --it-nav-item-h: 36px;\n\
  --it-nav-item-pad: 0 10px;\n\
  --it-nav-item-gap: 10px;\n\
  --it-footer-h: 28px;\n\
  --it-footer-pad: 0 12px;\n\
  --it-strip-h: 40px;\n\
  --it-strip-pad: 4px 12px;\n\
  --it-card-pad: 16px;\n\
  --it-card-gap: 12px;\n\
  --it-kpi-pad: 12px 14px;\n\
  --it-page-gap: 16px;\n\
  --it-table-row-h: 38px;\n\
  --it-table-head-h: 34px;\n\
  --it-table-cell-y: 8px;\n\
  --it-table-cell-x: 12px;\n\
  --it-table-cell-pad: var(--it-table-cell-y) var(--it-table-cell-x);\n\
  --it-modal-pad: 20px 24px;\n\
  --it-drawer-w: 340px;\n\
  --it-drawer-w-overlay: 420px;\n\
  --it-disclosure-pad: 10px 12px;\n\
  --it-tab-pad: 0 12px;\n\
  --it-radio-card-pad: 14px 16px;\n\
  --it-badge-pad: 2px 8px;\n\
  --it-banner-pad: 10px 14px;\n\
  --it-empty-pad: 24px 16px;\n\
  --it-segmented-btn-h: 28px;\n\
  --it-scrollbar-size: 8px;\n\
  --it-swatch-size: 28px;\n\
  --it-dot-size: 8px;\n";

const COMPACT_DENSITY_VARS: &str = "\
  --it-control-h: max(28px, 1.75rem);\n\
  --it-btn-h: var(--it-control-h);\n\
  --it-input-h: var(--it-control-h);\n\
  --it-control-h-sm: max(24px, 1.5rem);\n\
  --it-btn-pad: 4px 10px;\n\
  --it-btn-pad-sm: 2px 8px;\n\
  --it-btn-gap: 6px;\n\
  --it-icon-btn-size: 28px;\n\
  --it-icon-btn-size-sm: 24px;\n\
  --it-input-pad: 0 10px;\n\
  --it-select-pad: 0 26px 0 10px;\n\
  --it-topbar-h: 44px;\n\
  --it-topbar-pad: 4px 12px;\n\
  --it-sidebar-w: 224px;\n\
  --it-sidebar-w-collapsed: 52px;\n\
  --it-sidebar-w-wide: 248px;\n\
  --it-nav-item-h: 30px;\n\
  --it-nav-item-pad: 0 8px;\n\
  --it-nav-item-gap: 8px;\n\
  --it-footer-h: 24px;\n\
  --it-footer-pad: 0 10px;\n\
  --it-strip-h: 36px;\n\
  --it-strip-pad: 4px 10px;\n\
  --it-card-pad: 12px;\n\
  --it-card-gap: 8px;\n\
  --it-kpi-pad: 8px 10px;\n\
  --it-page-gap: 12px;\n\
  --it-table-row-h: 30px;\n\
  --it-table-head-h: 28px;\n\
  --it-table-cell-y: 5px;\n\
  --it-table-cell-x: 10px;\n\
  --it-table-cell-pad: var(--it-table-cell-y) var(--it-table-cell-x);\n\
  --it-modal-pad: 16px 20px;\n\
  --it-drawer-w: 320px;\n\
  --it-drawer-w-overlay: 380px;\n\
  --it-disclosure-pad: 8px 10px;\n\
  --it-tab-pad: 0 10px;\n\
  --it-radio-card-pad: 10px 12px;\n\
  --it-badge-pad: 1px 6px;\n\
  --it-banner-pad: 8px 12px;\n\
  --it-empty-pad: 16px 12px;\n\
  --it-segmented-btn-h: 24px;\n\
  --it-scrollbar-size: 6px;\n\
  --it-swatch-size: 24px;\n\
  --it-dot-size: 6px;\n";

pub(crate) fn write_density_vars(out: &mut String, density: Density) {
    out.push_str(match density {
        Density::Comfortable => COMFORTABLE_DENSITY_VARS,
        Density::Compact => COMPACT_DENSITY_VARS,
    });
}

const MARKET_SERIES_VARS: &str = "\
  --series-price: var(--it-series-1);\n\
  --series-price-fill: var(--it-series-1-fill);\n\
  --series-vwap: var(--it-series-2);\n\
  --series-vwap-fill: var(--it-series-2-fill);\n\
  --series-bull: var(--it-series-3);\n\
  --series-bull-fill: var(--it-series-3-fill);\n\
  --series-spy: var(--it-series-4);\n\
  --series-spy-fill: var(--it-series-4-fill);\n\
  --series-shadow: var(--it-series-5);\n\
  --series-shadow-fill: var(--it-series-5-fill);\n\
  --series-volume: var(--it-series-6);\n\
  --series-volume-fill: var(--it-series-6-fill);\n\
  --series-bear: var(--it-series-7);\n\
  --series-bear-fill: var(--it-series-7-fill);\n\
  --series-signal: var(--it-series-8);\n\
  --series-signal-fill: var(--it-series-8-fill);\n";

const TELEMETRY_SERIES_VARS: &str = "\
  --series-cpu: var(--it-series-1);\n\
  --series-cpu-fill: var(--it-series-1-fill);\n\
  --series-ram: var(--it-series-2);\n\
  --series-ram-fill: var(--it-series-2-fill);\n\
  --series-gpu: var(--it-series-3);\n\
  --series-gpu-fill: var(--it-series-3-fill);\n\
  --series-net-down: var(--it-series-4);\n\
  --series-net-down-fill: var(--it-series-4-fill);\n\
  --series-net-up: var(--it-series-5);\n\
  --series-net-up-fill: var(--it-series-5-fill);\n\
  --series-disk: var(--it-series-6);\n\
  --series-disk-fill: var(--it-series-6-fill);\n\
  --series-temp: var(--it-series-7);\n\
  --series-temp-fill: var(--it-series-7-fill);\n\
  --series-pinned: var(--it-series-8);\n\
  --series-pinned-fill: var(--it-series-8-fill);\n";

pub(crate) fn write_series_namespace(out: &mut String, ns: SeriesNamespace) {
    match ns {
        SeriesNamespace::None => {}
        SeriesNamespace::Market => out.push_str(MARKET_SERIES_VARS),
        SeriesNamespace::Telemetry => out.push_str(TELEMETRY_SERIES_VARS),
    }
}
