//! Canonical 6 light built-in theme definitions.
//!
//! Hex values match `docs/spec/002-tokens-density-guidelines.md` section 2.2.2 verbatim.

use std::borrow::Cow;

use crate::color::HexColor;
use crate::config::ThemeKind;
use crate::palette::{ThemeDefinition, ThemePalette};
use crate::registry::ThemeId;

const fn light_theme(
    id: &'static str,
    name: &'static str,
    palette: ThemePalette,
) -> ThemeDefinition {
    ThemeDefinition {
        id: ThemeId::from_static(id),
        name: Cow::Borrowed(name),
        kind: ThemeKind::Light,
        palette,
        is_builtin: true,
    }
}

/// Canonical light theme 1/6: `idle-daylight` (default light).
pub const IDLE_DAYLIGHT: ThemeDefinition = light_theme(
    "idle-daylight",
    "Idle Daylight",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0xf4f6fa),
        bg_surface: HexColor::from_hex_u32(0xffffff),
        bg_elevated: HexColor::from_hex_u32(0xedf1f7),
        border_default: HexColor::from_hex_u32(0xd2dae6),
        text_primary: HexColor::from_hex_u32(0x111827),
        text_secondary: HexColor::from_hex_u32(0x475569),
        text_muted: HexColor::from_hex_u32(0x526074),
        accent_primary: HexColor::from_hex_u32(0x036094),
        accent_secondary: HexColor::from_hex_u32(0x6d28d9),
        status_safe: HexColor::from_hex_u32(0x046c4e),
        status_warn: HexColor::from_hex_u32(0x92400e),
        status_danger: HexColor::from_hex_u32(0xb91c1c),
        series_1: HexColor::from_hex_u32(0x0284c7),
        series_2: HexColor::from_hex_u32(0x7c3aed),
        series_3: HexColor::from_hex_u32(0x059669),
        series_4: HexColor::from_hex_u32(0x0891b2),
        series_5: HexColor::from_hex_u32(0xdb2777),
        series_6: HexColor::from_hex_u32(0xea580c),
        series_7: HexColor::from_hex_u32(0xdc2626),
        series_8: HexColor::from_hex_u32(0xa16207),
    },
);

/// Canonical light theme 2/6: `frosted-quartz`.
pub const FROSTED_QUARTZ: ThemeDefinition = light_theme(
    "frosted-quartz",
    "Frosted Quartz",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0xf5f7fb),
        bg_surface: HexColor::from_hex_u32(0xffffff),
        bg_elevated: HexColor::from_hex_u32(0xedf1f7),
        border_default: HexColor::from_hex_u32(0xcfd7e3),
        text_primary: HexColor::from_hex_u32(0x0f172a),
        text_secondary: HexColor::from_hex_u32(0x3b4758),
        text_muted: HexColor::from_hex_u32(0x526074),
        accent_primary: HexColor::from_hex_u32(0x3730a3),
        accent_secondary: HexColor::from_hex_u32(0x0d6861),
        status_safe: HexColor::from_hex_u32(0x046c4e),
        status_warn: HexColor::from_hex_u32(0x92400e),
        status_danger: HexColor::from_hex_u32(0xb91c1c),
        series_1: HexColor::from_hex_u32(0x3730a3),
        series_2: HexColor::from_hex_u32(0x0d6861),
        series_3: HexColor::from_hex_u32(0x046c4e),
        series_4: HexColor::from_hex_u32(0x035388),
        series_5: HexColor::from_hex_u32(0xbe185d),
        series_6: HexColor::from_hex_u32(0xc2410c),
        series_7: HexColor::from_hex_u32(0xb91c1c),
        series_8: HexColor::from_hex_u32(0xa16207),
    },
);

/// Canonical light theme 3/6: `kit-violet-light` (global display name: `"Royal Violet Daylight"`).
pub const KIT_VIOLET_LIGHT: ThemeDefinition = light_theme(
    "kit-violet-light",
    "Royal Violet Daylight",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0xf8f9fc),
        bg_surface: HexColor::from_hex_u32(0xffffff),
        bg_elevated: HexColor::from_hex_u32(0xf0f2f8),
        border_default: HexColor::from_hex_u32(0xd5dae6),
        text_primary: HexColor::from_hex_u32(0x111827),
        text_secondary: HexColor::from_hex_u32(0x4b5563),
        text_muted: HexColor::from_hex_u32(0x586172),
        accent_primary: HexColor::from_hex_u32(0x6d28d9),
        accent_secondary: HexColor::from_hex_u32(0x5b21b6),
        status_safe: HexColor::from_hex_u32(0x046c4e),
        status_warn: HexColor::from_hex_u32(0x92400e),
        status_danger: HexColor::from_hex_u32(0xb91c1c),
        series_1: HexColor::from_hex_u32(0x6d28d9),
        series_2: HexColor::from_hex_u32(0xa21caf),
        series_3: HexColor::from_hex_u32(0x046c4e),
        series_4: HexColor::from_hex_u32(0x0369a1),
        series_5: HexColor::from_hex_u32(0xbe185d),
        series_6: HexColor::from_hex_u32(0xc2410c),
        series_7: HexColor::from_hex_u32(0xb91c1c),
        series_8: HexColor::from_hex_u32(0xa16207),
    },
);

/// Canonical light theme 4/6: `catppuccin-latte`.
pub const CATPPUCCIN_LATTE: ThemeDefinition = light_theme(
    "catppuccin-latte",
    "Catppuccin Latte",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0xeff1f5),
        bg_surface: HexColor::from_hex_u32(0xf7f8fb),
        bg_elevated: HexColor::from_hex_u32(0xeaedf3),
        border_default: HexColor::from_hex_u32(0xccd0da),
        text_primary: HexColor::from_hex_u32(0x2c2f45),
        text_secondary: HexColor::from_hex_u32(0x4c4f69),
        text_muted: HexColor::from_hex_u32(0x555870),
        accent_primary: HexColor::from_hex_u32(0x1347b5),
        accent_secondary: HexColor::from_hex_u32(0x6120c4),
        status_safe: HexColor::from_hex_u32(0x1c5c13),
        status_warn: HexColor::from_hex_u32(0x7c4004),
        status_danger: HexColor::from_hex_u32(0xa00b2c),
        series_1: HexColor::from_hex_u32(0x1e66f5),
        series_2: HexColor::from_hex_u32(0x8839ef),
        series_3: HexColor::from_hex_u32(0x2f7d20),
        series_4: HexColor::from_hex_u32(0x037ea8),
        series_5: HexColor::from_hex_u32(0xb83295),
        series_6: HexColor::from_hex_u32(0xc84b00),
        series_7: HexColor::from_hex_u32(0xd20f39),
        series_8: HexColor::from_hex_u32(0x9e6006),
    },
);

/// Canonical light theme 5/6: `warm-paper`.
pub const WARM_PAPER: ThemeDefinition = light_theme(
    "warm-paper",
    "Warm Paper",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0xf7f3eb),
        bg_surface: HexColor::from_hex_u32(0xfdfbf7),
        bg_elevated: HexColor::from_hex_u32(0xefe9dc),
        border_default: HexColor::from_hex_u32(0xd8cfbe),
        text_primary: HexColor::from_hex_u32(0x272119),
        text_secondary: HexColor::from_hex_u32(0x574c3f),
        text_muted: HexColor::from_hex_u32(0x635747),
        accent_primary: HexColor::from_hex_u32(0x8f4107),
        accent_secondary: HexColor::from_hex_u32(0x0d665f),
        status_safe: HexColor::from_hex_u32(0x116931),
        status_warn: HexColor::from_hex_u32(0x8f4107),
        status_danger: HexColor::from_hex_u32(0xa81818),
        series_1: HexColor::from_hex_u32(0xb45309),
        series_2: HexColor::from_hex_u32(0x7e22ce),
        series_3: HexColor::from_hex_u32(0x15803d),
        series_4: HexColor::from_hex_u32(0x0f766e),
        series_5: HexColor::from_hex_u32(0xbe185d),
        series_6: HexColor::from_hex_u32(0xc2410c),
        series_7: HexColor::from_hex_u32(0xb91c1c),
        series_8: HexColor::from_hex_u32(0xa16207),
    },
);

/// Canonical light theme 6/6: `nord-snow`.
pub const NORD_SNOW: ThemeDefinition = light_theme(
    "nord-snow",
    "Nord Snow",
    ThemePalette {
        bg_canvas: HexColor::from_hex_u32(0xeceff4),
        bg_surface: HexColor::from_hex_u32(0xf7f9fc),
        bg_elevated: HexColor::from_hex_u32(0xeaeef5),
        border_default: HexColor::from_hex_u32(0xcbd4e1),
        text_primary: HexColor::from_hex_u32(0x2e3440),
        text_secondary: HexColor::from_hex_u32(0x434c5e),
        text_muted: HexColor::from_hex_u32(0x525d70),
        accent_primary: HexColor::from_hex_u32(0x284b75),
        accent_secondary: HexColor::from_hex_u32(0x214f6b),
        status_safe: HexColor::from_hex_u32(0x24581e),
        status_warn: HexColor::from_hex_u32(0x784105),
        status_danger: HexColor::from_hex_u32(0x941e2a),
        series_1: HexColor::from_hex_u32(0x5e81ac),
        series_2: HexColor::from_hex_u32(0x8f5e88),
        series_3: HexColor::from_hex_u32(0x4f7a43),
        series_4: HexColor::from_hex_u32(0x3b8796),
        series_5: HexColor::from_hex_u32(0x6b5b95),
        series_6: HexColor::from_hex_u32(0xba6347),
        series_7: HexColor::from_hex_u32(0xbf4b56),
        series_8: HexColor::from_hex_u32(0xb87c1c),
    },
);

/// All 6 canonical light themes in spec order.
pub const LIGHT_THEMES: [ThemeDefinition; 6] = [
    IDLE_DAYLIGHT,
    FROSTED_QUARTZ,
    KIT_VIOLET_LIGHT,
    CATPPUCCIN_LATTE,
    WARM_PAPER,
    NORD_SNOW,
];
