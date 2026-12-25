//! Canonical 10 dark built-in theme definitions.
//!
//! Hex values match `docs/spec/002-tokens-density-guidelines.md` section 2.2.1 verbatim.

use std::borrow::Cow;

use crate::color::HexColor;
use crate::config::ThemeKind;
use crate::palette::{ThemeDefinition, ThemePalette};
use crate::registry::ThemeId;

const fn dark_theme(
    id: &'static str,
    name: &'static str,
    palette: ThemePalette,
) -> ThemeDefinition {
    ThemeDefinition {
        id: ThemeId::from_static(id),
        name: Cow::Borrowed(name),
        kind: ThemeKind::Dark,
        palette,
        is_builtin: true,
    }
}

/// Canonical dark theme 1/10: `idle-midnight` (default dark).
pub const IDLE_MIDNIGHT: ThemeDefinition = dark_theme(
    "idle-midnight",
    "Idle Midnight",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0x0d1117),
        bg_surface: HexColor::from_hex_u32(0x141a24),
        bg_elevated: HexColor::from_hex_u32(0x1c2433),
        border_default: HexColor::from_hex_u32(0x2a3447),
        text_primary: HexColor::from_hex_u32(0xe6edf7),
        text_secondary: HexColor::from_hex_u32(0x9fb0c7),
        text_muted: HexColor::from_hex_u32(0x8899b0),
        accent_primary: HexColor::from_hex_u32(0x2dd4bf),
        accent_secondary: HexColor::from_hex_u32(0x38bdf8),
        status_safe: HexColor::from_hex_u32(0x34d399),
        status_warn: HexColor::from_hex_u32(0xfbbf24),
        status_danger: HexColor::from_hex_u32(0xf87171),
        series_1: HexColor::from_hex_u32(0x2dd4bf),
        series_2: HexColor::from_hex_u32(0x38bdf8),
        series_3: HexColor::from_hex_u32(0x34d399),
        series_4: HexColor::from_hex_u32(0x22d3ee),
        series_5: HexColor::from_hex_u32(0xf472b6),
        series_6: HexColor::from_hex_u32(0xfb923c),
        series_7: HexColor::from_hex_u32(0xf87171),
        series_8: HexColor::from_hex_u32(0xfde047),
    },
);

/// Canonical dark theme 2/10: `obsidian-emerald`.
pub const OBSIDIAN_EMERALD: ThemeDefinition = dark_theme(
    "obsidian-emerald",
    "Obsidian Emerald",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0x080b10),
        bg_surface: HexColor::from_hex_u32(0x0f151e),
        bg_elevated: HexColor::from_hex_u32(0x17202d),
        border_default: HexColor::from_hex_u32(0x334155),
        text_primary: HexColor::from_hex_u32(0xf1f5f9),
        text_secondary: HexColor::from_hex_u32(0xb6c4d6),
        text_muted: HexColor::from_hex_u32(0x8b9bb0),
        accent_primary: HexColor::from_hex_u32(0x34d399),
        accent_secondary: HexColor::from_hex_u32(0x2dd4bf),
        status_safe: HexColor::from_hex_u32(0x34d399),
        status_warn: HexColor::from_hex_u32(0xfbbf24),
        status_danger: HexColor::from_hex_u32(0xf87171),
        series_1: HexColor::from_hex_u32(0x34d399),
        series_2: HexColor::from_hex_u32(0x2dd4bf),
        series_3: HexColor::from_hex_u32(0x34d399),
        series_4: HexColor::from_hex_u32(0x38bdf8),
        series_5: HexColor::from_hex_u32(0xf472b6),
        series_6: HexColor::from_hex_u32(0xfb923c),
        series_7: HexColor::from_hex_u32(0xf87171),
        series_8: HexColor::from_hex_u32(0xfde047),
    },
);

/// Canonical dark theme 3/10: `midnight-cobalt`.
pub const MIDNIGHT_COBALT: ThemeDefinition = dark_theme(
    "midnight-cobalt",
    "Midnight Cobalt",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0x090d16),
        bg_surface: HexColor::from_hex_u32(0x101726),
        bg_elevated: HexColor::from_hex_u32(0x182236),
        border_default: HexColor::from_hex_u32(0x364563),
        text_primary: HexColor::from_hex_u32(0xf0f5fc),
        text_secondary: HexColor::from_hex_u32(0xb4c2d9),
        text_muted: HexColor::from_hex_u32(0x8c9db8),
        accent_primary: HexColor::from_hex_u32(0x6cb4ff),
        accent_secondary: HexColor::from_hex_u32(0x7dd3fc),
        status_safe: HexColor::from_hex_u32(0x34d399),
        status_warn: HexColor::from_hex_u32(0xfbbf24),
        status_danger: HexColor::from_hex_u32(0xf87171),
        series_1: HexColor::from_hex_u32(0x6cb4ff),
        series_2: HexColor::from_hex_u32(0x7dd3fc),
        series_3: HexColor::from_hex_u32(0x34d399),
        series_4: HexColor::from_hex_u32(0x22d3ee),
        series_5: HexColor::from_hex_u32(0xf472b6),
        series_6: HexColor::from_hex_u32(0xfb923c),
        series_7: HexColor::from_hex_u32(0xf87171),
        series_8: HexColor::from_hex_u32(0xfde047),
    },
);

/// Canonical dark theme 4/10: `aurora-rose`.
pub const AURORA_ROSE: ThemeDefinition = dark_theme(
    "aurora-rose",
    "Aurora Rose",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0x0d0a12),
        bg_surface: HexColor::from_hex_u32(0x16111f),
        bg_elevated: HexColor::from_hex_u32(0x20182c),
        border_default: HexColor::from_hex_u32(0x47395c),
        text_primary: HexColor::from_hex_u32(0xf7f1f6),
        text_secondary: HexColor::from_hex_u32(0xcab9c9),
        text_muted: HexColor::from_hex_u32(0xa18fa6),
        accent_primary: HexColor::from_hex_u32(0xf98ca5),
        accent_secondary: HexColor::from_hex_u32(0xf0abfc),
        status_safe: HexColor::from_hex_u32(0x34d399),
        status_warn: HexColor::from_hex_u32(0xfbbf24),
        status_danger: HexColor::from_hex_u32(0xfb7185),
        series_1: HexColor::from_hex_u32(0xf98ca5),
        series_2: HexColor::from_hex_u32(0xf0abfc),
        series_3: HexColor::from_hex_u32(0x34d399),
        series_4: HexColor::from_hex_u32(0x38bdf8),
        series_5: HexColor::from_hex_u32(0xc4b5fd),
        series_6: HexColor::from_hex_u32(0xfb923c),
        series_7: HexColor::from_hex_u32(0xfb7185),
        series_8: HexColor::from_hex_u32(0xfde047),
    },
);

/// Canonical dark theme 5/10: `kit-violet-dark` (global display name: `"Royal Violet"`).
pub const KIT_VIOLET_DARK: ThemeDefinition = dark_theme(
    "kit-violet-dark",
    "Royal Violet",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0x0d0f16),
        bg_surface: HexColor::from_hex_u32(0x141824),
        bg_elevated: HexColor::from_hex_u32(0x1b2030),
        border_default: HexColor::from_hex_u32(0x3d4866),
        text_primary: HexColor::from_hex_u32(0xf3f5fa),
        text_secondary: HexColor::from_hex_u32(0xb6bfce),
        text_muted: HexColor::from_hex_u32(0x8e98ad),
        accent_primary: HexColor::from_hex_u32(0xc4b5fd),
        accent_secondary: HexColor::from_hex_u32(0xb49bf8),
        status_safe: HexColor::from_hex_u32(0x34d399),
        status_warn: HexColor::from_hex_u32(0xfbbf24),
        status_danger: HexColor::from_hex_u32(0xf87171),
        series_1: HexColor::from_hex_u32(0xc4b5fd),
        series_2: HexColor::from_hex_u32(0xe879f9),
        series_3: HexColor::from_hex_u32(0x34d399),
        series_4: HexColor::from_hex_u32(0x38bdf8),
        series_5: HexColor::from_hex_u32(0xf472b6),
        series_6: HexColor::from_hex_u32(0xfb923c),
        series_7: HexColor::from_hex_u32(0xf87171),
        series_8: HexColor::from_hex_u32(0xfde047),
    },
);

/// Canonical dark theme 6/10: `oled-stealth`.
pub const OLED_STEALTH: ThemeDefinition = dark_theme(
    "oled-stealth",
    "OLED Stealth",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0x000000),
        bg_surface: HexColor::from_hex_u32(0x0a0c10),
        bg_elevated: HexColor::from_hex_u32(0x141820),
        border_default: HexColor::from_hex_u32(0x222834),
        text_primary: HexColor::from_hex_u32(0xf1f5f9),
        text_secondary: HexColor::from_hex_u32(0xa1aec2),
        text_muted: HexColor::from_hex_u32(0x8592a6),
        accent_primary: HexColor::from_hex_u32(0x2dd4bf),
        accent_secondary: HexColor::from_hex_u32(0x60a5fa),
        status_safe: HexColor::from_hex_u32(0x4ade80),
        status_warn: HexColor::from_hex_u32(0xfacc15),
        status_danger: HexColor::from_hex_u32(0xfb7185),
        series_1: HexColor::from_hex_u32(0x2dd4bf),
        series_2: HexColor::from_hex_u32(0xc084fc),
        series_3: HexColor::from_hex_u32(0x4ade80),
        series_4: HexColor::from_hex_u32(0x60a5fa),
        series_5: HexColor::from_hex_u32(0xf472b6),
        series_6: HexColor::from_hex_u32(0xfb923c),
        series_7: HexColor::from_hex_u32(0xfb7185),
        series_8: HexColor::from_hex_u32(0xfacc15),
    },
);

/// Canonical dark theme 7/10: `tokyo-night`.
pub const TOKYO_NIGHT: ThemeDefinition = dark_theme(
    "tokyo-night",
    "Tokyo Night",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0x1a1b26),
        bg_surface: HexColor::from_hex_u32(0x24283b),
        bg_elevated: HexColor::from_hex_u32(0x2a2f45),
        border_default: HexColor::from_hex_u32(0x3b4261),
        text_primary: HexColor::from_hex_u32(0xc0caf5),
        text_secondary: HexColor::from_hex_u32(0x9aa5ce),
        text_muted: HexColor::from_hex_u32(0x9ba6c9),
        accent_primary: HexColor::from_hex_u32(0x8cb4ff),
        accent_secondary: HexColor::from_hex_u32(0xc7aaff),
        status_safe: HexColor::from_hex_u32(0xa6d872),
        status_warn: HexColor::from_hex_u32(0xebbd75),
        status_danger: HexColor::from_hex_u32(0xff99ab),
        series_1: HexColor::from_hex_u32(0x8cb4ff),
        series_2: HexColor::from_hex_u32(0xc7aaff),
        series_3: HexColor::from_hex_u32(0xa6d872),
        series_4: HexColor::from_hex_u32(0x7dcfff),
        series_5: HexColor::from_hex_u32(0xf7768e),
        series_6: HexColor::from_hex_u32(0xff9e64),
        series_7: HexColor::from_hex_u32(0xdb4b4b),
        series_8: HexColor::from_hex_u32(0xe0af68),
    },
);

/// Canonical dark theme 8/10: `catppuccin-mocha`.
pub const CATPPUCCIN_MOCHA: ThemeDefinition = dark_theme(
    "catppuccin-mocha",
    "Catppuccin Mocha",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0x1e1e2e),
        bg_surface: HexColor::from_hex_u32(0x26263a),
        bg_elevated: HexColor::from_hex_u32(0x2d2e42),
        border_default: HexColor::from_hex_u32(0x45475a),
        text_primary: HexColor::from_hex_u32(0xcdd6f4),
        text_secondary: HexColor::from_hex_u32(0xa6adc8),
        text_muted: HexColor::from_hex_u32(0x9da3bc),
        accent_primary: HexColor::from_hex_u32(0x98bfff),
        accent_secondary: HexColor::from_hex_u32(0xd2b0ff),
        status_safe: HexColor::from_hex_u32(0xa6e3a1),
        status_warn: HexColor::from_hex_u32(0xf9e2af),
        status_danger: HexColor::from_hex_u32(0xfa9bb5),
        series_1: HexColor::from_hex_u32(0x98bfff),
        series_2: HexColor::from_hex_u32(0xd2b0ff),
        series_3: HexColor::from_hex_u32(0xa6e3a1),
        series_4: HexColor::from_hex_u32(0x89dceb),
        series_5: HexColor::from_hex_u32(0xf5c2e7),
        series_6: HexColor::from_hex_u32(0xfab387),
        series_7: HexColor::from_hex_u32(0xfa9bb5),
        series_8: HexColor::from_hex_u32(0xf9e2af),
    },
);

/// Canonical dark theme 9/10: `nord-frost`.
pub const NORD_FROST: ThemeDefinition = dark_theme(
    "nord-frost",
    "Nord Frost",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0x242933),
        bg_surface: HexColor::from_hex_u32(0x2e3440),
        bg_elevated: HexColor::from_hex_u32(0x343b4a),
        border_default: HexColor::from_hex_u32(0x4c566a),
        text_primary: HexColor::from_hex_u32(0xeceff4),
        text_secondary: HexColor::from_hex_u32(0xd8dee9),
        text_muted: HexColor::from_hex_u32(0xaebace),
        accent_primary: HexColor::from_hex_u32(0x96d0e2),
        accent_secondary: HexColor::from_hex_u32(0xabc9ea),
        status_safe: HexColor::from_hex_u32(0xb4d49b),
        status_warn: HexColor::from_hex_u32(0xf2d596),
        status_danger: HexColor::from_hex_u32(0xffa8b0),
        series_1: HexColor::from_hex_u32(0x96d0e2),
        series_2: HexColor::from_hex_u32(0xb48ead),
        series_3: HexColor::from_hex_u32(0xb4d49b),
        series_4: HexColor::from_hex_u32(0x8fbcbb),
        series_5: HexColor::from_hex_u32(0x81a1c1),
        series_6: HexColor::from_hex_u32(0xd08770),
        series_7: HexColor::from_hex_u32(0xbf616a),
        series_8: HexColor::from_hex_u32(0xebcb8b),
    },
);

/// Canonical dark theme 10/10: `amber-terminal`.
pub const AMBER_TERMINAL: ThemeDefinition = dark_theme(
    "amber-terminal",
    "Amber Terminal",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0x120f0a),
        bg_surface: HexColor::from_hex_u32(0x1b160f),
        bg_elevated: HexColor::from_hex_u32(0x261f15),
        border_default: HexColor::from_hex_u32(0x3f3322),
        text_primary: HexColor::from_hex_u32(0xf7e7c4),
        text_secondary: HexColor::from_hex_u32(0xc9b287),
        text_muted: HexColor::from_hex_u32(0xa69370),
        accent_primary: HexColor::from_hex_u32(0xffb000),
        accent_secondary: HexColor::from_hex_u32(0xf59e0b),
        status_safe: HexColor::from_hex_u32(0x84cc16),
        status_warn: HexColor::from_hex_u32(0xffb000),
        status_danger: HexColor::from_hex_u32(0xff7875),
        series_1: HexColor::from_hex_u32(0xffb000),
        series_2: HexColor::from_hex_u32(0xe879f9),
        series_3: HexColor::from_hex_u32(0x84cc16),
        series_4: HexColor::from_hex_u32(0x38bdf8),
        series_5: HexColor::from_hex_u32(0xfb7185),
        series_6: HexColor::from_hex_u32(0xf97316),
        series_7: HexColor::from_hex_u32(0xef4444),
        series_8: HexColor::from_hex_u32(0xfde047),
    },
);

/// All 10 canonical dark themes in spec order.
pub const DARK_THEMES: [ThemeDefinition; 10] = [
    IDLE_MIDNIGHT,
    OBSIDIAN_EMERALD,
    MIDNIGHT_COBALT,
    AURORA_ROSE,
    KIT_VIOLET_DARK,
    OLED_STEALTH,
    TOKYO_NIGHT,
    CATPPUCCIN_MOCHA,
    NORD_FROST,
    AMBER_TERMINAL,
];
