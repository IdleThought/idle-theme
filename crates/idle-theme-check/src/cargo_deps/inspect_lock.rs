//! `Cargo.lock` duplicate/skew analyzer and TOML line-lookup helpers for `cargo_deps::inspect`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::Deserialize;
use toml::Value;

use crate::cargo_deps::inspect::{LockfileDuplicate, LockfileSnapshot};
use crate::cargo_deps::semver::{compat_track, parse_lock_version};
use crate::model::CheckError;

#[derive(Deserialize)]
struct RawLockfile {
    #[serde(default)]
    package: Vec<RawLockPackage>,
}

#[derive(Deserialize)]
struct RawLockPackage {
    name: String,
    version: String,
    source: Option<String>,
}

pub(crate) fn inspect_lockfile(lock_abs: &Path) -> Result<LockfileSnapshot, CheckError> {
    let text = read_utf8(lock_abs, "Cargo.lock")?;
    let parsed: RawLockfile = parse_toml(&text, "Cargo.lock")?;
    let mut versions_by_name: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut first_line_by_name: BTreeMap<String, usize> = BTreeMap::new();

    for (idx, line) in text.lines().enumerate() {
        if let Some(rest) = line.trim().strip_prefix("name = \"")
            && let Some(name) = rest.strip_suffix('"')
        {
            first_line_by_name
                .entry(name.to_string())
                .or_insert(idx + 1);
        }
    }
    for pkg in parsed.package {
        if pkg.source.is_none() {
            continue;
        }
        versions_by_name
            .entry(pkg.name)
            .or_default()
            .insert(pkg.version);
    }

    let mut packages = BTreeMap::new();
    let mut multi_major = Vec::new();
    let mut patch_skew = Vec::new();
    for (name, ver_set) in versions_by_name {
        let versions: Vec<String> = ver_set.into_iter().collect();
        let line = first_line_by_name.get(&name).copied().unwrap_or(1);
        if versions.len() >= 2 {
            classify_duplicate(&name, &versions, line, &mut multi_major, &mut patch_skew);
        }
        packages.insert(name, versions);
    }
    Ok(LockfileSnapshot {
        packages,
        multi_major,
        patch_skew,
    })
}

fn classify_duplicate(
    name: &str,
    versions: &[String],
    line: usize,
    multi_major: &mut Vec<LockfileDuplicate>,
    patch_skew: &mut Vec<LockfileDuplicate>,
) {
    let mut tracks = BTreeSet::new();
    let mut by_track: BTreeMap<(u64, u64, u64), usize> = BTreeMap::new();
    for v in versions {
        if let Some((maj, min, pat)) = parse_lock_version(v) {
            let t = compat_track(maj, min, pat);
            tracks.insert(t);
            *by_track.entry(t).or_insert(0) += 1;
        }
    }
    let dup = LockfileDuplicate {
        name: name.to_string(),
        versions: versions.to_vec(),
        line,
    };
    if tracks.len() >= 2 {
        multi_major.push(dup);
    } else if by_track.values().any(|c| *c >= 2) {
        patch_skew.push(dup);
    }
}

pub(crate) fn find_toml_key_line(text: &str, section_start: usize, key: &str) -> usize {
    for (idx, line) in text.lines().enumerate().skip(section_start) {
        let trimmed = line.trim();
        if idx > section_start && trimmed.starts_with('[') && !trimmed.starts_with("[[") {
            break;
        }
        if let Some((lhs, _)) = trimmed.split_once('=')
            && lhs.trim().trim_matches('"') == key
        {
            return idx + 1;
        }
    }
    section_start + 1
}

pub(crate) fn pkg_str_or_ws(pkg: &toml::Table, key: &str) -> (Option<String>, bool) {
    match pkg.get(key) {
        Some(Value::String(s)) => (Some(s.clone()), false),
        Some(Value::Table(t)) if t.get("workspace").and_then(Value::as_bool) == Some(true) => {
            (None, true)
        }
        _ => (None, false),
    }
}

pub(crate) fn str_field(tbl: &toml::Table, key: &str) -> Option<String> {
    tbl.get(key).and_then(Value::as_str).map(str::to_string)
}

pub(crate) fn str_array(tbl: &toml::Table, key: &str) -> Vec<String> {
    tbl.get(key)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn read_utf8(path: &Path, label: &str) -> Result<String, CheckError> {
    fs::read_to_string(path).map_err(|source| CheckError::Io {
        path: label.to_string(),
        source,
    })
}

pub(crate) fn parse_toml<T: serde::de::DeserializeOwned>(
    text: &str,
    label: &str,
) -> Result<T, CheckError> {
    toml::from_str(text).map_err(|err| CheckError::ConfigParse {
        path: label.to_string(),
        message: err.to_string(),
    })
}
