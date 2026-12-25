//! Validated theme IDs, legacy aliases, built-in catalog, and custom theme registry.

use core::fmt;
use core::str::FromStr;
use std::borrow::Cow;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::config::ThemeKind;
#[cfg(feature = "json")]
use crate::config::{AppThemeDefaults, LegacyOrCanonicalTheme, ThemeConfig};
use crate::error::ThemeError;
use crate::palette::{ThemeDefinition, ThemePalette};
use crate::palettes_dark::{
    AMBER_TERMINAL, AURORA_ROSE, CATPPUCCIN_MOCHA, IDLE_MIDNIGHT, KIT_VIOLET_DARK, MIDNIGHT_COBALT,
    NORD_FROST, OBSIDIAN_EMERALD, OLED_STEALTH, TOKYO_NIGHT,
};
use crate::palettes_light::{
    CATPPUCCIN_LATTE, FROSTED_QUARTZ, IDLE_DAYLIGHT, KIT_VIOLET_LIGHT, NORD_SNOW, WARM_PAPER,
};

/// Canonical default dark theme identifier.
pub const DEFAULT_DARK_THEME_ID: &str = "idle-midnight";
/// Canonical default light theme identifier.
pub const DEFAULT_LIGHT_THEME_ID: &str = "idle-daylight";

/// All 16 canonical built-in themes (10 dark followed by 6 light).
pub static BUILTIN_THEMES: [ThemeDefinition; 16] = [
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
    IDLE_DAYLIGHT,
    FROSTED_QUARTZ,
    KIT_VIOLET_LIGHT,
    CATPPUCCIN_LATTE,
    WARM_PAPER,
    NORD_SNOW,
];

/// Validates that a theme ID is `1..=64` ASCII bytes in `[a-z0-9_-]`.
pub fn validate_theme_id(input: &str) -> Result<(), ThemeError> {
    let bytes = input.as_bytes();
    let valid = !bytes.is_empty()
        && bytes.len() <= 64
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-' || *b == b'_');
    if valid {
        Ok(())
    } else {
        Err(ThemeError::InvalidThemeId {
            input: input.to_string(),
        })
    }
}

/// Converts an arbitrary display name into a valid kebab-case `ThemeId`.
pub fn slugify_theme_id(name: &str) -> Result<ThemeId, ThemeError> {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if ch == '_' {
            out.push('_');
            last_dash = false;
        } else if !out.is_empty() && !last_dash {
            out.push('-');
            last_dash = true;
        }
        if out.len() == 64 {
            break;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    ThemeId::new(out)
}

/// Resolves legacy theme aliases (`"dark" -> "idle-midnight"`, `"light" -> "idle-daylight"`).
#[must_use]
pub fn resolve_theme_alias(id: &str) -> &str {
    let trimmed = id.trim();
    match trimmed {
        "dark" => DEFAULT_DARK_THEME_ID,
        "light" => DEFAULT_LIGHT_THEME_ID,
        other => other,
    }
}

/// Returns the immutable slice of all 16 canonical built-in themes.
#[must_use]
pub const fn builtin_themes() -> &'static [ThemeDefinition; 16] {
    &BUILTIN_THEMES
}

/// Finds a built-in theme by canonical ID or legacy alias (`"dark"`, `"light"`).
#[must_use]
pub fn find_builtin_theme(id: &str) -> Option<&'static ThemeDefinition> {
    let resolved = resolve_theme_alias(id);
    BUILTIN_THEMES.iter().find(|t| t.id.as_str() == resolved)
}

/// Validated theme identifier (`1..=64` ASCII `[a-z0-9_-]`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ThemeId(Cow<'static, str>);

impl ThemeId {
    /// Internal zero-cost constructor for static built-in theme definitions.
    #[must_use]
    pub(crate) const fn from_static(id: &'static str) -> Self {
        Self(Cow::Borrowed(id))
    }

    /// Creates a validated owned `ThemeId`.
    pub fn new(id: impl Into<String>) -> Result<Self, ThemeError> {
        let owned = id.into();
        validate_theme_id(&owned)?;
        Ok(Self(Cow::Owned(owned)))
    }

    /// Parses and validates a borrowed theme ID string.
    pub fn parse(id: &str) -> Result<Self, ThemeError> {
        validate_theme_id(id)?;
        Ok(Self(Cow::Owned(id.to_string())))
    }

    /// Borrows the underlying identifier string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl AsRef<str> for ThemeId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for ThemeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ThemeId {
    type Err = ThemeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl Serialize for ThemeId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ThemeId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ThemeIdVisitor;

        impl de::Visitor<'_> for ThemeIdVisitor {
            type Value = ThemeId;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a valid theme id matching [a-z0-9_-]{1,64}")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                ThemeId::parse(v).map_err(de::Error::custom)
            }
        }

        deserializer.deserialize_str(ThemeIdVisitor)
    }
}

/// Registry holding zero-allocation references to built-in themes plus user custom themes.
#[derive(Debug, Clone, Default)]
pub struct ThemeRegistry {
    custom: Vec<ThemeDefinition>,
}

impl ThemeRegistry {
    /// Creates a registry containing all 16 built-in themes and no custom themes.
    #[must_use]
    pub const fn new() -> Self {
        Self { custom: Vec::new() }
    }

    /// Returns all 16 locked built-in themes.
    #[must_use]
    pub const fn builtin_themes(&self) -> &'static [ThemeDefinition; 16] {
        &BUILTIN_THEMES
    }

    /// Returns user-defined custom themes.
    #[must_use]
    pub fn custom_themes(&self) -> &[ThemeDefinition] {
        &self.custom
    }

    /// Iterates over all themes (built-in first, then custom).
    pub fn all_themes(&self) -> impl Iterator<Item = &ThemeDefinition> {
        BUILTIN_THEMES.iter().chain(self.custom.iter())
    }

    /// Looks up a theme by canonical ID or legacy alias (`"dark"`, `"light"`).
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&ThemeDefinition> {
        let resolved = resolve_theme_alias(id);
        BUILTIN_THEMES
            .iter()
            .find(|t| t.id.as_str() == resolved)
            .or_else(|| self.custom.iter().find(|t| t.id.as_str() == resolved))
    }

    /// Looks up a theme matching `kind`, falling back to the canonical default for `kind`.
    #[must_use]
    pub fn get_by_kind_or_default(&self, id: &str, kind: ThemeKind) -> &ThemeDefinition {
        if let Some(found) = self.get(id)
            && found.kind == kind
        {
            return found;
        }
        let fallback_id = match kind {
            ThemeKind::Dark => DEFAULT_DARK_THEME_ID,
            ThemeKind::Light => DEFAULT_LIGHT_THEME_ID,
        };
        BUILTIN_THEMES
            .iter()
            .find(|t| t.id.as_str() == fallback_id)
            .unwrap_or(&BUILTIN_THEMES[0])
    }

    /// Registers a new custom theme, rejecting built-in or duplicate IDs.
    pub fn register_custom(&mut self, mut def: ThemeDefinition) -> Result<(), ThemeError> {
        validate_theme_id(def.id.as_str())?;
        if find_builtin_theme(def.id.as_str()).is_some() {
            return Err(ThemeError::BuiltinThemeImmutable {
                id: def.id.to_string(),
            });
        }
        if self.custom.iter().any(|t| t.id == def.id) {
            return Err(ThemeError::DuplicateThemeId {
                id: def.id.to_string(),
            });
        }
        def.is_builtin = false;
        self.custom.push(def);
        Ok(())
    }

    /// Inserts or replaces a custom theme, rejecting built-in IDs.
    pub fn upsert_custom(&mut self, mut def: ThemeDefinition) -> Result<(), ThemeError> {
        validate_theme_id(def.id.as_str())?;
        if find_builtin_theme(def.id.as_str()).is_some() {
            return Err(ThemeError::BuiltinThemeImmutable {
                id: def.id.to_string(),
            });
        }
        def.is_builtin = false;
        if let Some(existing) = self.custom.iter_mut().find(|t| t.id == def.id) {
            *existing = def;
        } else {
            self.custom.push(def);
        }
        Ok(())
    }

    /// Removes a custom theme by ID, rejecting built-in or missing IDs.
    pub fn remove_custom(&mut self, id: &str) -> Result<ThemeDefinition, ThemeError> {
        if find_builtin_theme(id).is_some() {
            return Err(ThemeError::BuiltinThemeImmutable { id: id.to_string() });
        }
        let pos = self
            .custom
            .iter()
            .position(|t| t.id.as_str() == id)
            .ok_or_else(|| ThemeError::ThemeNotFound { id: id.to_string() })?;
        Ok(self.custom.remove(pos))
    }

    /// Duplicates an existing theme under a new custom ID and display name.
    pub fn duplicate_as_custom(
        &mut self,
        source_id: &str,
        new_id: ThemeId,
        new_name: impl Into<String>,
    ) -> Result<ThemeDefinition, ThemeError> {
        let source = self
            .get(source_id)
            .ok_or_else(|| ThemeError::ThemeNotFound {
                id: source_id.to_string(),
            })?;
        let copy = ThemeDefinition {
            id: new_id,
            name: Cow::Owned(new_name.into()),
            kind: source.kind,
            palette: source.palette,
            is_builtin: false,
        };
        self.register_custom(copy.clone())?;
        Ok(copy)
    }

    /// Replaces the palette of an existing custom theme.
    pub fn update_custom_palette(
        &mut self,
        id: &str,
        palette: ThemePalette,
    ) -> Result<(), ThemeError> {
        if find_builtin_theme(id).is_some() {
            return Err(ThemeError::BuiltinThemeImmutable { id: id.to_string() });
        }
        let target = self
            .custom
            .iter_mut()
            .find(|t| t.id.as_str() == id)
            .ok_or_else(|| ThemeError::ThemeNotFound { id: id.to_string() })?;
        target.palette = palette;
        Ok(())
    }

    /// Imports a custom theme JSON payload into the registry (`json` feature).
    #[cfg(feature = "json")]
    pub fn import_custom_json(&mut self, json: &str) -> Result<ThemeDefinition, ThemeError> {
        let mut def = ThemeDefinition::from_json_str(json)?;
        def.is_builtin = false;
        self.upsert_custom(def.clone())?;
        Ok(def)
    }

    /// Exports any theme in the registry as pretty JSON (`json` feature).
    #[cfg(feature = "json")]
    pub fn export_theme_json(&self, id: &str) -> Result<String, ThemeError> {
        let def = self
            .get(id)
            .ok_or_else(|| ThemeError::ThemeNotFound { id: id.to_string() })?;
        def.to_json_pretty()
    }
}

/// Deserializes a legacy flat `"dark"`/`"light"` string or canonical `ThemeConfig` JSON (`json` feature).
#[cfg(feature = "json")]
pub fn load_config_json(json: &str, defaults: AppThemeDefaults) -> Result<ThemeConfig, ThemeError> {
    let parsed: LegacyOrCanonicalTheme = serde_json::from_str(json)?;
    Ok(parsed.into_theme_config(defaults))
}

/// Serializes a canonical `ThemeConfig` as pretty-printed JSON (`json` feature).
#[cfg(feature = "json")]
pub fn save_config_json(config: &ThemeConfig) -> Result<String, ThemeError> {
    let out = serde_json::to_string_pretty(config)?;
    Ok(out)
}
