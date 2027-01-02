//! `.idle-theme-check.toml` configuration schema, discovery, and allowlist predicates.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::cargo_deps::CargoDepsConfig;
use crate::glob::{matches_any_glob, normalize_pattern};
use crate::model::{CheckError, LintRuleId, Severity};

/// Primary configuration filename checked first under `--root`.
pub const PRIMARY_CONFIG_FILE: &str = ".idle-theme-check.toml";
/// Fallback configuration filename when the dotfile is absent.
pub const FALLBACK_CONFIG_FILE: &str = "idle-theme-check.toml";

/// Migration stage controlling `IT009` (legacy unprefixed variables).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LegacyStage {
    /// Phase 4 Stage A: emit `IT009` as a warning.
    #[serde(alias = "a")]
    Compat,
    /// Phase 4 Stage B+: emit `IT009` as an error.
    #[default]
    #[serde(alias = "b")]
    Strict,
}

/// Optional per-rule severity override under `[rules]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleSeverityOverride {
    Error,
    #[serde(alias = "warning")]
    Warn,
    #[serde(alias = "allow", alias = "ignore")]
    Off,
}

/// Configurable file line-count caps enforced by `IT012`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MaxLinesConfig {
    pub css: usize,
    pub rs_main: usize,
    pub rs_mod: usize,
    pub rs: usize,
    pub rs_test: usize,
}

impl Default for MaxLinesConfig {
    fn default() -> Self {
        Self {
            css: 350,
            rs_main: 120,
            rs_mod: 120,
            rs: 400,
            rs_test: 600,
        }
    }
}

fn default_schema_version() -> u32 {
    1
}

fn default_app_id() -> String {
    "idle-theme".to_string()
}

fn default_ignore_globs() -> Vec<String> {
    vec![
        "target/**".to_string(),
        ".git/**".to_string(),
        "node_modules/**".to_string(),
    ]
}

/// Complete configuration loaded from `.idle-theme-check.toml` (or `idle-theme-check.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LintConfig {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default = "default_app_id")]
    pub app_id: String,
    pub legacy_stage: LegacyStage,
    pub scan_paths: Vec<String>,
    #[serde(default = "default_ignore_globs")]
    pub ignore_globs: Vec<String>,
    pub allow_color_files: Vec<String>,
    pub allow_token_files: Vec<String>,
    pub allow_domain_files: Vec<String>,
    pub allow_layout_files: Vec<String>,
    pub allow_svg_files: Vec<String>,
    pub allow_unicode_patterns: Vec<String>,
    pub allow_native_title_files: Vec<String>,
    pub allow_external_url_files: Vec<String>,
    pub allow_unsafe_files: Vec<String>,
    pub allow_local_path_files: Vec<String>,
    pub allow_vars: Vec<String>,
    pub allow_var_prefixes: Vec<String>,
    #[serde(default)]
    pub allow_long_files: Vec<String>,
    pub rules: BTreeMap<LintRuleId, RuleSeverityOverride>,
    pub max_lines: MaxLinesConfig,
    #[serde(default)]
    pub cargo_deps: CargoDepsConfig,
}

impl Default for LintConfig {
    fn default() -> Self {
        Self {
            schema_version: default_schema_version(),
            app_id: default_app_id(),
            legacy_stage: LegacyStage::Strict,
            scan_paths: Vec::new(),
            ignore_globs: default_ignore_globs(),
            allow_color_files: Vec::new(),
            allow_token_files: Vec::new(),
            allow_domain_files: Vec::new(),
            allow_layout_files: Vec::new(),
            allow_svg_files: Vec::new(),
            allow_unicode_patterns: Vec::new(),
            allow_native_title_files: Vec::new(),
            allow_external_url_files: Vec::new(),
            allow_unsafe_files: Vec::new(),
            allow_local_path_files: Vec::new(),
            allow_vars: Vec::new(),
            allow_var_prefixes: Vec::new(),
            allow_long_files: Vec::new(),
            rules: BTreeMap::new(),
            max_lines: MaxLinesConfig::default(),
            cargo_deps: CargoDepsConfig::default(),
        }
    }
}

/// Discovers `.idle-theme-check.toml` first, then falls back to `idle-theme-check.toml`.
#[must_use]
pub fn discover_config_path(root: &Path) -> Option<PathBuf> {
    let primary = root.join(PRIMARY_CONFIG_FILE);
    if primary.is_file() {
        return Some(primary);
    }
    let fallback = root.join(FALLBACK_CONFIG_FILE);
    if fallback.is_file() {
        return Some(fallback);
    }
    None
}

impl LintConfig {
    /// Parses a TOML configuration string and validates `schema_version == 1`.
    pub fn from_toml_str(input: &str) -> Result<Self, CheckError> {
        let cfg: Self = toml::from_str(input).map_err(|err| CheckError::ConfigParse {
            path: "<memory>".to_string(),
            message: err.to_string(),
        })?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads config from `explicit` if supplied, otherwise auto-discovers under `root`.
    pub fn load_for_root(root: &Path, explicit: Option<&Path>) -> Result<Self, CheckError> {
        let path_opt = match explicit {
            Some(p) if p.is_absolute() => Some(p.to_path_buf()),
            Some(p) => Some(root.join(p)),
            None => discover_config_path(root),
        };
        let Some(path) = path_opt else {
            return Ok(Self::default());
        };
        let content = fs::read_to_string(&path).map_err(|source| CheckError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let cfg: Self = toml::from_str(&content).map_err(|err| CheckError::ConfigParse {
            path: path.display().to_string(),
            message: err.to_string(),
        })?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Validates config schema version and strict exact-path rules for `allow_long_files`.
    pub fn validate(&self) -> Result<(), CheckError> {
        if self.schema_version != 1 {
            return Err(CheckError::UnsupportedSchemaVersion {
                found: self.schema_version,
            });
        }
        for entry in &self.allow_long_files {
            validate_exact_rel_file_path(entry)?;
        }
        self.cargo_deps.validate()?;
        Ok(())
    }

    /// Returns `true` when `rel_path` matches an exact normalized entry in `allow_long_files`.
    #[must_use]
    pub fn is_long_file_allowed(&self, rel_path: &str) -> bool {
        let norm = normalize_pattern(rel_path);
        self.allow_long_files
            .iter()
            .any(|allowed| normalize_pattern(allowed) == norm)
    }

    /// Returns `true` when `rel_path` is allowlisted as a token definition file.
    #[must_use]
    pub fn is_token_file(&self, rel_path: &str) -> bool {
        matches_any_glob(&self.allow_token_files, rel_path)
    }

    /// Returns `true` when `rel_path` is allowlisted as a domain extension file.
    #[must_use]
    pub fn is_domain_allowed(&self, rel_path: &str) -> bool {
        matches_any_glob(&self.allow_domain_files, rel_path)
    }

    /// Returns `true` when raw color literals are permitted inside `rel_path`.
    #[must_use]
    pub fn is_color_allowed(&self, rel_path: &str) -> bool {
        matches_any_glob(&self.allow_color_files, rel_path)
            || self.is_token_file(rel_path)
            || self.is_domain_allowed(rel_path)
    }

    /// Returns `true` when raw layout dimensions are permitted inside `rel_path`.
    #[must_use]
    pub fn is_layout_allowed(&self, rel_path: &str) -> bool {
        matches_any_glob(&self.allow_layout_files, rel_path) || self.is_token_file(rel_path)
    }

    /// Returns `true` when `var_name` matches `allow_vars` or `allow_var_prefixes`.
    #[must_use]
    pub fn is_var_allowed(&self, var_name: &str) -> bool {
        self.allow_vars.iter().any(|allowed| allowed == var_name)
            || self
                .allow_var_prefixes
                .iter()
                .any(|prefix| var_name.starts_with(prefix.as_str()))
    }

    /// Resolves the effective severity for `rule` after applying `[rules]` overrides.
    #[must_use]
    pub fn effective_severity(&self, rule: LintRuleId, default_sev: Severity) -> Option<Severity> {
        match self.rules.get(&rule) {
            Some(RuleSeverityOverride::Error) => Some(Severity::Error),
            Some(RuleSeverityOverride::Warn) => Some(Severity::Warning),
            Some(RuleSeverityOverride::Off) => None,
            None => Some(default_sev),
        }
    }
}

fn validate_exact_rel_file_path(entry: &str) -> Result<(), CheckError> {
    let err = |message: String| CheckError::InvalidConfig {
        field: "allow_long_files".to_string(),
        message,
    };
    let trimmed = entry.trim();
    if trimmed.is_empty() {
        return Err(err("entries must not be empty".to_string()));
    }
    if let Some(meta) = trimmed
        .chars()
        .find(|ch| matches!(ch, '*' | '?' | '[' | ']' | '{' | '}'))
    {
        return Err(err(format!(
            "wildcard/glob character '{meta}' is forbidden in '{trimmed}'; list exact repo-relative file paths only"
        )));
    }
    let bytes = trimmed.as_bytes();
    let has_drive_prefix = bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    if trimmed.starts_with('/') || trimmed.starts_with('\\') || has_drive_prefix {
        return Err(err(format!(
            "absolute path '{trimmed}' is forbidden; use a repo-relative file path"
        )));
    }
    if trimmed.ends_with('/') || trimmed.ends_with('\\') {
        return Err(err(format!(
            "directory path '{trimmed}' is forbidden; list an exact file path"
        )));
    }
    let normalized = trimmed.replace('\\', "/");
    for seg in normalized.split('/') {
        if seg.is_empty() || seg == ".." {
            return Err(err(format!(
                "invalid path segment in '{trimmed}'; use a normalized repo-relative file path"
            )));
        }
    }
    Ok(())
}
