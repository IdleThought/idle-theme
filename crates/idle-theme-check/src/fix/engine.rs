//! Auto-repair execution engine orchestrating encoding fixes, AST/CSS edits, and re-linting.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::config::LintConfig;
use crate::fix::css_fix::collect_css_edits;
use crate::fix::css_fix_rules::TextEdit;
use crate::fix::text_fix::{collect_non_css_edits, fix_encoding_bytes};
use crate::fix::types::{FixChange, FixOptions, FixSummary};
use crate::model::{CheckError, LintReport, LintRuleId, Violation};
use crate::rules::run_lint;
use crate::rules::runner::{RuleContext, lint_file_entries, lint_single_file};
use crate::scan::{FileKind, ScannedFile, walk_file_entries};

/// Executes linting and optionally applies lossless (`--fix`) and/or unsafe (`--unsafe-fixes`) repairs.
pub fn run_lint_with_fixes(
    root: &Path,
    config: &LintConfig,
    options: FixOptions,
) -> Result<LintReport, CheckError> {
    if !options.is_fix_enabled() {
        return run_lint(root, config);
    }
    config.validate()?;
    let entries = walk_file_entries(root, config)?;
    let ctx = RuleContext::new(config);
    let initial = lint_file_entries(root, &entries, &ctx)?;
    let by_file = group_detected_lines(&initial);

    let mut files_changed = 0usize;
    let mut all_changes: Vec<FixChange> = Vec::new();

    for (rel_path, abs_path, kind) in &entries {
        let Some(detected_init) = by_file.get(rel_path) else {
            continue;
        };
        let raw_bytes = fs::read(abs_path).map_err(|source| CheckError::Io {
            path: abs_path.display().to_string(),
            source,
        })?;
        let it011_flagged = detected_init.contains_key(&LintRuleId::It011);
        let (norm_bytes, enc_changes, bare_cr_changed) =
            fix_encoding_bytes(rel_path, &raw_bytes, it011_flagged);

        let mut file_changes = enc_changes;
        let final_bytes = match core::str::from_utf8(&norm_bytes) {
            Ok(norm_text) => {
                let re_detected;
                let detected = if bare_cr_changed {
                    let temp = ScannedFile {
                        rel_path: rel_path.clone(),
                        abs_path: abs_path.clone(),
                        kind: *kind,
                        raw_bytes: norm_bytes.clone(),
                    };
                    re_detected = group_single_file_lines(&lint_single_file(&temp, &ctx));
                    &re_detected
                } else {
                    detected_init
                };
                let edits = match *kind {
                    FileKind::Css => collect_css_edits(
                        rel_path,
                        norm_text,
                        0,
                        1,
                        config,
                        detected,
                        ctx.legacy_var_map(),
                        options.allows_unsafe(),
                    ),
                    _ => collect_non_css_edits(
                        *kind,
                        rel_path,
                        norm_text,
                        config,
                        detected,
                        ctx.legacy_var_map(),
                        options.allows_unsafe(),
                    ),
                };
                let (patched, edit_changes) = apply_disjoint_edits(norm_text, edits);
                file_changes.extend(edit_changes);
                patched.into_bytes()
            }
            Err(_) => norm_bytes,
        };

        if final_bytes != raw_bytes {
            files_changed += 1;
            all_changes.extend(file_changes);
            if !options.dry_run {
                fs::write(abs_path, &final_bytes).map_err(|source| CheckError::Io {
                    path: abs_path.display().to_string(),
                    source,
                })?;
            }
        }
    }

    let summary = FixSummary::from_changes(options, files_changed, all_changes);
    let mut report = if !options.dry_run && summary.files_changed > 0 {
        let updated = lint_file_entries(root, &entries, &ctx)?;
        LintReport::from_violations(entries.len(), updated)
    } else {
        LintReport::from_violations(entries.len(), initial)
    };
    report.fix_summary = Some(summary);
    Ok(report)
}

fn group_detected_lines(
    violations: &[Violation],
) -> BTreeMap<String, BTreeMap<LintRuleId, BTreeSet<usize>>> {
    let mut map: BTreeMap<String, BTreeMap<LintRuleId, BTreeSet<usize>>> = BTreeMap::new();
    for v in violations {
        map.entry(v.file.clone())
            .or_default()
            .entry(v.rule)
            .or_default()
            .insert(v.line);
    }
    map
}

fn group_single_file_lines(violations: &[Violation]) -> BTreeMap<LintRuleId, BTreeSet<usize>> {
    let mut map: BTreeMap<LintRuleId, BTreeSet<usize>> = BTreeMap::new();
    for v in violations {
        map.entry(v.rule).or_default().insert(v.line);
    }
    map
}

fn apply_disjoint_edits(text: &str, mut edits: Vec<TextEdit>) -> (String, Vec<FixChange>) {
    if edits.is_empty() {
        return (text.to_string(), Vec::new());
    }
    edits.sort_by(|a, b| a.start.cmp(&b.start).then_with(|| a.end.cmp(&b.end)));
    let mut accepted = Vec::with_capacity(edits.len());
    let mut last_end = 0usize;
    for edit in edits {
        if edit.start < last_end || edit.end > text.len() {
            continue;
        }
        if !text.is_char_boundary(edit.start) || !text.is_char_boundary(edit.end) {
            continue;
        }
        last_end = edit.end;
        accepted.push(edit);
    }
    let mut out = text.to_string();
    let mut changes = Vec::with_capacity(accepted.len());
    for edit in accepted.into_iter().rev() {
        out.replace_range(edit.start..edit.end, &edit.replacement);
        changes.push(edit.change);
    }
    changes.reverse();
    (out, changes)
}
