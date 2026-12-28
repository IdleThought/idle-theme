//! Shared rule context and per-file rule dispatch orchestrator.

use std::collections::BTreeSet;
use std::path::Path;

use idle_theme_css::{
    DEFINED_IT_CLASSES, DEFINED_IT_VARS, LEGACY_ALIAS_CSS, PLANE2_LEAF_SELECTORS,
};

use crate::config::LintConfig;
use crate::lint_advisory::{
    AdvisoryRepoTracker, check_css_advisory, check_html_advisory, check_rust_advisory,
    check_script_advisory,
};
use crate::model::{CheckError, LintReport, LintRuleId, Severity, Violation};
use crate::rules::{safety_arch, tokens, ui_a11y, ui_standards, urls_paths};
use crate::scan::css::parse_css;
use crate::scan::rust::scan_rust;
use crate::scan::web::{scan_html, scan_script};
use crate::scan::{FileKind, ScannedFile, walk_files};

/// Shared read-only catalog and config state passed to every rule module.
pub(crate) struct RuleContext<'a> {
    pub config: &'a LintConfig,
    pub defined_vars: BTreeSet<&'static str>,
    pub defined_classes: BTreeSet<&'static str>,
    pub plane2_selectors: BTreeSet<&'static str>,
    pub known_legacy_vars: BTreeSet<String>,
}

impl<'a> RuleContext<'a> {
    fn new(config: &'a LintConfig) -> Self {
        Self {
            config,
            defined_vars: DEFINED_IT_VARS.iter().copied().collect(),
            defined_classes: DEFINED_IT_CLASSES.iter().copied().collect(),
            plane2_selectors: PLANE2_LEAF_SELECTORS.iter().copied().collect(),
            known_legacy_vars: parse_css(LEGACY_ALIAS_CSS).var_defs,
        }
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
            out.push(Violation {
                file: file.to_string(),
                line: line.max(1),
                col: col.max(1),
                rule,
                severity,
                message,
                snippet,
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

/// Executes all rules `IT001`..`IT021` against files selected under `root` and `config`.
pub fn run_lint(root: &Path, config: &LintConfig) -> Result<LintReport, CheckError> {
    config.validate()?;
    let files = walk_files(root, config)?;
    let ctx = RuleContext::new(config);
    let mut tracker = AdvisoryRepoTracker::default();
    let mut violations = Vec::new();
    for file in &files {
        ctx.check_file(file, &mut tracker, &mut violations);
    }
    tracker.finish(&ctx, &mut violations);
    Ok(LintReport::from_violations(files.len(), violations))
}
