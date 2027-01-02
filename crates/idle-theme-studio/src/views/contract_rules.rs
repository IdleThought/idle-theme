//! Static `IT001`-`IT023` guardrail rule metadata and filtering helpers for View 7.

use idle_theme_check::LintRuleId;

use crate::snippets::contains_ascii_ci;

/// Severity filter applied to the `IT001`-`IT023` guardrail rule matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RuleSeverityFilter {
    #[default]
    All,
    Error,
    Warn,
}

impl RuleSeverityFilter {
    /// Stable segmented control identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Error => "error",
            Self::Warn => "warn",
        }
    }

    /// Parses a segmented control identifier back into a [`RuleSeverityFilter`].
    #[must_use]
    pub fn from_str_id(id: &str) -> Self {
        match id {
            "error" => Self::Error,
            "warn" => Self::Warn,
            _ => Self::All,
        }
    }
}

/// Metadata row describing one mechanical lint rule (`IT001`-`IT023`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardrailRuleMeta {
    pub rule: LintRuleId,
    pub default_severity: &'static str,
    pub matches_warn: bool,
    pub scope: &'static str,
    pub rationale: &'static str,
    pub escape_hatch: &'static str,
}

const fn rule_meta(
    rule: LintRuleId,
    default_severity: &'static str,
    matches_warn: bool,
    scope: &'static str,
    rationale: &'static str,
    escape_hatch: &'static str,
) -> GuardrailRuleMeta {
    GuardrailRuleMeta {
        rule,
        default_severity,
        matches_warn,
        scope,
        rationale,
        escape_hatch,
    }
}

/// Complete ordered catalog of all 23 static guardrail rules (`IT001`-`IT023`).
pub const GUARDRAIL_RULES: [GuardrailRuleMeta; 23] = [
    rule_meta(
        LintRuleId::It001,
        "error",
        false,
        "CSS, RSX, HTML, TS/JS",
        "Rejects raw hex, rgb, rgba, hsl, hsla, and oklch color literals outside token files.",
        "allow_color_files",
    ),
    rule_meta(
        LintRuleId::It002,
        "error",
        false,
        "CSS & inline styles",
        "Rejects raw px/rem spacing, radius, font-size, and integer z-index literals.",
        "allow_layout_files",
    ),
    rule_meta(
        LintRuleId::It003,
        "error",
        false,
        "RSX, HTML, TS/JS",
        "Blocks raw inline UI SVGs outside idle-theme-icons unless marked data-it-chart=\"true\".",
        "allow_svg_files",
    ),
    rule_meta(
        LintRuleId::It004,
        "error",
        false,
        "UI strings & markup",
        "Bans emoji and Unicode UI icon glyphs so all chrome renders crisp IconId SVGs.",
        "allow_unicode_patterns",
    ),
    rule_meta(
        LintRuleId::It005,
        "error",
        false,
        "RSX, HTML, TS/JS",
        "Single-Tooltip rule: forbids native title attributes and non-head title tags.",
        "allow_native_title_files",
    ),
    rule_meta(
        LintRuleId::It006,
        "error",
        false,
        "RSX, HTML, TS/JS",
        "Button Parity rule: requires canonical .it-* button classes, icon aria-label, and icon-only ItThemeToggle.",
        "None (use ItButton)",
    ),
    rule_meta(
        LintRuleId::It007,
        "error",
        false,
        "CSS, RSX, HTML, TS/JS",
        "Catches undefined --it-* variable references and unregistered .it-* class names.",
        "allow_vars / allow_var_prefixes",
    ),
    rule_meta(
        LintRuleId::It008,
        "error",
        false,
        "CSS",
        "Enforces 3-plane blur budget: backdrop-filter allowed on Plane 2 leaf selectors only.",
        "None",
    ),
    rule_meta(
        LintRuleId::It009,
        "warn (Stage A) / error (Stage B)",
        true,
        "CSS, RSX, HTML, TS/JS",
        "Flags legacy unprefixed :root variables during Phase 4 Stage A to Stage B sunset.",
        "legacy_stage = \"compat\"",
    ),
    rule_meta(
        LintRuleId::It010,
        "error",
        false,
        "All scanned files",
        "Blocks external CDN asset URLs (COEP: require-corp) and local absolute path leaks.",
        "allow_external_url_files",
    ),
    rule_meta(
        LintRuleId::It011,
        "error",
        false,
        "Rust, Cargo config, text",
        "Enforces forbid(unsafe_code), zero prod unwrap/expect/panic, UTF-8 no-BOM, LF-only.",
        "allow_unsafe_files",
    ),
    rule_meta(
        LintRuleId::It012,
        "error",
        false,
        "CSS & Rust files",
        "Hard file-size caps: css<=350, main/lib/mod<=120, rs<=400, tests<=600.",
        "[max_lines] / allow_long_files (exact paths)",
    ),
    rule_meta(
        LintRuleId::It013,
        "warn (advisory)",
        true,
        "CSS, RSX, HTML, TS/JS",
        "Flags stacked legacy .btn / .btn-* classes paired with .it-btn so buttons converge cleanly.",
        "[rules] / idle-theme-allow: IT013",
    ),
    rule_meta(
        LintRuleId::It014,
        "warn (advisory)",
        true,
        "CSS & HTML <style>",
        "Flags app-local .modal-scrim, .modal-backdrop, .info-tip-popover, and .slide-confirm-track.",
        "[rules] / idle-theme-allow: IT014",
    ),
    rule_meta(
        LintRuleId::It015,
        "warn (advisory)",
        true,
        "RSX, HTML, TS/JS",
        "Flags bare <select> or createElement(\"select\") missing ItSelect or .it-select-wrap pairing.",
        "[rules] / idle-theme-allow: IT015",
    ),
    rule_meta(
        LintRuleId::It016,
        "warn (advisory)",
        true,
        "CSS, RSX, HTML, TS/JS",
        "Flags legacy unprefixed data-glass/glow/corners/density duplicating data-it-* attributes.",
        "[rules] / idle-theme-allow: IT016",
    ),
    rule_meta(
        LintRuleId::It017,
        "warn (advisory)",
        true,
        "TopBar UI files (repo-wide)",
        "Flags consumer TopBars when neither ItThemeToggle nor createItThemeToggle is present.",
        "[rules] / idle-theme-allow: IT017",
    ),
    rule_meta(
        LintRuleId::It018,
        "warn (advisory)",
        true,
        "CSS",
        "Prevents stripping focus outlines on :focus/:focus-visible; requires forced-colors-safe transparent outline.",
        "[rules] / idle-theme-allow: IT018",
    ),
    rule_meta(
        LintRuleId::It019,
        "warn (advisory)",
        true,
        "CSS",
        "Enforces logical CSS properties and start/end alignment instead of physical left/right directions for RTL compliance.",
        "[rules] / idle-theme-allow: IT019",
    ),
    rule_meta(
        LintRuleId::It020,
        "warn (advisory)",
        true,
        "RSX & HTML",
        "Enforces WCAG 2.4.3 natural focus order (no positive tabindex), valid aria-disabled, and keyboard handlers on clickable elements.",
        "[rules] / idle-theme-allow: IT020",
    ),
    rule_meta(
        LintRuleId::It021,
        "warn (advisory)",
        true,
        "CSS",
        "Requires interactive box-shadow rules to include :not(:focus-visible) or preserve var(--it-focus-ring).",
        "[rules] / idle-theme-allow: IT021",
    ),
    rule_meta(
        LintRuleId::It022,
        "warn (opt-in)",
        true,
        "Cargo.toml & Cargo.lock",
        "Enforces configurable [cargo_deps] version pins, workspace inheritance, toolchain parity, and optional lockfile duplicate checks.",
        "[cargo_deps] / [rules] / # idle-theme-allow: IT022",
    ),
    rule_meta(
        LintRuleId::It023,
        "warn (advisory)",
        true,
        "CSS, RSX, HTML, TS/JS",
        "Reuse-first check: flags app-local component reimplementations when an 80-90% canonical It* primitive exists in ai/manifest.json.",
        "[rules] / idle-theme-allow: IT023",
    ),
];

/// Filters `GUARDRAIL_RULES` by search query and severity mode.
#[must_use]
pub fn filter_rules(query: &str, sev: RuleSeverityFilter) -> Vec<&'static GuardrailRuleMeta> {
    let q = query.trim().to_ascii_lowercase();
    GUARDRAIL_RULES
        .iter()
        .filter(|meta| match sev {
            RuleSeverityFilter::All => true,
            RuleSeverityFilter::Error => !meta.matches_warn,
            RuleSeverityFilter::Warn => meta.matches_warn,
        })
        .filter(|meta| {
            q.is_empty()
                || contains_ascii_ci(meta.rule.as_str(), &q)
                || contains_ascii_ci(meta.rule.slug(), &q)
                || contains_ascii_ci(meta.scope, &q)
                || contains_ascii_ci(meta.rationale, &q)
                || contains_ascii_ci(meta.escape_hatch, &q)
        })
        .collect()
}
