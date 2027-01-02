//! Dependency collection and cross-repo drift builders supporting `cargo_deps::fleet`.

use std::collections::{BTreeMap, BTreeSet};

use crate::cargo_deps::fleet::{
    FleetCrossLockSkew, FleetDepDrift, FleetDriftKind, FleetRepoAnalysis, FleetTagDrift,
    FleetToolchainDrift,
};
use crate::cargo_deps::inspect::{CargoWorkspaceSnapshot, DepSource};
use crate::cargo_deps::semver::versions_have_major_drift;

pub(crate) fn collect_repo_deps(
    snap: &CargoWorkspaceSnapshot,
    repo_name: &str,
    tag_by_repo: &mut BTreeMap<String, BTreeSet<String>>,
    dep_specs: &mut BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
) {
    let all = snap
        .workspace_deps
        .iter()
        .chain(snap.members.iter().flat_map(|m| m.deps.iter()));
    for dep in all {
        if dep.workspace_inherited || snap.member_names.contains(&dep.name) {
            continue;
        }
        if dep.name.starts_with("idle-theme-") {
            if let DepSource::Git {
                tag, branch, rev, ..
            } = &dep.source
            {
                let pin = tag
                    .as_deref()
                    .or(branch.as_deref())
                    .or(rev.as_deref())
                    .unwrap_or("<unpinned>");
                tag_by_repo
                    .entry(repo_name.to_string())
                    .or_default()
                    .insert(pin.to_string());
            } else if matches!(dep.source, DepSource::Path { .. }) {
                tag_by_repo
                    .entry(repo_name.to_string())
                    .or_default()
                    .insert("<path>".to_string());
            }
            continue;
        }
        if let Some(ver) = &dep.version {
            dep_specs
                .entry(dep.name.clone())
                .or_default()
                .entry(repo_name.to_string())
                .or_default()
                .insert(ver.clone());
        }
    }
}

pub(crate) fn push_toolchain_drift(
    field: &str,
    values: BTreeMap<String, Vec<String>>,
    out: &mut Vec<FleetToolchainDrift>,
) {
    if values.len() >= 2 {
        out.push(FleetToolchainDrift {
            field: field.to_string(),
            values,
        });
    }
}

pub(crate) fn build_tag_drift(
    expected_tag: Option<String>,
    tag_by_repo: BTreeMap<String, BTreeSet<String>>,
) -> Option<FleetTagDrift> {
    if tag_by_repo.is_empty() {
        return None;
    }
    let all_tags: BTreeSet<&str> = tag_by_repo
        .values()
        .flat_map(|s| s.iter().map(String::as_str))
        .collect();
    let mismatch_expected = expected_tag
        .as_deref()
        .is_some_and(|exp| all_tags.iter().any(|t| *t != exp));
    if all_tags.len() >= 2 || mismatch_expected {
        let by_repo = tag_by_repo
            .into_iter()
            .map(|(k, v)| (k, v.into_iter().collect()))
            .collect();
        Some(FleetTagDrift {
            expected_tag,
            by_repo,
        })
    } else {
        None
    }
}

pub(crate) fn build_dep_drift(
    dep_specs: &BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
) -> Vec<FleetDepDrift> {
    let mut out = Vec::new();
    for (crate_name, by_repo) in dep_specs {
        if by_repo.len() < 2 {
            continue;
        }
        let all_specs: BTreeSet<&str> = by_repo
            .values()
            .flat_map(|s| s.iter().map(String::as_str))
            .collect();
        if all_specs.len() < 2 {
            continue;
        }
        let specs_vec: Vec<&str> = all_specs.into_iter().collect();
        let major = specs_vec
            .iter()
            .any(|a| specs_vec.iter().any(|b| versions_have_major_drift(a, b)));
        let versions_by_repo = by_repo
            .iter()
            .map(|(r, vs)| (r.clone(), vs.iter().cloned().collect()))
            .collect();
        out.push(FleetDepDrift {
            crate_name: crate_name.clone(),
            kind: if major {
                FleetDriftKind::MajorDrift
            } else {
                FleetDriftKind::SpecSkew
            },
            versions_by_repo,
        });
    }
    out
}

pub(crate) fn build_cross_lock_skew(
    repos: &[FleetRepoAnalysis],
    dep_specs: &BTreeMap<String, BTreeMap<String, BTreeSet<String>>>,
) -> Vec<FleetCrossLockSkew> {
    let mut out = Vec::new();
    for (crate_name, by_repo) in dep_specs {
        if by_repo.len() < 2 {
            continue;
        }
        let mut versions_by_repo: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut distinct = BTreeSet::new();
        for r in repos {
            if !by_repo.contains_key(&r.name) {
                continue;
            }
            if let Some(lock) = r.snapshot.as_ref().and_then(|s| s.lockfile.as_ref())
                && let Some(vs) = lock.packages.get(crate_name)
            {
                for v in vs {
                    distinct.insert(v.as_str());
                }
                versions_by_repo.insert(r.name.clone(), vs.clone());
            }
        }
        if versions_by_repo.len() >= 2 && distinct.len() >= 2 {
            out.push(FleetCrossLockSkew {
                crate_name: crate_name.clone(),
                versions_by_repo,
            });
        }
    }
    out
}
