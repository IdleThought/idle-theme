//! Rule catalog metadata and per-violation advice entrypoint for `IT001`-`IT023`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::advice_rules::{
    advise_it002, advise_it009, advise_it011, advise_it016, advise_it019, advise_it021,
    advise_manual,
};
use crate::fix::types::FixSafety;
use crate::model::LintRuleId;

/// Static catalog entry describing a lint rule for manifests and tooling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleMetadata {
    pub id: LintRuleId,
    pub slug: &'static str,
    pub default_severity: &'static str,
    pub fix_safety: FixSafety,
    pub summary: &'static str,
}

/// Structured repair guidance attached to each emitted diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ViolationAdvice {
    pub fix_safety: FixSafety,
    pub suggested_replacement: Option<String>,
    pub rationale: String,
}

/// Returns catalog metadata for any rule in `IT001`-`IT023`.
#[must_use]
pub const fn rule_metadata(rule: LintRuleId) -> RuleMetadata {
    let (default_severity, fix_safety, summary) = match rule {
        LintRuleId::It001 => (
            "error",
            FixSafety::Manual,
            "Ban raw hex/rgb/hsl/oklch color literals; use semantic --it-* tokens.",
        ),
        LintRuleId::It002 => (
            "error",
            FixSafety::Unsafe,
            "Replace raw px/rem dimensions and z-index literals with canonical --it-* tokens.",
        ),
        LintRuleId::It003 => (
            "error",
            FixSafety::Manual,
            "Use idle-theme-icons::IconId or mark chart SVGs with data-it-chart=\"true\".",
        ),
        LintRuleId::It004 => (
            "error",
            FixSafety::Manual,
            "Replace banned emoji or Unicode UI icon glyphs with IconId SVG icons.",
        ),
        LintRuleId::It005 => (
            "error",
            FixSafety::Manual,
            "Single-Tooltip Rule: replace native title attributes/elements with ItTooltip/ItInfoTip.",
        ),
        LintRuleId::It006 => (
            "error",
            FixSafety::Manual,
            "Button Parity: use canonical .it-* classes, aria-label on icon buttons, and ItThemeToggle.",
        ),
        LintRuleId::It007 => (
            "error",
            FixSafety::Manual,
            "Use only approved --it-* variables, .it-* classes, or repo-allowlisted domain vars.",
        ),
        LintRuleId::It008 => (
            "error",
            FixSafety::Manual,
            "Restrict backdrop-filter strictly to Plane 2 leaf selectors (3-plane blur budget).",
        ),
        LintRuleId::It009 => (
            "error",
            FixSafety::Safe,
            "Replace legacy unprefixed var(--*) references with canonical var(--it-*) tokens.",
        ),
        LintRuleId::It010 => (
            "error",
            FixSafety::Manual,
            "Ban COEP-unsafe external asset URLs and committed local absolute filesystem paths.",
        ),
        LintRuleId::It011 => (
            "error",
            FixSafety::Safe,
            "Strip UTF-8 BOM and normalize CRLF/CR to LF; safety/patch findings stay manual.",
        ),
        LintRuleId::It012 => (
            "error",
            FixSafety::Manual,
            "Keep source and stylesheet files within configured [max_lines] caps.",
        ),
        LintRuleId::It013 => (
            "warning",
            FixSafety::Manual,
            "Avoid stacking legacy .btn* classes alongside canonical .it-btn.",
        ),
        LintRuleId::It014 => (
            "warning",
            FixSafety::Manual,
            "Replace app-local overlay classes with canonical ItModal/ItInfoTip/ItSlideToConfirm.",
        ),
        LintRuleId::It015 => (
            "warning",
            FixSafety::Manual,
            "Wrap bare <select> controls in .it-select-wrap or use ItSelect.",
        ),
        LintRuleId::It016 => (
            "warning",
            FixSafety::Safe,
            "Rename legacy data-glass/glow/corners/density attrs to canonical data-it-* equivalents.",
        ),
        LintRuleId::It017 => (
            "warning",
            FixSafety::Manual,
            "Mount canonical ItThemeToggle / createItThemeToggle in application topbars.",
        ),
        LintRuleId::It018 => (
            "warning",
            FixSafety::Safe,
            "Preserve forced-colors focus outlines using outline: 2px solid transparent.",
        ),
        LintRuleId::It019 => (
            "warning",
            FixSafety::Safe,
            "Use CSS logical properties and start/end text alignment for RTL compliance.",
        ),
        LintRuleId::It020 => (
            "warning",
            FixSafety::Manual,
            "Ensure keyboard activation parity, valid tabindex, and semantic roles on interactive UI.",
        ),
        LintRuleId::It021 => (
            "warning",
            FixSafety::Unsafe,
            "Guard interactive box-shadow selectors with :not(:focus-visible) to preserve focus rings.",
        ),
        LintRuleId::It022 => (
            "warning",
            FixSafety::Manual,
            "Enforce configured [cargo_deps] Cargo.toml version/pin/inheritance and Cargo.lock policies.",
        ),
        LintRuleId::It023 => (
            "warning",
            FixSafety::Manual,
            "Reuse existing canonical It* components/classes (80-90% fit) instead of reimplementing app-local primitives.",
        ),
    };
    RuleMetadata {
        id: rule,
        slug: rule.slug(),
        default_severity,
        fix_safety,
        summary,
    }
}

/// Computes per-violation `fix_safety`, `suggested_replacement`, and `rationale`.
#[must_use]
pub(crate) fn advise_violation(
    rule: LintRuleId,
    message: &str,
    snippet: Option<&str>,
    legacy_map: &BTreeMap<String, String>,
) -> ViolationAdvice {
    match rule {
        LintRuleId::It002 => advise_it002(message),
        LintRuleId::It009 => advise_it009(message, legacy_map),
        LintRuleId::It011 => advise_it011(message),
        LintRuleId::It016 => advise_it016(message, snippet),
        LintRuleId::It018 => ViolationAdvice {
            fix_safety: FixSafety::Safe,
            suggested_replacement: Some("outline: 2px solid transparent;".to_string()),
            rationale:
                "Preserves visible system focus outlines under forced-colors: active (WCAG 2.4.7)."
                    .to_string(),
        },
        LintRuleId::It019 => advise_it019(snippet, message),
        LintRuleId::It021 => advise_it021(snippet),
        _ => advise_manual(rule, message),
    }
}
