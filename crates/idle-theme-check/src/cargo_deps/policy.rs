//! `IT022` repository policy orchestrator, toolchain checks, and inheritance checks.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::cargo_deps::config::{CargoDepsConfig, CargoLockCheckMode};
use crate::cargo_deps::inspect::{
    CargoWorkspaceSnapshot, DeclaredDep, MemberManifest, inspect_workspace_with_options,
};
use crate::cargo_deps::policy_checks::{
    check_declared_version_rules, check_idle_theme_pins, check_lockfile_rules,
};
use crate::config::LintConfig;
use crate::model::{LintRuleId, Severity, Violation};
use crate::rules::RuleContext;

/// Evaluates `IT022` (`cargo-dependency-drift`) against `root` when `[cargo_deps]` is active.
pub(crate) fn check_repo_cargo_deps(root: &Path, ctx: &RuleContext<'_>, out: &mut Vec<Violation>) {
    let policy = &ctx.config.cargo_deps;
    if !policy.is_active() {
        return;
    }
    if ctx
        .config
        .effective_severity(LintRuleId::It022, Severity::Warning)
        .is_none()
    {
        return;
    }

    let need_lock = policy.check_lockfile != CargoLockCheckMode::Off;
    let snapshot = match inspect_workspace_with_options(root, &ctx.config.app_id, need_lock) {
        Ok(Some(s)) => s,
        Ok(None) => return,
        Err(err) => {
            let base_sev = ctx
                .config
                .effective_severity(LintRuleId::It022, Severity::Warning)
                .unwrap_or(Severity::Warning);
            emit_it022(
                ctx,
                out,
                base_sev,
                "Cargo.toml",
                1,
                format!("Cargo manifest/lockfile parse error: {err}"),
                None,
            );
            return;
        }
    };

    check_snapshot_cargo_deps(root, ctx, &snapshot, out);
}

/// Evaluates `IT022` policy directly against an already-inspected workspace snapshot.
#[must_use]
pub fn evaluate_cargo_deps_policy(
    root: &Path,
    config: &LintConfig,
    snapshot: &CargoWorkspaceSnapshot,
) -> Vec<Violation> {
    let ctx = RuleContext::new(config);
    let mut out = Vec::new();
    check_snapshot_cargo_deps(root, &ctx, snapshot, &mut out);
    out
}

fn check_snapshot_cargo_deps(
    root: &Path,
    ctx: &RuleContext<'_>,
    snapshot: &CargoWorkspaceSnapshot,
    out: &mut Vec<Violation>,
) {
    let policy = &ctx.config.cargo_deps;
    if !policy.is_active() {
        return;
    }
    let Some(base_sev) = ctx
        .config
        .effective_severity(LintRuleId::It022, Severity::Warning)
    else {
        return;
    };
    let suppressions = load_suppressions(root, snapshot);
    check_toolchain(ctx, policy, base_sev, snapshot, &suppressions, out);
    check_inheritance_and_conflicts(ctx, policy, base_sev, snapshot, &suppressions, out);
    check_idle_theme_pins(ctx, policy, base_sev, snapshot, &suppressions, out);
    check_declared_version_rules(ctx, policy, base_sev, snapshot, &suppressions, out);
    check_lockfile_rules(ctx, policy, snapshot, &suppressions, out);
}

fn check_toolchain(
    ctx: &RuleContext<'_>,
    policy: &CargoDepsConfig,
    sev: Severity,
    snap: &CargoWorkspaceSnapshot,
    sup: &BTreeMap<String, BTreeSet<usize>>,
    out: &mut Vec<Violation>,
) {
    if let Some(want) = &policy.resolver
        && snap.resolver.as_deref() != Some(want.as_str())
        && !is_suppressed(sup, "Cargo.toml", 1)
    {
        let found = snap.resolver.as_deref().unwrap_or("<missing>");
        emit_it022(
            ctx,
            out,
            sev,
            "Cargo.toml",
            1,
            format!("workspace resolver is '{found}', expected '{want}'"),
            Some(format!("resolver = \"{want}\"")),
        );
    }
    if let Some(want) = &policy.edition
        && let Some(found) = &snap.workspace_edition
        && found != want
        && !is_suppressed(sup, "Cargo.toml", 1)
    {
        emit_it022(
            ctx,
            out,
            sev,
            "Cargo.toml",
            1,
            format!("workspace edition is '{found}', expected '{want}'"),
            Some(format!("edition = \"{want}\"")),
        );
    }
    if let Some(want) = &policy.rust_version
        && let Some(found) = &snap.workspace_rust_version
        && found != want
        && !is_suppressed(sup, "Cargo.toml", 1)
    {
        emit_it022(
            ctx,
            out,
            sev,
            "Cargo.toml",
            1,
            format!("workspace rust-version is '{found}', expected '{want}'"),
            Some(format!("rust-version = \"{want}\"")),
        );
    }
    for m in &snap.members {
        check_member_toolchain(ctx, policy, sev, snap, m, sup, out);
    }
}

fn check_member_toolchain(
    ctx: &RuleContext<'_>,
    policy: &CargoDepsConfig,
    sev: Severity,
    snap: &CargoWorkspaceSnapshot,
    m: &MemberManifest,
    sup: &BTreeMap<String, BTreeSet<usize>>,
    out: &mut Vec<Violation>,
) {
    if is_suppressed(sup, &m.manifest_path, 1) {
        return;
    }
    check_pkg_field(
        ctx,
        policy.edition.as_deref(),
        policy.require_workspace_inheritance,
        snap.workspace_edition.as_deref(),
        m.edition.as_deref(),
        m.edition_workspace,
        "edition",
        m,
        sev,
        out,
    );
    check_pkg_field(
        ctx,
        policy.rust_version.as_deref(),
        policy.require_workspace_inheritance,
        snap.workspace_rust_version.as_deref(),
        m.rust_version.as_deref(),
        m.rust_version_workspace,
        "rust-version",
        m,
        sev,
        out,
    );
}

#[allow(clippy::too_many_arguments)]
fn check_pkg_field(
    ctx: &RuleContext<'_>,
    expected: Option<&str>,
    require_inherit: bool,
    ws_val: Option<&str>,
    pkg_val: Option<&str>,
    pkg_inherited: bool,
    field: &str,
    m: &MemberManifest,
    sev: Severity,
    out: &mut Vec<Violation>,
) {
    let Some(want) = expected else {
        return;
    };
    let effective = if pkg_inherited { ws_val } else { pkg_val };
    if effective != Some(want) {
        let found = effective.unwrap_or("<missing>");
        emit_it022(
            ctx,
            out,
            sev,
            &m.manifest_path,
            1,
            format!(
                "package '{}' {field} is '{found}', expected '{want}'",
                m.package_name
            ),
            None,
        );
    } else if require_inherit && ws_val.is_some() && !pkg_inherited {
        emit_it022(
            ctx,
            out,
            sev,
            &m.manifest_path,
            1,
            format!(
                "package '{}' duplicates {field} instead of {field}.workspace = true",
                m.package_name
            ),
            Some(format!("{field}.workspace = true")),
        );
    }
}

fn check_inheritance_and_conflicts(
    ctx: &RuleContext<'_>,
    policy: &CargoDepsConfig,
    sev: Severity,
    snap: &CargoWorkspaceSnapshot,
    sup: &BTreeMap<String, BTreeSet<usize>>,
    out: &mut Vec<Violation>,
) {
    let ws_names: BTreeSet<&str> = snap
        .workspace_deps
        .iter()
        .map(|d| d.name.as_str())
        .collect();
    let mut member_versions: BTreeMap<&str, BTreeMap<&str, &DeclaredDep>> = BTreeMap::new();

    for m in &snap.members {
        for dep in &m.deps {
            if policy.require_workspace_inheritance
                && ws_names.contains(dep.name.as_str())
                && !dep.workspace_inherited
                && !policy.is_non_workspace_allowed(&dep.name)
                && !is_suppressed(sup, &dep.manifest_path, dep.line)
            {
                emit_it022(
                    ctx,
                    out,
                    sev,
                    &dep.manifest_path,
                    dep.line,
                    format!(
                        "dependency '{}' should inherit via `workspace = true`",
                        dep.name
                    ),
                    Some(format!("{} = {{ workspace = true }}", dep.alias)),
                );
            }
            if !dep.workspace_inherited
                && let Some(ver) = &dep.version
            {
                member_versions
                    .entry(dep.name.as_str())
                    .or_default()
                    .entry(ver.as_str())
                    .or_insert(dep);
            }
        }
    }

    if policy.require_workspace_inheritance {
        for (name, by_ver) in member_versions {
            if by_ver.len() >= 2
                && let Some(dep) = by_ver.values().next()
                && !is_suppressed(sup, &dep.manifest_path, dep.line)
            {
                let vers: Vec<&str> = by_ver.keys().copied().collect();
                emit_it022(
                    ctx,
                    out,
                    sev,
                    &dep.manifest_path,
                    dep.line,
                    format!(
                        "conflicting versions declared for '{name}' inside workspace: {}",
                        vers.join(", ")
                    ),
                    None,
                );
            }
        }
    }
}

pub(crate) fn emit_it022(
    ctx: &RuleContext<'_>,
    out: &mut Vec<Violation>,
    severity: Severity,
    file: &str,
    line: usize,
    message: String,
    snippet: Option<String>,
) {
    ctx.emit(
        out,
        LintRuleId::It022,
        severity,
        file,
        line,
        1,
        message,
        snippet,
    );
}

pub(crate) fn all_deps(snap: &CargoWorkspaceSnapshot) -> impl Iterator<Item = &DeclaredDep> {
    snap.workspace_deps
        .iter()
        .chain(snap.members.iter().flat_map(|m| m.deps.iter()))
}

fn load_suppressions(
    root: &Path,
    snap: &CargoWorkspaceSnapshot,
) -> BTreeMap<String, BTreeSet<usize>> {
    let mut map = BTreeMap::new();
    let mut paths: BTreeSet<&str> = BTreeSet::new();
    paths.insert("Cargo.toml");
    for m in &snap.members {
        paths.insert(m.manifest_path.as_str());
    }
    for rel in paths {
        if let Ok(text) = fs::read_to_string(root.join(rel)) {
            let lines: BTreeSet<usize> = text
                .lines()
                .enumerate()
                .filter_map(|(idx, l)| l.contains("idle-theme-allow: IT022").then_some(idx + 1))
                .collect();
            if !lines.is_empty() {
                map.insert(rel.to_string(), lines);
            }
        }
    }
    map
}

pub(crate) fn is_suppressed(
    sup: &BTreeMap<String, BTreeSet<usize>>,
    rel: &str,
    line: usize,
) -> bool {
    let Some(lines) = sup.get(rel) else {
        return false;
    };
    lines.contains(&line)
        || line
            .checked_sub(1)
            .is_some_and(|prev| lines.contains(&prev))
}
