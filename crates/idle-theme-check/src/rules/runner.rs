//! Shared rule context and per-file rule dispatch orchestrator.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use idle_theme_css::{
    DEFINED_IT_CLASSES, DEFINED_IT_VARS, LEGACY_ALIAS_CSS, PLANE2_LEAF_SELECTORS,
};

use crate::advice::advise_violation;
use crate::config::LintConfig;
use crate::lint_advisory::{
    AdvisoryRepoTracker, check_css_advisory, check_html_advisory, check_rust_advisory,
    check_script_advisory,
};
use crate::model::{CheckError, LintReport, LintRuleId, Severity, Violation};
use crate::rules::{safety_arch, tokens, ui_a11y, ui_standards, urls_paths};
use crate::scan::css::{for_each_var_ref, parse_css};
use crate::scan::rust::scan_rust;
use crate::scan::web::{scan_html, scan_script};
use crate::scan::{FileKind, ScannedFile, walk_file_entries};

struct LegacyCatalog {
    known_legacy_vars: BTreeSet<String>,
    legacy_var_map: BTreeMap<String, String>,
}

static LEGACY_CATALOG: LazyLock<LegacyCatalog> = LazyLock::new(|| {
    let doc = parse_css(LEGACY_ALIAS_CSS);
    let mut legacy_var_map = BTreeMap::new();
    for decl in doc.declarations {
        if !decl.property.starts_with("--") || decl.property.starts_with("--it-") {
            continue;
        }
        let mut target: Option<String> = None;
        for_each_var_ref(&decl.value, |name| {
            if target.is_none() && name.starts_with("--it-") {
                target = Some(name.to_string());
            }
        });
        if let Some(canon) = target {
            legacy_var_map.insert(decl.property, canon);
        }
    }
    LegacyCatalog {
        known_legacy_vars: doc.var_defs,
        legacy_var_map,
    }
});

/// Shared read-only catalog and config state passed to every rule module.
pub(crate) struct RuleContext<'a> {
    pub config: &'a LintConfig,
    legacy: &'static LegacyCatalog,
}

impl<'a> RuleContext<'a> {
    pub(crate) fn new(config: &'a LintConfig) -> Self {
        Self {
            config,
            legacy: &LEGACY_CATALOG,
        }
    }

    #[must_use]
    pub fn is_defined_var(&self, name: &str) -> bool {
        DEFINED_IT_VARS.binary_search(&name).is_ok()
    }

    #[must_use]
    pub fn is_defined_class(&self, cls: &str) -> bool {
        DEFINED_IT_CLASSES.binary_search(&cls).is_ok()
    }

    #[must_use]
    pub fn is_plane2_selector(&self, sel: &str) -> bool {
        PLANE2_LEAF_SELECTORS.contains(&sel)
    }

    #[must_use]
    pub fn is_known_legacy_var(&self, name: &str) -> bool {
        self.legacy.known_legacy_vars.contains(name)
    }

    #[must_use]
    pub fn legacy_var_map(&self) -> &BTreeMap<String, String> {
        &self.legacy.legacy_var_map
    }

    #[allow(clippy::too_many_arguments)]
    pub fn emit(
        &self,
        out: &mut Vec<Violation>,
        rule: LintRuleId,
        default_sev: Severity,
        file: &str,
        line: usize,
        col: usize,
        message: String,
        snippet: Option<String>,
    ) {
        if let Some(severity) = self.config.effective_severity(rule, default_sev) {
            let advice =
                advise_violation(rule, &message, snippet.as_deref(), self.legacy_var_map());
            out.push(Violation {
                file: file.to_string(),
                line: line.max(1),
                col: col.max(1),
                rule,
                rule_slug: rule.slug().to_string(),
                severity,
                fix_safety: advice.fix_safety,
                message,
                snippet,
                suggested_replacement: advice.suggested_replacement,
                rationale: advice.rationale,
            });
        }
    }

    fn check_file(
        &self,
        file: &ScannedFile,
        tracker: &mut AdvisoryRepoTracker,
        out: &mut Vec<Violation>,
    ) {
        let rel = file.rel_path.as_str();
        let Some(text) = safety_arch::check_encoding(self, file, out) else {
            return;
        };
        safety_arch::check_line_caps(self, rel, file.kind, text, out);
        urls_paths::check_local_paths(self, rel, text, out);
        match file.kind {
            FileKind::CargoConfig => safety_arch::check_cargo_config(self, rel, text, out),
            FileKind::Css => {
                let doc = parse_css(text);
                tokens::check_css_tokens(self, rel, &doc, out);
                safety_arch::check_css_backdrop(self, rel, &doc, out);
                urls_paths::check_css_urls(self, rel, &doc, out);
                ui_standards::check_css_standards(self, rel, text, &doc, out);
                check_css_advisory(self, rel, text, &doc, out);
            }
            FileKind::Rust => {
                let scan = scan_rust(text, rel);
                if let Some(err) = &scan.parse_error {
                    let msg = format!("Rust parse error: {err}");
                    self.emit(
                        out,
                        LintRuleId::It011,
                        Severity::Error,
                        rel,
                        1,
                        1,
                        msg,
                        None,
                    );
                    return;
                }
                safety_arch::check_rust_safety(self, rel, &scan, out);
                tokens::check_rust_tokens(self, rel, &scan, out);
                ui_a11y::check_rust_ui(self, rel, &scan, out);
                ui_standards::check_rust_standards(self, rel, text, &scan, out);
                urls_paths::check_rust_urls(self, rel, &scan, out);
                check_rust_advisory(self, rel, text, &scan, tracker, out);
            }
            FileKind::Html => {
                let scan = scan_html(text);
                tokens::check_html_tokens(self, rel, &scan, out);
                ui_a11y::check_html_ui(self, rel, &scan, out);
                ui_standards::check_html_standards(self, rel, text, &scan, out);
                urls_paths::check_html_urls(self, rel, &scan, out);
                check_html_advisory(self, rel, text, &scan, tracker, out);
            }
            FileKind::Script => {
                let scan = scan_script(text);
                tokens::check_script_tokens(self, rel, &scan, out);
                ui_a11y::check_script_ui(self, rel, &scan, out);
                urls_paths::check_script_urls(self, rel, &scan, out);
                check_script_advisory(self, rel, text, &scan, tracker, out);
            }
            FileKind::Other => {}
        }
    }
}

/// Streams rules `IT001`..`IT022` over file entries, keeping only one file in RAM at a time.
pub(crate) fn lint_file_entries(
    root: &Path,
    entries: &[(String, PathBuf, FileKind)],
    ctx: &RuleContext<'_>,
) -> Result<Vec<Violation>, CheckError> {
    let mut tracker = AdvisoryRepoTracker::default();
    let mut violations = Vec::new();
    for (rel_path, abs_path, kind) in entries {
        let raw_bytes = fs::read(abs_path).map_err(|source| CheckError::Io {
            path: abs_path.display().to_string(),
            source,
        })?;
        let file = ScannedFile {
            rel_path: rel_path.clone(),
            abs_path: abs_path.clone(),
            kind: *kind,
            raw_bytes,
        };
        ctx.check_file(&file, &mut tracker, &mut violations);
    }
    tracker.finish(ctx, &mut violations);
    crate::cargo_deps::check_repo_cargo_deps(root, ctx, &mut violations);
    Ok(violations)
}

/// Executes all rules `IT001`..`IT022` against a single in-memory `ScannedFile`.
pub(crate) fn lint_single_file(file: &ScannedFile, ctx: &RuleContext<'_>) -> Vec<Violation> {
    let mut tracker = AdvisoryRepoTracker::default();
    let mut violations = Vec::new();
    ctx.check_file(file, &mut tracker, &mut violations);
    violations
}

/// Executes all rules `IT001`..`IT022` against files selected under `root` and `config`.
pub fn run_lint(root: &Path, config: &LintConfig) -> Result<LintReport, CheckError> {
    config.validate()?;
    let entries = walk_file_entries(root, config)?;
    let ctx = RuleContext::new(config);
    let violations = lint_file_entries(root, &entries, &ctx)?;
    Ok(LintReport::from_violations(entries.len(), violations))
}
