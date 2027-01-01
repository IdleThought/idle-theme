//! Public auto-repair safety tiers, options, change records, and summary types.

use core::fmt;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::model::LintRuleId;

/// Safety tier describing whether a rule violation can be repaired automatically.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum FixSafety {
    /// Lossless, deterministic repair applied by default `--fix`.
    Safe,
    /// Heuristic or selector-rewriting repair gated behind `--unsafe-fixes`.
    Unsafe,
    /// Requires human or AI-guided design/code edits.
    #[default]
    Manual,
}

impl FixSafety {
    /// Returns the canonical lowercase label used in reports and JSON summaries.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Safe => "safe",
            Self::Unsafe => "unsafe",
            Self::Manual => "manual",
        }
    }
}

impl fmt::Display for FixSafety {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Repair mode controlling which auto-fix handlers are allowed to run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FixMode {
    /// Report diagnostics without modifying or proposing concrete patch edits.
    #[default]
    CheckOnly,
    /// Apply only lossless `FixSafety::Safe` repairs (`IT009`, `IT011`, `IT016`, `IT018`, `IT019`).
    SafeOnly,
    /// Apply both safe repairs and gated `FixSafety::Unsafe` repairs (`IT002`, `IT021`).
    SafeAndUnsafe,
}

/// Execution options for [`crate::fix::run_lint_with_fixes`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixOptions {
    /// Which auto-repair safety tiers are enabled.
    pub mode: FixMode,
    /// When `true`, compute and report planned changes without writing files.
    pub dry_run: bool,
}

impl FixOptions {
    /// Builds [`FixOptions`] from CLI boolean flags (`--unsafe-fixes` implies safe + unsafe).
    #[must_use]
    pub const fn from_flags(fix: bool, unsafe_fixes: bool, dry_run: bool) -> Self {
        let mode = if unsafe_fixes {
            FixMode::SafeAndUnsafe
        } else if fix {
            FixMode::SafeOnly
        } else {
            FixMode::CheckOnly
        };
        Self { mode, dry_run }
    }

    /// Returns `true` when any auto-repair tier is enabled.
    #[must_use]
    pub const fn is_fix_enabled(self) -> bool {
        !matches!(self.mode, FixMode::CheckOnly)
    }

    /// Returns `true` when unsafe repairs (`IT002`, `IT021`) are enabled.
    #[must_use]
    pub const fn allows_unsafe(self) -> bool {
        matches!(self.mode, FixMode::SafeAndUnsafe)
    }
}

/// One deterministic repair applied (or planned under `--dry-run`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FixChange {
    pub file: String,
    pub line: usize,
    pub rule: LintRuleId,
    pub fix_safety: FixSafety,
    pub before: String,
    pub after: String,
    pub rationale: String,
}

/// Aggregate summary of auto-repair actions recorded during a lint run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixSummary {
    pub mode: FixMode,
    pub dry_run: bool,
    pub files_changed: usize,
    pub fixes_count: usize,
    pub safe_fixes_count: usize,
    pub unsafe_fixes_count: usize,
    pub counts_by_rule: BTreeMap<String, usize>,
    pub changes: Vec<FixChange>,
}

impl FixSummary {
    /// Constructs a summary from options, file count, and recorded change entries.
    #[must_use]
    pub fn from_changes(
        options: FixOptions,
        files_changed: usize,
        mut changes: Vec<FixChange>,
    ) -> Self {
        changes.sort();
        let mut safe_fixes_count = 0usize;
        let mut unsafe_fixes_count = 0usize;
        let mut counts_by_rule = BTreeMap::new();
        for ch in &changes {
            match ch.fix_safety {
                FixSafety::Safe => safe_fixes_count += 1,
                FixSafety::Unsafe => unsafe_fixes_count += 1,
                FixSafety::Manual => {}
            }
            *counts_by_rule
                .entry(ch.rule.as_str().to_string())
                .or_insert(0) += 1;
        }
        let fixes_count = changes.len();
        Self {
            mode: options.mode,
            dry_run: options.dry_run,
            files_changed,
            fixes_count,
            safe_fixes_count,
            unsafe_fixes_count,
            counts_by_rule,
            changes,
        }
    }
}
