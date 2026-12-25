//! Zero-allocation sRGB, RGBA, and `#rrggbb` color primitives.

use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::error::ThemeError;

/// Linear 8-bit sRGB color triplet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Rgb8 {
    /// Red channel (`0..=255`).
    pub r: u8,
    /// Green channel (`0..=255`).
    pub g: u8,
    /// Blue channel (`0..=255`).
    pub b: u8,
}

impl Rgb8 {
    /// Creates an `Rgb8` from channel values.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Creates an `Rgb8` from a `[r, g, b]` byte array.
    #[must_use]
    pub const fn from_array([r, g, b]: [u8; 3]) -> Self {
        Self { r, g, b }
    }

    /// Returns channels as `[r, g, b]`.
    #[must_use]
    pub const fn to_array(self) -> [u8; 3] {
        [self.r, self.g, self.b]
    }

    /// Attaches an 8-bit alpha channel to produce `Rgba8`.
    #[must_use]
    pub const fn with_alpha(self, a: u8) -> Rgba8 {
        Rgba8::from_rgb(self, a)
    }

    /// Returns channels as `[r, g, b, a]`.
    #[must_use]
    pub const fn to_rgba_array(self, a: u8) -> [u8; 4] {
        [self.r, self.g, self.b, a]
    }

    /// Returns premultiplied `[b, g, r, a]` suitable for Win32 layered surfaces.
    #[must_use]
    pub const fn to_bgra_premul(self, a: u8) -> [u8; 4] {
        let alpha = a as u32;
        let b = ((self.b as u32 * alpha + 127) / 255) as u8;
        let g = ((self.g as u32 * alpha + 127) / 255) as u8;
        let r = ((self.r as u32 * alpha + 127) / 255) as u8;
        [b, g, r, a]
    }

    /// Returns a Win32 GDI `COLORREF` (`0x00BBGGRR`).
    #[must_use]
    pub const fn to_colorref(self) -> u32 {
        (self.r as u32) | ((self.g as u32) << 8) | ((self.b as u32) << 16)
    }

    /// Wraps this color as a `HexColor`.
    #[must_use]
    pub const fn to_hex(self) -> HexColor {
        HexColor(self)
    }

    /// Linearly blends `self` with `other` using integer percentage `weight_pct` (`0..=100`)
    /// of `self` and `100 - weight_pct` of `other`.
    #[must_use]
    pub const fn blend(self, other: Self, weight_pct: u8) -> Self {
        let w = if weight_pct > 100 { 100 } else { weight_pct } as u32;
        let inv = 100 - w;
        let r = ((self.r as u32 * w + other.r as u32 * inv + 50) / 100) as u8;
        let g = ((self.g as u32 * w + other.g as u32 * inv + 50) / 100) as u8;
        let b = ((self.b as u32 * w + other.b as u32 * inv + 50) / 100) as u8;
        Self { r, g, b }
    }
}

macro_rules! impl_rgb_conv {
    ($ty:ty, $arr:ty, $tup:ty, $from_arr:ident, $to_arr:ident, $to_tup:expr) => {
        impl From<$arr> for $ty {
            fn from(v: $arr) -> Self {
                Self::$from_arr(v)
            }
        }
        impl From<$ty> for $arr {
            fn from(v: $ty) -> Self {
                v.$to_arr()
            }
        }
        impl From<$tup> for $ty {
            fn from(v: $tup) -> Self {
                Self::$from_arr(v.into())
            }
        }
        impl From<$ty> for $tup {
            fn from(v: $ty) -> Self {
                $to_tup(v)
            }
        }
    };
}
impl_rgb_conv!(
    Rgb8,
    [u8; 3],
    (u8, u8, u8),
    from_array,
    to_array,
    |v: Rgb8| (v.r, v.g, v.b)
);
impl_rgb_conv!(
    Rgba8,
    [u8; 4],
    (u8, u8, u8, u8),
    from_array,
    to_array,
    Rgba8::to_tuple
);

/// 8-bit sRGBA color quadruplet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct Rgba8 {
    /// Red channel (`0..=255`).
    pub r: u8,
    /// Green channel (`0..=255`).
    pub g: u8,
    /// Blue channel (`0..=255`).
    pub b: u8,
    /// Alpha channel (`0..=255`).
    pub a: u8,
}

impl Rgba8 {
    /// Creates an `Rgba8` from channel values.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Creates an `Rgba8` from an `Rgb8` and alpha value.
    #[must_use]
    pub const fn from_rgb(Rgb8 { r, g, b }: Rgb8, a: u8) -> Self {
        Self { r, g, b, a }
    }
    /// Creates an `Rgba8` from `[r, g, b, a]`.
    #[must_use]
    pub const fn from_array([r, g, b, a]: [u8; 4]) -> Self {
        Self { r, g, b, a }
    }

    /// Extracts the RGB channels without alpha.
    #[must_use]
    pub const fn rgb(self) -> Rgb8 {
        Rgb8::new(self.r, self.g, self.b)
    }

    /// Returns channels as `[r, g, b, a]`.
    #[must_use]
    pub const fn to_array(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// Returns channels as `(r, g, b, a)`.
    #[must_use]
    pub const fn to_tuple(self) -> (u8, u8, u8, u8) {
        (self.r, self.g, self.b, self.a)
    }

    /// Returns premultiplied `[b, g, r, a]`.
    #[must_use]
    pub const fn to_bgra_premul(self) -> [u8; 4] {
        self.rgb().to_bgra_premul(self.a)
    }
}

/// Canonical `#rrggbb` color backed by a `Copy` 3-byte `Rgb8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct HexColor(pub Rgb8);

impl HexColor {
    /// Pure black (`#000000`).
    pub const BLACK: Self = Self::from_rgb(0x00, 0x00, 0x00);
    /// Pure white (`#ffffff`).
    pub const WHITE: Self = Self::from_rgb(0xff, 0xff, 0xff);
    /// High-contrast dark ink (`#120d24`) used for light/bright accent fills.
    pub const DARK_INK: Self = Self::from_rgb(0x12, 0x0d, 0x24);

    /// Creates a `HexColor` from 8-bit RGB channels.
    #[must_use]
    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self(Rgb8::new(r, g, b))
    }

    /// Creates a `HexColor` from an `Rgb8`.
    #[must_use]
    pub const fn from_rgb8(rgb: Rgb8) -> Self {
        Self(rgb)
    }

    /// Creates a `HexColor` from a packed `0xRRGGBB` literal.
    #[must_use]
    pub const fn from_hex_u32(value: u32) -> Self {
        Self::from_rgb(
            ((value >> 16) & 0xff) as u8,
            ((value >> 8) & 0xff) as u8,
            (value & 0xff) as u8,
        )
    }

    /// Parses an exact 7-byte `#rrggbb` string (case-insensitive ASCII hex).
    pub fn parse(input: &str) -> Result<Self, ThemeError> {
        let bytes = input.as_bytes();
        let err = || ThemeError::InvalidHexColor {
            input: input.to_string(),
        };
        if bytes.len() != 7 || bytes[0] != b'#' {
            return Err(err());
        }
        let r = parse_hex_byte(bytes[1], bytes[2]).ok_or_else(err)?;
        let g = parse_hex_byte(bytes[3], bytes[4]).ok_or_else(err)?;
        let b = parse_hex_byte(bytes[5], bytes[6]).ok_or_else(err)?;
        Ok(Self::from_rgb(r, g, b))
    }

    /// Returns the underlying `Rgb8`.
    #[must_use]
    pub const fn as_rgb(&self) -> Rgb8 {
        self.0
    }

    /// Returns `[r, g, b]` with zero allocation.
    #[must_use]
    pub const fn as_rgb_array(&self) -> [u8; 3] {
        self.0.to_array()
    }

    /// Returns `Rgba8` with the given alpha channel.
    #[must_use]
    pub const fn as_rgba(&self, alpha: u8) -> Rgba8 {
        self.0.with_alpha(alpha)
    }

    /// Returns `[r, g, b, alpha]` with zero allocation.
    #[must_use]
    pub const fn as_rgba_array(&self, alpha: u8) -> [u8; 4] {
        self.0.to_rgba_array(alpha)
    }

    /// Returns `(r, g, b, alpha)` with zero allocation.
    #[must_use]
    pub const fn as_rgba_tuple(&self, alpha: u8) -> (u8, u8, u8, u8) {
        (self.0.r, self.0.g, self.0.b, alpha)
    }

    /// Returns premultiplied `[b, g, r, alpha]` with zero allocation.
    #[must_use]
    pub const fn as_bgra_premul(&self, alpha: u8) -> [u8; 4] {
        self.0.to_bgra_premul(alpha)
    }

    /// Returns a Win32 GDI `COLORREF` (`0x00BBGGRR`).
    #[must_use]
    pub const fn to_colorref(self) -> u32 {
        self.0.to_colorref()
    }

    /// Formats `#rrggbb` into a lowercase 7-byte stack buffer with zero allocation.
    #[must_use]
    pub const fn as_hex_array(&self) -> [u8; 7] {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        [
            b'#',
            HEX[(self.0.r >> 4) as usize],
            HEX[(self.0.r & 0x0f) as usize],
            HEX[(self.0.g >> 4) as usize],
            HEX[(self.0.g & 0x0f) as usize],
            HEX[(self.0.b >> 4) as usize],
            HEX[(self.0.b & 0x0f) as usize],
        ]
    }

    /// Allocates a lowercase `#rrggbb` `String`.
    #[must_use]
    pub fn to_hex_string(&self) -> String {
        let buf = self.as_hex_array();
        match core::str::from_utf8(&buf) {
            Ok(s) => s.to_string(),
            Err(_) => String::from("#000000"),
        }
    }
}

impl fmt::Display for HexColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let buf = self.as_hex_array();
        match core::str::from_utf8(&buf) {
            Ok(s) => f.write_str(s),
            Err(_) => f.write_str("#000000"),
        }
    }
}

impl FromStr for HexColor {
    type Err = ThemeError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}
impl From<Rgb8> for HexColor {
    fn from(v: Rgb8) -> Self {
        Self(v)
    }
}
impl From<HexColor> for Rgb8 {
    fn from(v: HexColor) -> Self {
        v.0
    }
}
impl From<[u8; 3]> for HexColor {
    fn from(v: [u8; 3]) -> Self {
        Self(Rgb8::from_array(v))
    }
}
impl From<HexColor> for [u8; 3] {
    fn from(v: HexColor) -> Self {
        v.as_rgb_array()
    }
}

impl Serialize for HexColor {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let buf = self.as_hex_array();
        let text = core::str::from_utf8(&buf).unwrap_or("#000000");
        serializer.serialize_str(text)
    }
}

impl<'de> Deserialize<'de> for HexColor {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct HexColorVisitor;

        impl de::Visitor<'_> for HexColorVisitor {
            type Value = HexColor;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a '#rrggbb' hex color string")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                HexColor::parse(v).map_err(de::Error::custom)
            }
        }

        deserializer.deserialize_str(HexColorVisitor)
    }
}

const fn parse_hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

const fn parse_hex_byte(hi: u8, lo: u8) -> Option<u8> {
    match (parse_hex_nibble(hi), parse_hex_nibble(lo)) {
        (Some(h), Some(l)) => Some((h << 4) | l),
        _ => None,
    }
}
