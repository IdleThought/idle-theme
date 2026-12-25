//! Dependency purity checks for `core`, `icons`, `css`, and headless `dioxus`.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

/// Crates that must never enter `idle-theme-dioxus` normal dependency edges.
pub const BANNED_DIOXUS_CRATES: &[&str] = &[
    "dioxus-desktop",
    "wry",
    "tao",
    "gtk",
    "gtk-sys",
    "gtk3",
    "gtk4",
    "webkit2gtk",
    "webkit2gtk-sys",
    "webview2",
    "webview2-com",
    "webview2-com-sys",
    "tokio",
    "windows-sys",
    "rfd",
];

const BANNED_DIOXUS_PREFIXES: &[&str] = &["webkit2gtk-", "webview2-", "gtk-", "gtk3-", "gtk4-"];

/// Extracts the exact crate name from a `cargo tree --prefix none` output line.
#[must_use]
pub fn extract_crate_name(line: &str) -> Option<&str> {
    let trimmed = line.trim_start_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_');
    let name = trimmed.split_whitespace().next()?;
    if name.is_empty() { None } else { Some(name) }
}

/// Validates that direct normal dependencies of `pkg` match `expected` exactly.
pub fn validate_direct_deps(pkg: &str, stdout: &str, expected: &[&str]) -> Result<(), Vec<String>> {
    let mut found = BTreeSet::new();
    for line in stdout.lines().skip(1) {
        if let Some(name) = extract_crate_name(line) {
            found.insert(name.to_string());
        }
    }
    let want: BTreeSet<String> = expected.iter().map(|s| (*s).to_string()).collect();
    if found == want {
        return Ok(());
    }
    let mut errors = Vec::new();
    for extra in found.difference(&want) {
        errors.push(format!("{pkg}: unexpected direct dependency '{extra}'"));
    }
    for missing in want.difference(&found) {
        errors.push(format!(
            "{pkg}: missing expected direct dependency '{missing}'"
        ));
    }
    Err(errors)
}

/// Validates that no banned crate name or banned prefix appears in `cargo tree` output.
pub fn validate_banned_crates(pkg: &str, stdout: &str, banned: &[&str]) -> Result<(), Vec<String>> {
    let banned_set: BTreeSet<&str> = banned.iter().copied().collect();
    let mut hits = BTreeSet::new();
    for line in stdout.lines().skip(1) {
        let Some(name) = extract_crate_name(line) else {
            continue;
        };
        let prefix_hit = BANNED_DIOXUS_PREFIXES
            .iter()
            .any(|prefix| name.starts_with(prefix));
        if banned_set.contains(name) || prefix_hit {
            hits.insert(name.to_string());
        }
    }
    if hits.is_empty() {
        Ok(())
    } else {
        Err(hits
            .into_iter()
            .map(|name| format!("{pkg}: forbidden dependency '{name}' found"))
            .collect())
    }
}

/// Runs `cargo tree` purity checks for `core`, `icons`, `css`, and `dioxus`.
pub fn run_dependency_purity(root: &Path, offline: bool) -> Result<String, Vec<String>> {
    let mut errors = Vec::new();
    let mut summary = Vec::new();

    for (pkg, expected) in [
        ("idle-theme-core", &["serde", "thiserror"][..]),
        ("idle-theme-icons", &[][..]),
        ("idle-theme-css", &["idle-theme-core"][..]),
    ] {
        match run_cargo_tree(root, pkg, true, offline) {
            Ok(out) => match validate_direct_deps(pkg, &out, expected) {
                Ok(()) => summary.push(format!("{pkg}=[{}]", expected.join(","))),
                Err(errs) => errors.extend(errs),
            },
            Err(err) => errors.push(err),
        }
    }

    match run_cargo_tree(root, "idle-theme-dioxus", false, offline) {
        Ok(out) => match validate_banned_crates("idle-theme-dioxus", &out, BANNED_DIOXUS_CRATES) {
            Ok(()) => summary.push("idle-theme-dioxus=headless".to_string()),
            Err(errs) => errors.extend(errs),
        },
        Err(err) => errors.push(err),
    }

    if errors.is_empty() {
        Ok(summary.join(" "))
    } else {
        Err(errors)
    }
}

fn run_cargo_tree(
    root: &Path,
    pkg: &str,
    depth_one: bool,
    offline: bool,
) -> Result<String, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = Command::new(cargo);
    cmd.current_dir(root).arg("tree");
    if offline {
        cmd.arg("--offline");
    }
    cmd.args(["-p", pkg, "--edges", "normal"]);
    if depth_one {
        cmd.args(["--depth", "1"]);
    }
    cmd.args(["--prefix", "none"]);

    let output = cmd
        .output()
        .map_err(|e| format!("failed to run cargo tree for {pkg}: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("cargo tree failed for {pkg}: {}", stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
