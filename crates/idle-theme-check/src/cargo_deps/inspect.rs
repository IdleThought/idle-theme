//! Workspace `Cargo.toml` parser shared by `IT022` and `audit-deps`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use toml::Value;
use walkdir::WalkDir;

use crate::cargo_deps::inspect_lock::{
    find_toml_key_line, inspect_lockfile, parse_toml, pkg_str_or_ws, read_utf8, str_array,
    str_field,
};
use crate::glob::matches_any_glob;
use crate::model::CheckError;

const DEP_SECTIONS: &[&str] = &["dependencies", "dev-dependencies", "build-dependencies"];

/// Dependency source kind declared in a `Cargo.toml` table entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DepSource {
    Registry,
    Git {
        url: String,
        tag: Option<String>,
        branch: Option<String>,
        rev: Option<String>,
    },
    Path {
        path: String,
    },
    Workspace,
}

/// Single declared dependency extracted from a root or member `Cargo.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeclaredDep {
    /// Effective dependency crate name (respects `package = "..."` renames).
    pub name: String,
    /// Dependency alias key written in `Cargo.toml`.
    pub alias: String,
    /// Normalized repo-relative manifest path.
    pub manifest_path: String,
    /// Section name (e.g. `"workspace.dependencies"`, `"dependencies"`, `"target.*.dependencies"`).
    pub section: String,
    /// 1-based line number of the declaration inside `manifest_path`.
    pub line: usize,
    /// Declared version spec, if any.
    pub version: Option<String>,
    /// Resolved dependency source kind.
    pub source: DepSource,
    /// Whether the entry explicitly sets `workspace = true`.
    pub workspace_inherited: bool,
}

/// Parsed metadata and dependencies for one workspace member (or standalone root package).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberManifest {
    pub package_name: String,
    pub manifest_path: String,
    pub edition: Option<String>,
    pub edition_workspace: bool,
    pub rust_version: Option<String>,
    pub rust_version_workspace: bool,
    pub deps: Vec<DeclaredDep>,
}

/// Duplicate or skewed external package versions found in `Cargo.lock`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockfileDuplicate {
    pub name: String,
    pub versions: Vec<String>,
    pub line: usize,
}

/// Summary of resolved external packages and duplicates in `Cargo.lock`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LockfileSnapshot {
    pub packages: BTreeMap<String, Vec<String>>,
    pub multi_major: Vec<LockfileDuplicate>,
    pub patch_skew: Vec<LockfileDuplicate>,
}

/// Parsed Cargo workspace (or single-package repo) snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CargoWorkspaceSnapshot {
    pub repo_name: String,
    pub resolver: Option<String>,
    pub workspace_version: Option<String>,
    pub workspace_edition: Option<String>,
    pub workspace_rust_version: Option<String>,
    pub workspace_deps: Vec<DeclaredDep>,
    pub members: Vec<MemberManifest>,
    pub member_names: BTreeSet<String>,
    pub lockfile: Option<LockfileSnapshot>,
}

/// Inspects `root/Cargo.toml`, resolved workspace members, and optional `root/Cargo.lock`.
///
/// Returns `Ok(None)` when `root/Cargo.toml` does not exist.
pub fn inspect_workspace(
    root: &Path,
    repo_name: &str,
) -> Result<Option<CargoWorkspaceSnapshot>, CheckError> {
    inspect_workspace_with_options(root, repo_name, true)
}

/// Inspects `root/Cargo.toml` and workspace members, optionally skipping `Cargo.lock`.
///
/// Returns `Ok(None)` when `root/Cargo.toml` does not exist.
pub fn inspect_workspace_with_options(
    root: &Path,
    repo_name: &str,
    include_lockfile: bool,
) -> Result<Option<CargoWorkspaceSnapshot>, CheckError> {
    let manifest_abs = root.join("Cargo.toml");
    if !manifest_abs.is_file() {
        return Ok(None);
    }
    let root_text = read_utf8(&manifest_abs, "Cargo.toml")?;
    let root_tbl: toml::Table = parse_toml(&root_text, "Cargo.toml")?;

    let ws_tbl = root_tbl.get("workspace").and_then(Value::as_table);
    let resolver = ws_tbl.and_then(|w| str_field(w, "resolver"));
    let ws_pkg = ws_tbl
        .and_then(|w| w.get("package"))
        .and_then(Value::as_table);
    let workspace_version = ws_pkg.and_then(|p| str_field(p, "version"));
    let workspace_edition = ws_pkg.and_then(|p| str_field(p, "edition"));
    let workspace_rust_version = ws_pkg.and_then(|p| str_field(p, "rust-version"));

    let mut workspace_deps = Vec::new();
    if let Some(ws_deps_tbl) = ws_tbl
        .and_then(|w| w.get("dependencies"))
        .and_then(Value::as_table)
    {
        collect_dep_table(
            ws_deps_tbl,
            "Cargo.toml",
            "workspace.dependencies",
            &root_text,
            &mut workspace_deps,
        );
    }

    let mut members = Vec::new();
    let mut member_names = BTreeSet::new();
    let mut seen_rel = BTreeSet::new();

    if root_tbl.get("package").and_then(Value::as_table).is_some()
        && seen_rel.insert("Cargo.toml".to_string())
    {
        let member = parse_member_manifest("Cargo.toml", &root_text, &root_tbl)?;
        member_names.insert(member.package_name.clone());
        members.push(member);
    }

    if let Some(ws) = ws_tbl {
        for rel_dir in expand_workspace_members(root, ws) {
            let rel_manifest = format!("{rel_dir}/Cargo.toml");
            if !seen_rel.insert(rel_manifest.clone()) {
                continue;
            }
            let member_abs = root.join(&rel_manifest);
            if !member_abs.is_file() {
                continue;
            }
            let m_text = read_utf8(&member_abs, &rel_manifest)?;
            let m_tbl: toml::Table = parse_toml(&m_text, &rel_manifest)?;
            if m_tbl.get("package").and_then(Value::as_table).is_none() {
                continue;
            }
            let member = parse_member_manifest(&rel_manifest, &m_text, &m_tbl)?;
            member_names.insert(member.package_name.clone());
            members.push(member);
        }
    }

    let lockfile = if include_lockfile {
        let lock_abs = root.join("Cargo.lock");
        if lock_abs.is_file() {
            Some(inspect_lockfile(&lock_abs)?)
        } else {
            None
        }
    } else {
        None
    };

    Ok(Some(CargoWorkspaceSnapshot {
        repo_name: repo_name.to_string(),
        resolver,
        workspace_version,
        workspace_edition,
        workspace_rust_version,
        workspace_deps,
        members,
        member_names,
        lockfile,
    }))
}

fn expand_workspace_members(root: &Path, ws: &toml::Table) -> Vec<String> {
    let patterns = str_array(ws, "members");
    let excludes = str_array(ws, "exclude");
    let mut found = BTreeSet::new();
    for raw in patterns {
        let norm = raw.trim().replace('\\', "/");
        let clean = norm.trim_matches('/');
        if clean.is_empty() || clean == "." {
            continue;
        }
        if !clean.contains('*') && !clean.contains('?') {
            if !matches_any_glob(&excludes, clean) {
                found.insert(clean.to_string());
            }
            continue;
        }
        let prefix = clean
            .split(['*', '?'])
            .next()
            .unwrap_or("")
            .trim_end_matches('/');
        let base = if prefix.is_empty() {
            root.to_path_buf()
        } else {
            root.join(prefix)
        };
        if !base.is_dir() {
            continue;
        }
        for entry in WalkDir::new(&base)
            .follow_links(false)
            .max_depth(4)
            .into_iter()
            .filter_map(Result::ok)
        {
            if !entry.file_type().is_dir() {
                continue;
            }
            let Ok(rel) = entry.path().strip_prefix(root) else {
                continue;
            };
            let rel_s = rel.to_string_lossy().replace('\\', "/");
            if !rel_s.is_empty()
                && matches_any_glob(std::slice::from_ref(&norm), &rel_s)
                && !matches_any_glob(&excludes, &rel_s)
                && entry.path().join("Cargo.toml").is_file()
            {
                found.insert(rel_s);
            }
        }
    }
    found.into_iter().collect()
}

fn parse_member_manifest(
    rel_path: &str,
    text: &str,
    tbl: &toml::Table,
) -> Result<MemberManifest, CheckError> {
    let pkg = tbl
        .get("package")
        .and_then(Value::as_table)
        .ok_or_else(|| CheckError::ConfigParse {
            path: rel_path.to_string(),
            message: "missing [package] table".to_string(),
        })?;
    let package_name = str_field(pkg, "name").unwrap_or_else(|| rel_path.to_string());
    let (edition, edition_workspace) = pkg_str_or_ws(pkg, "edition");
    let (rust_version, rust_version_workspace) = pkg_str_or_ws(pkg, "rust-version");

    let mut deps = Vec::new();
    for section in DEP_SECTIONS {
        if let Some(dt) = tbl.get(*section).and_then(Value::as_table) {
            collect_dep_table(dt, rel_path, section, text, &mut deps);
        }
    }
    if let Some(targets) = tbl.get("target").and_then(Value::as_table) {
        for (target_cfg, val) in targets {
            let Some(t_tbl) = val.as_table() else {
                continue;
            };
            for section in DEP_SECTIONS {
                if let Some(dt) = t_tbl.get(*section).and_then(Value::as_table) {
                    let label = format!("target.{target_cfg}.{section}");
                    collect_dep_table(dt, rel_path, &label, text, &mut deps);
                }
            }
        }
    }
    Ok(MemberManifest {
        package_name,
        manifest_path: rel_path.to_string(),
        edition,
        edition_workspace,
        rust_version,
        rust_version_workspace,
        deps,
    })
}

fn collect_dep_table(
    tbl: &toml::Table,
    manifest_path: &str,
    section: &str,
    text: &str,
    out: &mut Vec<DeclaredDep>,
) {
    let section_header = format!("[{section}]");
    let section_start = text
        .lines()
        .position(|l| l.trim() == section_header)
        .unwrap_or(0);
    for (alias, val) in tbl {
        let line = find_toml_key_line(text, section_start, alias);
        let (name, version, source, workspace_inherited) = parse_dep_entry(alias, val);
        out.push(DeclaredDep {
            name,
            alias: alias.clone(),
            manifest_path: manifest_path.to_string(),
            section: section.to_string(),
            line,
            version,
            source,
            workspace_inherited,
        });
    }
}

fn parse_dep_entry(alias: &str, val: &Value) -> (String, Option<String>, DepSource, bool) {
    if let Some(ver) = val.as_str() {
        return (
            alias.to_string(),
            Some(ver.to_string()),
            DepSource::Registry,
            false,
        );
    }
    let Some(t) = val.as_table() else {
        return (alias.to_string(), None, DepSource::Registry, false);
    };
    let name = str_field(t, "package").unwrap_or_else(|| alias.to_string());
    let ws_inh = t.get("workspace").and_then(Value::as_bool) == Some(true);
    let version = str_field(t, "version");
    let source = if ws_inh {
        DepSource::Workspace
    } else if let Some(url) = str_field(t, "git") {
        DepSource::Git {
            url,
            tag: str_field(t, "tag"),
            branch: str_field(t, "branch"),
            rev: str_field(t, "rev"),
        }
    } else if let Some(path) = str_field(t, "path") {
        DepSource::Path { path }
    } else {
        DepSource::Registry
    };
    (name, version, source, ws_inh)
}
