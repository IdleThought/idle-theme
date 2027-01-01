//! Rule catalog metadata and per-violation AI-agent remediation advice for `IT001`-`IT021`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::fix::mappings::{
    legacy_data_attr_target, logical_property_name, logical_text_align, suggest_dimension_token,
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

/// Returns catalog metadata for any rule in `IT001`-`IT021`.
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

fn advise_it002(message: &str) -> ViolationAdvice {
    let parsed = message
        .strip_prefix("raw dimension literal '")
        .and_then(|rest| rest.split_once("' in '"))
        .and_then(|(tok, tail)| {
            let prop = tail.split(':').next()?.trim();
            Some((tok, prop))
        });
    if let Some((tok, prop)) = parsed
        && let Some(repl) = suggest_dimension_token(prop, tok)
    {
        return ViolationAdvice {
            fix_safety: FixSafety::Unsafe,
            suggested_replacement: Some(repl),
            rationale: "Token quantization may shift spacing/radius/z-index slightly; review under --unsafe-fixes.".to_string(),
        };
    }
    ViolationAdvice {
        fix_safety: FixSafety::Manual,
        suggested_replacement: None,
        rationale: "Value falls outside safe canonical token buckets; map to a --it-* token or allowlist layout file.".to_string(),
    }
}

fn advise_it009(message: &str, legacy_map: &BTreeMap<String, String>) -> ViolationAdvice {
    if let Some(rest) = message.strip_prefix("legacy unprefixed variable 'var(")
        && let Some(name) = rest.strip_suffix(")'")
        && let Some(target) = legacy_map.get(name)
    {
        return ViolationAdvice {
            fix_safety: FixSafety::Safe,
            suggested_replacement: Some(format!("var({target})")),
            rationale: format!(
                "Canonical alias '{target}' preserves exact resolved value from legacy_aliases.css."
            ),
        };
    }
    ViolationAdvice {
        fix_safety: FixSafety::Manual,
        suggested_replacement: None,
        rationale: "Legacy custom property definitions should be removed once all references use --it-* tokens.".to_string(),
    }
}

fn advise_it011(message: &str) -> ViolationAdvice {
    if message.contains("UTF-8 BOM") {
        return ViolationAdvice {
            fix_safety: FixSafety::Safe,
            suggested_replacement: Some("Strip leading UTF-8 BOM (EF BB BF).".to_string()),
            rationale:
                "Removing a leading UTF-8 BOM is lossless and satisfies repo encoding hygiene."
                    .to_string(),
        };
    }
    if message.contains("CRLF") || message.contains("CR (\\r)") {
        return ViolationAdvice {
            fix_safety: FixSafety::Safe,
            suggested_replacement: Some("Normalize CRLF/CR line endings to LF (\\n).".to_string()),
            rationale: "LF-only normalization is lossless across Rust, CSS, HTML, TS, and scripts."
                .to_string(),
        };
    }
    ViolationAdvice {
        fix_safety: FixSafety::Manual,
        suggested_replacement: None,
        rationale: "Safety, parse, encoding-validity, and Cargo [patch] findings require explicit human review.".to_string(),
    }
}

fn advise_it016(message: &str, snippet: Option<&str>) -> ViolationAdvice {
    let attr = message
        .split('\'')
        .nth(1)
        .map(|s| s.trim_matches(['[', ']']))
        .unwrap_or("");
    let repl = legacy_data_attr_target(attr).map(|(kebab, snake, dataset)| {
        let legacy_snake = format!("data_{}", snake.trim_start_matches("data_it_"));
        if snippet.is_some_and(|s| s.contains(".dataset.")) {
            format!(".dataset.{dataset}")
        } else if snippet.is_some_and(|s| s.contains(&legacy_snake)) {
            snake.to_string()
        } else if message.contains("selector") {
            format!("[{kebab}]")
        } else {
            kebab.to_string()
        }
    });
    ViolationAdvice {
        fix_safety: FixSafety::Safe,
        suggested_replacement: repl,
        rationale: "ItThemeProvider emits canonical data-it-* attributes exclusively; renaming is lossless.".to_string(),
    }
}

fn advise_it019(snippet: Option<&str>, message: &str) -> ViolationAdvice {
    let decl = snippet.or_else(|| message.split('\'').nth(1)).unwrap_or("");
    if let Some((prop, val)) = decl.split_once(':') {
        let prop_clean = prop.trim().to_ascii_lowercase();
        let val_clean = val.trim().trim_end_matches(';');
        if let Some(logical) = logical_property_name(&prop_clean) {
            return ViolationAdvice {
                fix_safety: FixSafety::Safe,
                suggested_replacement: Some(format!("{logical}: {val_clean};")),
                rationale: "Direct CSS logical equivalent preserves LTR rendering and supports RTL mirroring.".to_string(),
            };
        }
        if prop_clean == "text-align"
            && let Some(logical_val) = logical_text_align(val_clean)
        {
            return ViolationAdvice {
                fix_safety: FixSafety::Safe,
                suggested_replacement: Some(format!("text-align: {logical_val};")),
                rationale:
                    "Logical text alignment preserves LTR rendering and supports RTL layouts."
                        .to_string(),
            };
        }
    }
    ViolationAdvice {
        fix_safety: FixSafety::Safe,
        suggested_replacement: None,
        rationale: "Replace physical left/right CSS properties with logical inline-start/inline-end equivalents.".to_string(),
    }
}

fn advise_it021(snippet: Option<&str>) -> ViolationAdvice {
    let sel = snippet.unwrap_or("").trim();
    if sel.contains("::") {
        return ViolationAdvice {
            fix_safety: FixSafety::Manual,
            suggested_replacement: None,
            rationale: "Selector contains a pseudo-element (::); review manually because :not(:focus-visible) placement is context-dependent.".to_string(),
        };
    }
    ViolationAdvice {
        fix_safety: FixSafety::Unsafe,
        suggested_replacement: (!sel.is_empty()).then(|| format!("{sel}:not(:focus-visible)")),
        rationale: "Appending :not(:focus-visible) protects focus rings but alters selector specificity; verify visual states under --unsafe-fixes.".to_string(),
    }
}

fn advise_manual(rule: LintRuleId, message: &str) -> ViolationAdvice {
    let (suggestion, rationale) = match rule {
        LintRuleId::It001 => (
            Some(
                "Replace literal color with a semantic var(--it-*) token or color-mix(in oklch, ...).",
            ),
            "Choosing the right semantic surface, text, accent, or status token requires design intent.",
        ),
        LintRuleId::It003 => (
            Some("Use IconId / createIconSvg, or add data-it-chart=\"true\" for chart SVGs."),
            "Determining the matching canonical icon or chart exemption requires visual intent.",
        ),
        LintRuleId::It004 => (
            Some("Replace Unicode glyph with idle-theme-icons::IconId or createItIcon."),
            "Icon selection and surrounding label wording require explicit review.",
        ),
        LintRuleId::It005 => (
            Some("Replace native title with ItTooltip, ItInfoTip, or aria-label."),
            "Tooltip placement, trigger content, and accessibility labeling require design context.",
        ),
        LintRuleId::It006 if message.contains("aria-label") => (
            Some("Add a descriptive aria-label / aria_label attribute."),
            "Accessible label wording must describe the icon button's concrete action.",
        ),
        LintRuleId::It006 if message.contains("icon-only guideline") => (
            Some("Replace text toggle with ItThemeToggle / createItThemeToggle."),
            "Theme toggle controls require canonical Sun/Moon icon components.",
        ),
        LintRuleId::It006 => (
            Some("Use ItButton / ItIconButton or apply a canonical .it-* button class."),
            "Selecting the proper button variant (primary, ghost, sm, icon) requires UI intent.",
        ),
        LintRuleId::It007 => (
            Some(
                "Use a token/class from ai/manifest.json or allowlist app-domain vars in .idle-theme-check.toml.",
            ),
            "Unknown tokens or classes may be typos or unapproved bespoke extensions.",
        ),
        LintRuleId::It008 => (
            Some("Move backdrop-filter to an approved Plane 2 leaf selector."),
            "Nested blur stacks degrade GPU frame times and violate the 3-plane budget.",
        ),
        LintRuleId::It010 => (
            Some("Bundle fonts/assets locally and remove hardcoded absolute filesystem paths."),
            "External URLs break COEP: require-corp and local paths leak host environment details.",
        ),
        LintRuleId::It012 => (
            Some("Split oversized file into cohesive submodules within [max_lines] caps."),
            "Structural decomposition preserves readability and AI debuggability.",
        ),
        LintRuleId::It013 => (
            Some("Remove legacy .btn* classes and keep canonical ItButton / .it-btn modifiers."),
            "Stacked button classes cause conflicting specificity and spacing.",
        ),
        LintRuleId::It014 => (
            Some("Migrate custom overlay markup to ItModal, ItInfoTip, or ItSlideToConfirm."),
            "Canonical overlays provide focus traps, Escape dismissal, and z-index layering.",
        ),
        LintRuleId::It015 => (
            Some("Wrap <select> inside .it-select-wrap or replace with ItSelect."),
            "Wrapper markup is required for consistent caret styling and height parity.",
        ),
        LintRuleId::It017 => (
            Some("Add ItThemeToggle or createItThemeToggle to the topbar controls."),
            "Topbar placement and theme callback wiring depend on app layout.",
        ),
        LintRuleId::It020 => (
            Some(
                "Use native <button>, tabindex=\"0\"/\"-1\", semantic role, and onkeydown/onkeyup.",
            ),
            "Interactive semantics and keyboard behavior require matching application handlers.",
        ),
        _ => (None, "Manual review required."),
    };
    ViolationAdvice {
        fix_safety: FixSafety::Manual,
        suggested_replacement: suggestion.map(str::to_string),
        rationale: rationale.to_string(),
    }
}
