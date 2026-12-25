//! Structured error types for `idle-theme-core`.

use thiserror::Error;

/// Error returned by color parsing, ID validation, registry mutations, or JSON helpers.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum ThemeError {
    /// Hex color string was not an exact `#rrggbb` value.
    #[error("invalid hex color '{input}': expected '#rrggbb'")]
    InvalidHexColor {
        /// Raw input string that failed parsing.
        input: String,
    },

    /// Theme ID failed validation (`1..=64` ASCII `[a-z0-9_-]`).
    #[error("invalid theme id '{input}': expected 1..=64 ASCII [a-z0-9_-] characters")]
    InvalidThemeId {
        /// Raw theme ID string.
        input: String,
    },

    /// Requested theme ID was not found in the registry.
    #[error("theme not found: '{id}'")]
    ThemeNotFound {
        /// Missing theme ID.
        id: String,
    },

    /// Attempted to overwrite or remove a locked built-in theme.
    #[error("built-in theme '{id}' is immutable")]
    BuiltinThemeImmutable {
        /// Protected built-in theme ID.
        id: String,
    },

    /// Attempted to register a custom theme with an ID that already exists.
    #[error("theme id already exists: '{id}'")]
    DuplicateThemeId {
        /// Conflicting theme ID.
        id: String,
    },

    /// Accent swatch identifier or legacy hex did not match a known preset.
    #[error("unknown accent swatch: '{id}'")]
    UnknownSwatchId {
        /// Unrecognized swatch identifier.
        id: String,
    },

    /// UI font scale percentage fell outside the supported `85..=135` range.
    #[error("invalid font scale {value}%: expected 85..=135")]
    InvalidFontScale {
        /// Out-of-range font scale value.
        value: u16,
    },

    /// JSON serialization or deserialization failure (`json` feature).
    #[cfg(feature = "json")]
    #[error("json error: {message}")]
    Json {
        /// Human-readable error message from `serde_json`.
        message: String,
    },
}

#[cfg(feature = "json")]
impl From<serde_json::Error> for ThemeError {
    fn from(err: serde_json::Error) -> Self {
        Self::Json {
            message: err.to_string(),
        }
    }
}
