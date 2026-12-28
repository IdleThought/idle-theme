//! Polarity-aware glass intensity, shadow, and ambient glow emitters.

use core::fmt::Write as _;

use idle_theme_core::{AmbientGlowLevel, GlassIntensity, ThemeKind};

const DARK_GLASS_SHADOWS: &str = "  --it-shadow-card: inset 0 1px 0 var(--it-glass-rim-highlight), inset 0 0 0 1px color-mix(in oklch, var(--it-text-primary) 7%, transparent), 0 10px 28px -10px color-mix(in oklch, var(--it-bg-canvas) 50%, transparent);\n\
     \x20 --it-shadow-popover: inset 0 1px 0 var(--it-glass-rim-highlight), 0 14px 36px -8px color-mix(in oklch, var(--it-bg-canvas) 72%, transparent);\n\
     \x20 --it-shadow-modal: inset 0 1px 0 var(--it-glass-rim-highlight), 0 20px 56px -12px color-mix(in oklch, var(--it-bg-canvas) 82%, transparent);\n";

const LIGHT_GLASS_SHADOWS: &str = "  --it-shadow-card: inset 0 1px 0 var(--it-glass-rim-highlight), inset 0 0 0 1px color-mix(in oklch, var(--it-text-primary) 5%, transparent), 0 8px 24px -8px color-mix(in oklch, var(--it-text-primary) 10%, transparent);\n\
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
    let (primary_pct, secondary_pct) = match (glow, kind) {
        (AmbientGlowLevel::Off, _) => {
            out.push_str("  --it-ambient-glow-opacity: 0;\n");
            return;
        }
        (AmbientGlowLevel::Subtle, ThemeKind::Dark) => (20, 14),
        (AmbientGlowLevel::Subtle, ThemeKind::Light) => (12, 8),
        (AmbientGlowLevel::Vivid, ThemeKind::Dark) => (32, 22),
        (AmbientGlowLevel::Vivid, ThemeKind::Light) => (18, 12),
    };
    let _ = writeln!(
        out,
        "  --it-ambient-glow-primary: color-mix(in oklch, var(--it-accent-primary) {primary_pct}%, transparent);\n\
         \x20 --it-ambient-glow-secondary: color-mix(in oklch, var(--it-accent-secondary) {secondary_pct}%, transparent);\n\
         \x20 --it-ambient-glow-opacity: 1;"
    );
}
