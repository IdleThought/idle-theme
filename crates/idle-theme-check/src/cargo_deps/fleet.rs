//! Cross-repository Cargo manifest and lockfile drift analyzer backing `cargo xtask audit-deps`.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::cargo_deps::fleet_collect::{
    build_cross_lock_skew, build_dep_drift, build_tag_drift, collect_repo_deps,
    push_toolchain_drift,
};
use crate::cargo_deps::inspect::CargoWorkspaceSnapshot;

/// One repository input passed to [`analyze_fleet`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FleetRepoAnalysis {
    pub name: String,
    pub status: String,
    pub detail: Option<String>,
    pub snapshot: Option<CargoWorkspaceSnapshot>,
    pub it022_errors: usize,
    pub it022_warnings: usize,
}

/// Concise per-repository summary row in a fleet report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetRepoSummary {
    pub name: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rust_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolver: Option<String>,
    pub it022_errors: usize,
    pub it022_warnings: usize,
}

/// Toolchain field drift (`edition`, `rust-version`, or `resolver`) across repositories.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetToolchainDrift {
    pub field: String,
    pub values: BTreeMap<String, Vec<String>>,
}

/// `idle-theme-*` git tag drift across consumers (and vs `idle-theme` workspace version).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetTagDrift {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_tag: Option<String>,
    pub by_repo: BTreeMap<String, Vec<String>>,
}

/// Kind of declared dependency version drift across repositories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FleetDriftKind {
    MajorDrift,
    SpecSkew,
}

/// Shared direct dependency version drift across two or more repositories.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetDepDrift {
    pub crate_name: String,
    pub kind: FleetDriftKind,
    pub versions_by_repo: BTreeMap<String, Vec<String>>,
}

/// Kind of per-repo `Cargo.lock` duplicate finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FleetLockKind {
    MultiMajor,
    PatchSkew,
}

/// One repository's `Cargo.lock` duplicate or skew finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetLockFinding {
    pub repo: String,
    pub crate_name: String,
    pub kind: FleetLockKind,
    pub versions: Vec<String>,
}

/// Cross-repository `Cargo.lock` resolved version skew for a shared direct dependency.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetCrossLockSkew {
    pub crate_name: String,
    pub versions_by_repo: BTreeMap<String, Vec<String>>,
}

/// Aggregate cross-repository Cargo dependency audit report (zero local host paths).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetDepsAuditReport {
    pub schema_version: u32,
    pub repos_checked: usize,
    pub repos_skipped: usize,
    pub manifest_drift_count: usize,
    pub lockfile_multi_major_count: usize,
    pub it022_error_count: usize,
    pub it022_warning_count: usize,
    pub repos: Vec<FleetRepoSummary>,
    pub toolchain_drift: Vec<FleetToolchainDrift>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_theme_tag_drift: Option<FleetTagDrift>,
    pub dep_drift: Vec<FleetDepDrift>,
    pub lockfile_findings: Vec<FleetLockFinding>,
    pub cross_repo_lock_skew: Vec<FleetCrossLockSkew>,
}

#[derive(Default)]
struct FleetAccum {
    editions: BTreeMap<String, Vec<String>>,
    msrvs: BTreeMap<String, Vec<String>>,
    resolvers: BTreeMap<String, Vec<String>>,
    tag_by_repo: BTreeMap<String, BTreeSet<String>>,
    expected_tag: Option<String>,
    dep_specs: BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
    lockfile_findings: Vec<FleetLockFinding>,
    lockfile_multi_major_count: usize,
}

/// Analyzes a set of inspected Cargo workspaces for cross-repo drift and lockfile skew.
#[must_use]
pub fn analyze_fleet(
    repos: Vec<FleetRepoAnalysis>,
    include_lock_patch_skew: bool,
) -> FleetDepsAuditReport {
    let mut acc = FleetAccum::default();
    let mut repos_checked = 0usize;
    let mut repos_skipped = 0usize;
    let mut it022_error_count = 0usize;
    let mut it022_warning_count = 0usize;
    let mut summaries = Vec::with_capacity(repos.len());

    for r in &repos {
        it022_error_count += r.it022_errors;
        it022_warning_count += r.it022_warnings;
        let Some(snap) = &r.snapshot else {
            repos_skipped += 1;
            summaries.push(empty_summary(r));
            continue;
        };
        repos_checked += 1;
        summaries.push(record_repo(r, snap, include_lock_patch_skew, &mut acc));
    }

    let mut toolchain_drift = Vec::new();
    push_toolchain_drift("edition", acc.editions, &mut toolchain_drift);
    push_toolchain_drift("rust-version", acc.msrvs, &mut toolchain_drift);
    push_toolchain_drift("resolver", acc.resolvers, &mut toolchain_drift);

    let idle_theme_tag_drift = build_tag_drift(acc.expected_tag, acc.tag_by_repo);
    let dep_drift = build_dep_drift(&acc.dep_specs);
    let cross_repo_lock_skew = build_cross_lock_skew(&repos, &acc.dep_specs);
    let manifest_drift_count =
        toolchain_drift.len() + usize::from(idle_theme_tag_drift.is_some()) + dep_drift.len();

    FleetDepsAuditReport {
        schema_version: 1,
        repos_checked,
        repos_skipped,
        manifest_drift_count,
        lockfile_multi_major_count: acc.lockfile_multi_major_count,
        it022_error_count,
        it022_warning_count,
        repos: summaries,
        toolchain_drift,
        idle_theme_tag_drift,
        dep_drift,
        lockfile_findings: acc.lockfile_findings,
        cross_repo_lock_skew,
    }
}

fn empty_summary(r: &FleetRepoAnalysis) -> FleetRepoSummary {
    FleetRepoSummary {
        name: r.name.clone(),
        status: r.status.clone(),
        detail: r.detail.clone(),
        edition: None,
        rust_version: None,
        resolver: None,
        it022_errors: r.it022_errors,
        it022_warnings: r.it022_warnings,
    }
}

fn record_repo(
    r: &FleetRepoAnalysis,
    snap: &CargoWorkspaceSnapshot,
    include_lock_patch_skew: bool,
    acc: &mut FleetAccum,
) -> FleetRepoSummary {
    let eff_edition = snap
        .workspace_edition
        .clone()
        .or_else(|| snap.members.first().and_then(|m| m.edition.clone()));
    let eff_msrv = snap
        .workspace_rust_version
        .clone()
        .or_else(|| snap.members.first().and_then(|m| m.rust_version.clone()));
    if let Some(v) = &eff_edition {
        acc.editions
            .entry(v.clone())
            .or_default()
            .push(r.name.clone());
    }
    if let Some(v) = &eff_msrv {
        acc.msrvs.entry(v.clone()).or_default().push(r.name.clone());
    }
    if let Some(v) = &snap.resolver {
        acc.resolvers
            .entry(v.clone())
            .or_default()
            .push(r.name.clone());
    }
    if r.name == "idle-theme"
        && let Some(ver) = &snap.workspace_version
    {
        acc.expected_tag = Some(format!("v{ver}"));
    }
    collect_repo_deps(snap, &r.name, &mut acc.tag_by_repo, &mut acc.dep_specs);
    if let Some(lock) = &snap.lockfile {
        for dup in &lock.multi_major {
            acc.lockfile_multi_major_count += 1;
            acc.lockfile_findings.push(FleetLockFinding {
                repo: r.name.clone(),
                crate_name: dup.name.clone(),
                kind: FleetLockKind::MultiMajor,
                versions: dup.versions.clone(),
            });
        }
        if include_lock_patch_skew {
            for skew in &lock.patch_skew {
                acc.lockfile_findings.push(FleetLockFinding {
                    repo: r.name.clone(),
                    crate_name: skew.name.clone(),
                    kind: FleetLockKind::PatchSkew,
                    versions: skew.versions.clone(),
                });
            }
        }
    }
    FleetRepoSummary {
        name: r.name.clone(),
        status: r.status.clone(),
        detail: r.detail.clone(),
        edition: eff_edition,
        rust_version: eff_msrv,
        resolver: snap.resolver.clone(),
        it022_errors: r.it022_errors,
        it022_warnings: r.it022_warnings,
    }
}
