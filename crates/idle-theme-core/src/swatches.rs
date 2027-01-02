//! Polarity-aware canonical accent swatches (11 curated pairs) and legacy mapping.

use core::fmt;

use serde::{Deserialize, Serialize};

use crate::color::HexColor;
use crate::config::ThemeKind;

/// Canonical identifier for the 11 polarity-aware accent swatches.
///
/// Retains both `MintFrost` (from `idle-market`) and `LimeSpark` (from `idle-sync`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AccentSwatchId {
    /// Electric teal (`#2dd4bf` dark / `#0d5650` light).
    ElectricTeal,
    /// Emerald (`#34d399` dark / `#045d43` light).
    ObsidianEmerald,
    /// Sapphire (`#6cb4ff` dark / `#1e40af` light).
    SapphireIce,
    /// Soft lavender (`#c4b5fd` dark / `#5b21b6` light).
    SoftLavender,
    /// Aurora rose (`#f98ca5` dark / `#9f1239` light).
    AuroraRose,
    /// Amber gold (`#fbbf24` dark / `#78430b` light).
    AmberGold,
    /// Cyan pulse (`#38bdf8` dark / `#035388` light).
    CyanPulse,
    /// Coral flame (`#fb923c` dark / `#92300f` light).
    CoralFlame,
    /// Orchid (`#e879f9` dark / `#86198f` light).
    OrchidViolet,
    /// Mint frost (`#5eead4` dark / `#0d5550` light).
    MintFrost,
    /// Lime spark (`#a3e635` dark / `#365314` light).
    LimeSpark,
}

impl AccentSwatchId {
    /// Returns the canonical kebab-case identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ElectricTeal => "electric-teal",
            Self::ObsidianEmerald => "obsidian-emerald",
            Self::SapphireIce => "sapphire-ice",
            Self::SoftLavender => "soft-lavender",
            Self::AuroraRose => "aurora-rose",
            Self::AmberGold => "amber-gold",
            Self::CyanPulse => "cyan-pulse",
            Self::CoralFlame => "coral-flame",
            Self::OrchidViolet => "orchid-violet",
            Self::MintFrost => "mint-frost",
            Self::LimeSpark => "lime-spark",
        }
    }

    /// Parses an exact canonical kebab-case swatch identifier.
    #[must_use]
    pub fn from_canonical_str(id: &str) -> Option<Self> {
        match id {
            "electric-teal" => Some(Self::ElectricTeal),
            "obsidian-emerald" => Some(Self::ObsidianEmerald),
            "sapphire-ice" => Some(Self::SapphireIce),
            "soft-lavender" => Some(Self::SoftLavender),
            "aurora-rose" => Some(Self::AuroraRose),
            "amber-gold" => Some(Self::AmberGold),
            "cyan-pulse" => Some(Self::CyanPulse),
            "coral-flame" => Some(Self::CoralFlame),
            "orchid-violet" => Some(Self::OrchidViolet),
            "mint-frost" => Some(Self::MintFrost),
            "lime-spark" => Some(Self::LimeSpark),
            _ => None,
        }
    }

    /// Returns the full metadata definition for this swatch.
    #[must_use]
    pub const fn swatch(self) -> &'static AccentSwatch {
        let idx = match self {
            Self::ElectricTeal => 0,
            Self::ObsidianEmerald => 1,
            Self::SapphireIce => 2,
            Self::SoftLavender => 3,
            Self::AuroraRose => 4,
            Self::AmberGold => 5,
            Self::CyanPulse => 6,
            Self::CoralFlame => 7,
            Self::OrchidViolet => 8,
            Self::MintFrost => 9,
            Self::LimeSpark => 10,
        };
        &BUILTIN_SWATCHES[idx]
    }
}

impl fmt::Display for AccentSwatchId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Polarity-aware accent swatch definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AccentSwatch {
    /// Canonical swatch ID.
    pub id: AccentSwatchId,
    /// Human-readable swatch name.
    pub name: &'static str,
    /// Hex value used on dark themes.
    pub dark_hex: HexColor,
    /// Hex value used on light themes.
    pub light_hex: HexColor,
}

impl AccentSwatch {
    /// Returns the hex color matching the given theme polarity.
    #[must_use]
    pub const fn color_for_kind(&self, kind: ThemeKind) -> HexColor {
        match kind {
            ThemeKind::Dark => self.dark_hex,
            ThemeKind::Light => self.light_hex,
        }
    }
}

/// All 11 canonical polarity-aware accent swatches in spec order.
pub const BUILTIN_SWATCHES: [AccentSwatch; 11] = [
    AccentSwatch {
        id: AccentSwatchId::ElectricTeal,
        name: "Electric Teal",
        dark_hex: HexColor::from_hex_u32(0x2dd4bf),
        light_hex: HexColor::from_hex_u32(0x0d5650),
    },
    AccentSwatch {
        id: AccentSwatchId::ObsidianEmerald,
        name: "Emerald",
        dark_hex: HexColor::from_hex_u32(0x34d399),
        light_hex: HexColor::from_hex_u32(0x045d43),
    },
    AccentSwatch {
        id: AccentSwatchId::SapphireIce,
        name: "Sapphire",
        dark_hex: HexColor::from_hex_u32(0x6cb4ff),
        light_hex: HexColor::from_hex_u32(0x1e40af),
    },
    AccentSwatch {
        id: AccentSwatchId::SoftLavender,
        name: "Soft Lavender",
        dark_hex: HexColor::from_hex_u32(0xc4b5fd),
        light_hex: HexColor::from_hex_u32(0x5b21b6),
    },
    AccentSwatch {
        id: AccentSwatchId::AuroraRose,
        name: "Aurora Rose",
        dark_hex: HexColor::from_hex_u32(0xf98ca5),
        light_hex: HexColor::from_hex_u32(0x9f1239),
    },
    AccentSwatch {
        id: AccentSwatchId::AmberGold,
        name: "Amber Gold",
        dark_hex: HexColor::from_hex_u32(0xfbbf24),
        light_hex: HexColor::from_hex_u32(0x78430b),
    },
    AccentSwatch {
        id: AccentSwatchId::CyanPulse,
        name: "Cyan Pulse",
        dark_hex: HexColor::from_hex_u32(0x38bdf8),
        light_hex: HexColor::from_hex_u32(0x035388),
    },
    AccentSwatch {
        id: AccentSwatchId::CoralFlame,
        name: "Coral Flame",
        dark_hex: HexColor::from_hex_u32(0xfb923c),
        light_hex: HexColor::from_hex_u32(0x92300f),
    },
    AccentSwatch {
        id: AccentSwatchId::OrchidViolet,
        name: "Orchid",
        dark_hex: HexColor::from_hex_u32(0xe879f9),
        light_hex: HexColor::from_hex_u32(0x86198f),
    },
    AccentSwatch {
        id: AccentSwatchId::MintFrost,
        name: "Mint Frost",
        dark_hex: HexColor::from_hex_u32(0x5eead4),
        light_hex: HexColor::from_hex_u32(0x0d5550),
    },
    AccentSwatch {
        id: AccentSwatchId::LimeSpark,
        name: "Lime Spark",
        dark_hex: HexColor::from_hex_u32(0xa3e635),
        light_hex: HexColor::from_hex_u32(0x365314),
    },
];

/// Finds a built-in swatch by canonical ID, legacy `idle-resource` ID, or legacy hex.
#[must_use]
pub fn find_swatch(id: &str) -> Option<&'static AccentSwatch> {
    resolve_swatch_id(id).map(AccentSwatchId::swatch)
}

/// Resolves a canonical swatch ID, legacy `idle-resource` ID, or legacy single hex.
#[must_use]
pub fn resolve_swatch_id(input: &str) -> Option<AccentSwatchId> {
    let trimmed = input.trim();
    AccentSwatchId::from_canonical_str(trimmed).or_else(|| resolve_legacy_swatch(trimmed))
}

/// Maps all 8 legacy `idle-resource` single-hex preset IDs and hex strings to canonical IDs.
#[must_use]
pub fn resolve_legacy_swatch(input: &str) -> Option<AccentSwatchId> {
    const LEGACY_MAP: &[(&str, AccentSwatchId)] = &[
        ("electric-sky", AccentSwatchId::CyanPulse),
        ("#38bdf8", AccentSwatchId::CyanPulse),
        ("emerald", AccentSwatchId::ObsidianEmerald),
        ("#10b981", AccentSwatchId::ObsidianEmerald),
        ("violet", AccentSwatchId::SoftLavender),
        ("#8b5cf6", AccentSwatchId::SoftLavender),
        ("amber-gold", AccentSwatchId::AmberGold),
        ("#f59e0b", AccentSwatchId::AmberGold),
        ("rose", AccentSwatchId::AuroraRose),
        ("#f43f5e", AccentSwatchId::AuroraRose),
        ("cyan", AccentSwatchId::ElectricTeal),
        ("#06b6d4", AccentSwatchId::ElectricTeal),
        ("tangerine", AccentSwatchId::CoralFlame),
        ("#f97316", AccentSwatchId::CoralFlame),
        ("cobalt", AccentSwatchId::SapphireIce),
        ("#3b82f6", AccentSwatchId::SapphireIce),
    ];
    let trimmed = input.trim();
    LEGACY_MAP
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(trimmed))
        .map(|(_, id)| *id)
}

/// Maps a legacy `idle-resource` `HexColor` value to its canonical polarity-aware swatch ID.
#[must_use]
pub const fn resolve_legacy_swatch_hex(hex: HexColor) -> Option<AccentSwatchId> {
    match hex.as_rgb_array() {
        [0x38, 0xbd, 0xf8] => Some(AccentSwatchId::CyanPulse),
        [0x10, 0xb9, 0x81] => Some(AccentSwatchId::ObsidianEmerald),
        [0x8b, 0x5c, 0xf6] => Some(AccentSwatchId::SoftLavender),
        [0xf5, 0x9e, 0x0b] => Some(AccentSwatchId::AmberGold),
        [0xf4, 0x3f, 0x5e] => Some(AccentSwatchId::AuroraRose),
        [0x06, 0xb6, 0xd4] => Some(AccentSwatchId::ElectricTeal),
        [0xf9, 0x73, 0x16] => Some(AccentSwatchId::CoralFlame),
        [0x3b, 0x82, 0xf6] => Some(AccentSwatchId::SapphireIce),
        _ => None,
    }
}
