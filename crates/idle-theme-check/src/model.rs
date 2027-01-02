//! Core diagnostic, rule identifier, error, and report types for `idle-theme-check`.

use core::fmt::{self, Write as _};
use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;

use crate::fix::types::{FixSafety, FixSummary};

/// Errors returned by configuration loading, scanning, linting, and artifact export.
#[derive(Debug, Error)]
pub enum CheckError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse config {path}: {message}")]
    ConfigParse { path: String, message: String },
    #[error("unsupported config schema_version {found}; expected 1")]
    UnsupportedSchemaVersion { found: u32 },
    #[error("invalid config value for '{field}': {message}")]
    InvalidConfig { field: String, message: String },
    #[error("JSON serialization failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("determinism check failed: {0}")]
    DeterminismDrift(String),
}

/// Diagnostic severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Error => f.write_str("error"),
            Self::Warning => f.write_str("warning"),
        }
    }
}

/// Identifier for all 23 static guardrail rules (`IT001`..`IT023`).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LintRuleId {
    It001,
    It002,
    It003,
    It004,
    It005,
    It006,
    It007,
    It008,
    It009,
    It010,
    It011,
    It012,
    It013,
    It014,
    It015,
    It016,
    It017,
    It018,
    It019,
    It020,
    It021,
    It022,
    It023,
}

impl LintRuleId {
    /// Complete ordered list of rules `IT001`..`IT023`.
    pub const ALL: [Self; 23] = [
        Self::It001,
        Self::It002,
        Self::It003,
        Self::It004,
        Self::It005,
        Self::It006,
        Self::It007,
        Self::It008,
        Self::It009,
        Self::It010,
        Self::It011,
        Self::It012,
        Self::It013,
        Self::It014,
        Self::It015,
        Self::It016,
        Self::It017,
        Self::It018,
        Self::It019,
        Self::It020,
        Self::It021,
        Self::It022,
        Self::It023,
    ];

    /// Canonical uppercase rule code (e.g. `"IT001"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::It001 => "IT001",
            Self::It002 => "IT002",
            Self::It003 => "IT003",
            Self::It004 => "IT004",
            Self::It005 => "IT005",
            Self::It006 => "IT006",
            Self::It007 => "IT007",
            Self::It008 => "IT008",
            Self::It009 => "IT009",
            Self::It010 => "IT010",
            Self::It011 => "IT011",
            Self::It012 => "IT012",
            Self::It013 => "IT013",
            Self::It014 => "IT014",
            Self::It015 => "IT015",
            Self::It016 => "IT016",
            Self::It017 => "IT017",
            Self::It018 => "IT018",
            Self::It019 => "IT019",
            Self::It020 => "IT020",
            Self::It021 => "IT021",
            Self::It022 => "IT022",
            Self::It023 => "IT023",
        }
    }

    /// Short kebab-case rule slug used in docs and JSON reports.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::It001 => "no-raw-colors",
            Self::It002 => "no-raw-dimensions",
            Self::It003 => "no-raw-inline-svg",
            Self::It004 => "no-banned-unicode-icons",
            Self::It005 => "single-tooltip",
            Self::It006 => "button-parity",
            Self::It007 => "approved-classes-and-vars",
            Self::It008 => "no-nested-backdrop-filter",
            Self::It009 => "no-legacy-unprefixed-vars",
            Self::It010 => "no-external-urls-or-local-paths",
            Self::It011 => "safety-and-hygiene",
            Self::It012 => "file-line-caps",
            Self::It013 => "no-stacked-legacy-btn-classes",
            Self::It014 => "no-app-local-overlay-reimplementation",
            Self::It015 => "no-unwrapped-select",
            Self::It016 => "no-legacy-data-theme-attrs",
            Self::It017 => "canonical-theme-toggle",
            Self::It018 => "no-focus-outline-suppression",
            Self::It019 => "logical-css-properties",
            Self::It020 => "interactive-keyboard-parity",
            Self::It021 => "focus-visible-shadow-guard",
            Self::It022 => "cargo-dependency-drift",
            Self::It023 => "prefer-canonical-component",
        }
    }

    /// Parses a rule code case-insensitively (`"IT001"` or `"it001"`).
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        let trimmed = code.trim();
        Self::ALL
            .into_iter()
            .find(|rule| rule.as_str().eq_ignore_ascii_case(trimmed))
    }
}

impl fmt::Display for LintRuleId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for LintRuleId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for LintRuleId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::from_code(&raw)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown lint rule id '{raw}'")))
    }
}

/// One deterministic diagnostic produced by `idle-theme-check`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Violation {
    pub file: String,
    pub line: usize,
    pub col: usize,
    pub rule: LintRuleId,
    pub rule_slug: String,
    pub severity: Severity,
    pub fix_safety: FixSafety,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_replacement: Option<String>,
    pub rationale: String,
}

/// Complete sorted lint report with summary counts and optional auto-fix summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LintReport {
    pub schema_version: u32,
    pub scanned_files: usize,
    pub error_count: usize,
    pub warning_count: usize,
    pub counts_by_rule: BTreeMap<String, usize>,
    pub counts_by_fix_safety: BTreeMap<String, usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_summary: Option<FixSummary>,
    pub violations: Vec<Violation>,
}

impl LintReport {
    /// Builds a sorted report and populates counts from `violations`.
    #[must_use]
    pub fn from_violations(scanned_files: usize, mut violations: Vec<Violation>) -> Self {
        violations.sort();
        let mut error_count = 0usize;
        let mut warning_count = 0usize;
        let mut counts_by_rule = BTreeMap::new();
        let mut counts_by_fix_safety = BTreeMap::from([
            ("safe".to_string(), 0usize),
            ("unsafe".to_string(), 0usize),
            ("manual".to_string(), 0usize),
        ]);
        for v in &violations {
            match v.severity {
                Severity::Error => error_count += 1,
                Severity::Warning => warning_count += 1,
            }
            *counts_by_rule
                .entry(v.rule.as_str().to_string())
                .or_insert(0) += 1;
            *counts_by_fix_safety
                .entry(v.fix_safety.as_str().to_string())
                .or_insert(0) += 1;
        }
        Self {
            schema_version: 2,
            scanned_files,
            error_count,
            warning_count,
            counts_by_rule,
            counts_by_fix_safety,
            fix_summary: None,
            violations,
        }
    }

    /// Returns `true` when at least one `error` diagnostic was emitted.
    #[must_use]
    pub const fn has_errors(&self) -> bool {
        self.error_count > 0
    }

    /// Formats deterministic human-readable diagnostics with rule and fix-safety summaries.
    #[must_use]
    pub fn format_text(&self) -> String {
        let mut out = String::with_capacity(self.violations.len().saturating_mul(96) + 128);
        for v in &self.violations {
            let _ = writeln!(
                out,
                "{}:{}:{}: {} [{}] ({}) {}",
                v.file, v.line, v.col, v.severity, v.rule, v.fix_safety, v.message
            );
            if let Some(snip) = &v.snippet {
                let _ = writeln!(out, "  | {}", snip.trim());
            }
            if let Some(repl) = &v.suggested_replacement {
                let _ = writeln!(out, "  = suggest: {repl}");
            }
        }
        let _ = writeln!(
            out,
            "Checked {} files: {} errors, {} warnings.",
            self.scanned_files, self.error_count, self.warning_count
        );
        if !self.counts_by_rule.is_empty() {
            out.push_str("By rule:");
            for (rule, count) in &self.counts_by_rule {
                let _ = write!(out, " {rule}={count}");
            }
            out.push('\n');
        }
        if !self.violations.is_empty() {
            out.push_str("By fix_safety:");
            for key in ["safe", "unsafe", "manual"] {
                let count = self.counts_by_fix_safety.get(key).copied().unwrap_or(0);
                let _ = write!(out, " {key}={count}");
            }
            out.push('\n');
        }
        if let Some(fx) = &self.fix_summary {
            let verb = if fx.dry_run {
                "Dry-run: would apply"
            } else {
                "Applied"
            };
            let _ = writeln!(
                out,
                "{verb} {} fixes (safe={}, unsafe={}) across {} files.",
                fx.fixes_count, fx.safe_fixes_count, fx.unsafe_fixes_count, fx.files_changed
            );
        }
        out
    }

    /// Formats this report as sorted pretty JSON with trailing LF.
    pub fn to_json_pretty(&self) -> Result<String, CheckError> {
        let mut json = serde_json::to_string_pretty(self)?;
        json.push('\n');
        Ok(json)
    }
}

/// Comparison status for one exported artifact file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeterminismStatus {
    Match,
    Missing,
    Drift,
    GeneratorMismatch,
}

/// SHA-256 verification entry for an exported `ai/` or `ts/` artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileHashEntry {
    pub path: String,
    pub sha256: String,
    pub status: DeterminismStatus,
}

/// Result of verifying byte-for-byte reproducibility of generated artifacts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeterminismReport {
    pub ok: bool,
    pub entries: Vec<FileHashEntry>,
}

/// Programmatic WCAG 2.1 matrix verification summary across built-in themes and swatches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WcagMatrixSummary {
    pub themes_checked: usize,
    pub swatches_checked: usize,
    pub min_theme_ratio: f64,
    pub max_theme_ratio: f64,
    pub min_swatch_ratio: f64,
    pub max_swatch_ratio: f64,
    pub failures: Vec<String>,
}
