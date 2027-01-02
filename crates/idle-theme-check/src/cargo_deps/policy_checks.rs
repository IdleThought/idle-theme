//! `IT022` pin, version, and `Cargo.lock` checks supporting `cargo_deps::policy`.

use std::collections::{BTreeMap, BTreeSet};

use crate::cargo_deps::config::{CargoDepsConfig, CargoLockCheckMode};
use crate::cargo_deps::inspect::{CargoWorkspaceSnapshot, DeclaredDep, DepSource};
use crate::cargo_deps::policy::{all_deps, emit_it022, is_suppressed};
use crate::cargo_deps::semver::{version_matches_pin, version_meets_min};
use crate::model::{LintRuleId, Severity, Violation};
use crate::rules::RuleContext;

pub(crate) fn check_idle_theme_pins(
    ctx: &RuleContext<'_>,
    policy: &CargoDepsConfig,
    sev: Severity,
    snap: &CargoWorkspaceSnapshot,
    sup: &BTreeMap<String, BTreeSet<usize>>,
    out: &mut Vec<Violation>,
) {
    let check_consistency =
        policy.require_consistent_idle_theme_tag || policy.idle_theme_tag.is_some();
    if !policy.forbid_idle_theme_path_dep && !check_consistency {
        return;
    }
    let mut tags_seen: BTreeSet<String> = BTreeSet::new();
    let mut first_tag_site: Option<&DeclaredDep> = None;

    for dep in all_deps(snap) {
        if !dep.name.starts_with("idle-theme-")
            || dep.workspace_inherited
            || snap.member_names.contains(&dep.name)
            || is_suppressed(sup, &dep.manifest_path, dep.line)
        {
            continue;
        }
        check_one_idle_dep(
            ctx,
            policy,
            sev,
            dep,
            &mut tags_seen,
            &mut first_tag_site,
            out,
        );
    }
    if check_consistency
        && policy.idle_theme_tag.is_none()
        && tags_seen.len() >= 2
        && let Some(site) = first_tag_site
    {
        let list: Vec<&str> = tags_seen.iter().map(String::as_str).collect();
        emit_it022(
            ctx,
            out,
            sev,
            &site.manifest_path,
            site.line,
            format!("inconsistent idle-theme-* git tags: {}", list.join(", ")),
            None,
        );
    }
}

fn check_one_idle_dep<'a>(
    ctx: &RuleContext<'_>,
    policy: &CargoDepsConfig,
    sev: Severity,
    dep: &'a DeclaredDep,
    tags_seen: &mut BTreeSet<String>,
    first_tag_site: &mut Option<&'a DeclaredDep>,
    out: &mut Vec<Violation>,
) {
    match &dep.source {
        DepSource::Path { .. } if policy.forbid_idle_theme_path_dep => {
            emit_it022(
                ctx,
                out,
                sev,
                &dep.manifest_path,
                dep.line,
                format!("external path dependency forbidden for '{}'", dep.name),
                None,
            );
        }
        DepSource::Git {
            tag, branch, rev, ..
        } => {
            if let Some(t) = tag {
                tags_seen.insert(t.clone());
                if first_tag_site.is_none() {
                    *first_tag_site = Some(dep);
                }
            }
            if let Some(want) = &policy.idle_theme_tag {
                let mismatch =
                    tag.as_deref() != Some(want.as_str()) || branch.is_some() || rev.is_some();
                if mismatch {
                    let found = tag
                        .as_deref()
                        .or(branch.as_deref())
                        .or(rev.as_deref())
                        .unwrap_or("<unpinned>");
                    emit_it022(
                        ctx,
                        out,
                        sev,
                        &dep.manifest_path,
                        dep.line,
                        format!(
                            "dependency '{}' uses '{found}', expected pinned tag '{want}'",
                            dep.name
                        ),
                        Some(format!("tag = \"{want}\"")),
                    );
                }
            }
        }
        _ => {}
    }
}

pub(crate) fn check_declared_version_rules(
    ctx: &RuleContext<'_>,
    policy: &CargoDepsConfig,
    sev: Severity,
    snap: &CargoWorkspaceSnapshot,
    sup: &BTreeMap<String, BTreeSet<usize>>,
    out: &mut Vec<Violation>,
) {
    if policy.pinned_versions.is_empty() && policy.min_versions.is_empty() {
        return;
    }
    for dep in all_deps(snap) {
        if dep.workspace_inherited || is_suppressed(sup, &dep.manifest_path, dep.line) {
            continue;
        }
        let Some(declared) = dep.version.as_deref() else {
            continue;
        };
        if let Some(pin) = policy.pinned_versions.get(&dep.name)
            && !version_matches_pin(declared, pin)
        {
            emit_it022(
                ctx,
                out,
                sev,
                &dep.manifest_path,
                dep.line,
                format!(
                    "dependency '{}' declares '{declared}', expected pinned version '{pin}'",
                    dep.name
                ),
                Some(format!("{} = \"{pin}\"", dep.alias)),
            );
        }
        if let Some(min_v) = policy.min_versions.get(&dep.name)
            && !version_meets_min(declared, min_v)
        {
            emit_it022(
                ctx,
                out,
                sev,
                &dep.manifest_path,
                dep.line,
                format!(
                    "dependency '{}' declares '{declared}', below minimum version '{min_v}'",
                    dep.name
                ),
                Some(format!("{} = \"{min_v}\"", dep.alias)),
            );
        }
    }
}

pub(crate) fn check_lockfile_rules(
    ctx: &RuleContext<'_>,
    policy: &CargoDepsConfig,
    snap: &CargoWorkspaceSnapshot,
    sup: &BTreeMap<String, BTreeSet<usize>>,
    out: &mut Vec<Violation>,
) {
    let sev = match policy.check_lockfile {
        CargoLockCheckMode::Off => return,
        CargoLockCheckMode::Warn => Severity::Warning,
        CargoLockCheckMode::Error => Severity::Error,
    };
    let Some(lock) = &snap.lockfile else {
        return;
    };
    for dup in &lock.multi_major {
        if policy.is_lock_dup_ignored(&dup.name) || is_suppressed(sup, "Cargo.lock", dup.line) {
            continue;
        }
        emit_lock_it022(
            ctx,
            out,
            sev,
            dup.line,
            format!(
                "Cargo.lock has multi-major versions for '{}': {}",
                dup.name,
                dup.versions.join(", ")
            ),
        );
    }
    if policy.report_lock_patch_skew {
        for skew in &lock.patch_skew {
            if policy.is_lock_dup_ignored(&skew.name) || is_suppressed(sup, "Cargo.lock", skew.line)
            {
                continue;
            }
            emit_lock_it022(
                ctx,
                out,
                sev,
                skew.line,
                format!(
                    "Cargo.lock has patch/minor skew for '{}': {}",
                    skew.name,
                    skew.versions.join(", ")
                ),
            );
        }
    }
}

fn emit_lock_it022(
    ctx: &RuleContext<'_>,
    out: &mut Vec<Violation>,
    severity: Severity,
    line: usize,
    message: String,
) {
    // Keep `check_lockfile = "warn"` non-blocking even when `[rules] IT022 = "error"`.
    if ctx
        .config
        .effective_severity(LintRuleId::It022, Severity::Warning)
        .is_none()
    {
        return;
    }
    let advice =
        crate::advice::advise_violation(LintRuleId::It022, &message, None, ctx.legacy_var_map());
    out.push(Violation {
        file: "Cargo.lock".to_string(),
        line: line.max(1),
        col: 1,
        rule: LintRuleId::It022,
        rule_slug: LintRuleId::It022.slug().to_string(),
        severity,
        fix_safety: advice.fix_safety,
        message,
        snippet: None,
        suggested_replacement: advice.suggested_replacement,
        rationale: advice.rationale,
    });
}
