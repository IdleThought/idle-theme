//! Read-only release readiness verification, SemVer validation, and version bump helper.

use std::fs;
use std::path::Path;
use std::process::Command;

use idle_theme_check::{
    DeterminismStatus, LintConfig, run_lint, verify_all_builtin_wcag, verify_determinism,
};

use crate::TaskResult;

/// Validates a strict SemVer 2.0.0 version string (rejects leading `v` and leading zeros).
#[must_use]
pub fn is_valid_semver(version: &str) -> bool {
    if version.is_empty() || version.starts_with('v') {
        return false;
    }
    let (core_pre, build_opt) = match version.split_once('+') {
        Some((a, b)) => (a, Some(b)),
        None => (version, None),
    };
    if let Some(build) = build_opt
        && (build.is_empty() || !valid_dot_identifiers(build, false))
    {
        return false;
    }
    let (core, pre_opt) = match core_pre.split_once('-') {
        Some((a, b)) => (a, Some(b)),
        None => (core_pre, None),
    };
    if let Some(pre) = pre_opt
        && (pre.is_empty() || !valid_dot_identifiers(pre, true))
    {
        return false;
    }
    let mut parts = core.split('.');
    let (Some(major), Some(minor), Some(patch), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    valid_numeric_part(major) && valid_numeric_part(minor) && valid_numeric_part(patch)
}

fn valid_numeric_part(part: &str) -> bool {
    !part.is_empty()
        && part.bytes().all(|b| b.is_ascii_digit())
        && (part == "0" || !part.starts_with('0'))
}

fn valid_dot_identifiers(input: &str, check_leading_zero: bool) -> bool {
    input.split('.').all(|id| {
        if id.is_empty() {
            return false;
        }
        if !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return false;
        }
        let all_digits = id.bytes().all(|b| b.is_ascii_digit());
        if check_leading_zero && all_digits {
            return id == "0" || !id.starts_with('0');
        }
        true
    })
}

/// Reads `[workspace.package].version` from root `Cargo.toml` text.
pub fn read_workspace_version(cargo_toml: &str) -> TaskResult<String> {
    extract_workspace_version(cargo_toml)
}

fn extract_workspace_version(cargo_toml: &str) -> TaskResult<String> {
    let mut in_section = false;
    for line in cargo_toml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_section = trimmed == "[workspace.package]";
            continue;
        }
        if in_section
            && let Some(rest) = trimmed.strip_prefix("version")
            && let Some(after_eq) = rest.trim_start().strip_prefix('=')
        {
            let val = after_eq.trim().trim_matches('"');
            if !val.is_empty() {
                return Ok(val.to_string());
            }
        }
    }
    Err("could not locate version under [workspace.package] in Cargo.toml".to_string())
}

/// Replaces `[workspace.package].version` while preserving LF line endings and comments.
pub fn update_workspace_version(cargo_toml: &str, new_version: &str) -> TaskResult<String> {
    if !is_valid_semver(new_version) {
        return Err(format!("invalid SemVer version '{new_version}'"));
    }
    let mut in_section = false;
    let mut replaced = false;
    let mut out = Vec::new();
    for line in cargo_toml.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            in_section = trimmed == "[workspace.package]";
            out.push(line.to_string());
            continue;
        }
        if in_section
            && !replaced
            && let Some(rest) = trimmed.strip_prefix("version")
            && rest.trim_start().starts_with('=')
        {
            let indent_len = line.len() - line.trim_start().len();
            let indent = &line[..indent_len];
            out.push(format!("{indent}version = \"{new_version}\""));
            replaced = true;
            continue;
        }
        out.push(line.to_string());
    }
    if !replaced {
        return Err("could not locate version under [workspace.package] in Cargo.toml".to_string());
    }
    let mut rendered = out.join("\n");
    if cargo_toml.ends_with('\n') {
        rendered.push('\n');
    }
    Ok(rendered)
}

/// Runs read-only release readiness verification and prints the manual release checklist.
pub fn run_release_prep(
    root: &Path,
    explicit_version: Option<&str>,
    _dry_run: bool,
) -> TaskResult<bool> {
    let cargo_path = root.join("Cargo.toml");
    let cargo_toml =
        fs::read_to_string(&cargo_path).map_err(|e| format!("read Cargo.toml: {e}"))?;
    let current = extract_workspace_version(&cargo_toml)?;
    let target = explicit_version.unwrap_or(&current);

    let semver_ok = is_valid_semver(target);
    if !semver_ok {
        eprintln!("[FAIL] Invalid SemVer version '{target}'.");
        return Ok(false);
    }

    let manifest_ver = read_manifest_version(&root.join("ai/manifest.json"));
    let manifest_ok = manifest_ver.as_deref() == Some(current.as_str());
    let det_ok = verify_determinism(&root.join("ai"), &root.join("ts"))
        .map(|r| {
            r.ok && r.entries.len() == 10
                && r.entries
                    .iter()
                    .all(|e| e.status == DeterminismStatus::Match)
        })
        .unwrap_or(false);
    let wcag_ok = verify_all_builtin_wcag().failures.is_empty();
    let lint_ok = LintConfig::load_for_root(root, None)
        .and_then(|cfg| run_lint(root, &cfg))
        .map(|r| !r.has_errors())
        .unwrap_or(false);
    let tag = format!("v{target}");
    let tag_free = check_tag_available(root, &tag);
    let dirty_count = count_dirty_paths(root);

    println!("=== idle-theme release-prep (target {tag}, current {current}) ===");
    println!("Mode: read-only dry-run (no files modified, no git mutations executed).");
    println!("  [PASS] SemVer valid: {target}");
    print_status("ai/manifest.json version matches Cargo.toml", manifest_ok);
    print_status("determinism (10/10 ai/ + ts/ SHA-256 Match)", det_ok);
    print_status("WCAG 2.1 matrix (16x11, 0 failures)", wcag_ok);
    print_status("idle-theme-check lint (0 errors)", lint_ok);
    print_status(&format!("git tag '{tag}' is available"), tag_free);
    match dirty_count {
        Some(0) => println!("  [READY] git working tree clean"),
        Some(n) => {
            println!("  [PENDING] {n} uncommitted path(s) -- commit manually before tagging")
        }
        None => println!("  [INFO] git status unavailable"),
    }

    print_manual_checklist(&current, target, &tag);
    Ok(manifest_ok && det_ok && wcag_ok && lint_ok && tag_free)
}

/// Updates `[workspace.package].version` in root `Cargo.toml` (unless `dry_run` is true).
pub fn run_bump(root: &Path, new_version: &str, dry_run: bool) -> TaskResult<bool> {
    let cargo_path = root.join("Cargo.toml");
    let cargo_toml =
        fs::read_to_string(&cargo_path).map_err(|e| format!("read Cargo.toml: {e}"))?;
    let current = extract_workspace_version(&cargo_toml)?;
    let updated = update_workspace_version(&cargo_toml, new_version)?;
    if dry_run {
        println!("[DRY-RUN] Would bump workspace.package.version: {current} -> {new_version}");
        return Ok(true);
    }
    fs::write(&cargo_path, updated.as_bytes()).map_err(|e| format!("write Cargo.toml: {e}"))?;
    println!("[PASS] Bumped workspace.package.version: {current} -> {new_version}");
    println!("Next: cargo xtask export-contract && cargo xtask export-ts --out ts");
    Ok(true)
}

fn read_manifest_version(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("\"idle_theme_version\"")
            && let Some(after) = rest.trim_start().strip_prefix(':')
        {
            let val = after.trim().trim_end_matches(',').trim_matches('"');
            return Some(val.to_string());
        }
    }
    None
}

/// Returns `true` when `git tag -l <tag>` stdout reports no matching tags.
pub(crate) fn is_tag_list_empty(stdout: &str) -> bool {
    stdout.trim().is_empty()
}

/// Checks whether `tag` is currently unused in git (fails open if git is unavailable).
pub(crate) fn check_tag_available(root: &Path, tag: &str) -> bool {
    let Ok(out) = Command::new("git")
        .current_dir(root)
        .args(["tag", "-l", tag])
        .output()
    else {
        return true;
    };
    if !out.status.success() {
        return true;
    }
    is_tag_list_empty(&String::from_utf8_lossy(&out.stdout))
}

fn count_dirty_paths(root: &Path) -> Option<usize> {
    let out = Command::new("git")
        .current_dir(root)
        .args(["status", "--porcelain"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|l| !l.trim().is_empty())
            .count(),
    )
}

fn print_status(label: &str, ok: bool) {
    let tag = if ok { "PASS" } else { "FAIL" };
    println!("  [{tag}] {label}");
}

/// Builds sequentially numbered manual release checklist lines (`1..=5` or `1..=7`).
#[must_use]
pub fn format_manual_checklist(current: &str, target: &str, tag: &str) -> Vec<String> {
    let mut steps = Vec::with_capacity(7);
    if current != target {
        steps.push(format!("cargo xtask bump {target}"));
        steps.push("cargo xtask export-contract && cargo xtask export-ts --out ts".to_string());
    }
    steps.push("cargo xtask check".to_string());
    steps.push("Review git status and stage intended files manually (git add ...)".to_string());
    steps.push(format!("git commit -m \"release: {tag}\""));
    steps.push(format!("git tag -a {tag} -m \"idle-theme {tag}\""));
    steps.push("git push origin main --tags".to_string());
    steps
        .into_iter()
        .enumerate()
        .map(|(idx, step)| format!("{}. {step}", idx + 1))
        .collect()
}

fn print_manual_checklist(current: &str, target: &str, tag: &str) {
    println!("\nManual release checklist:");
    for line in format_manual_checklist(current, target, tag) {
        println!("  {line}");
    }
    println!("\nConsumer Cargo.toml snippet:");
    println!(
        "  idle-theme-core   = {{ git = \"https://github.com/IdleThought/idle-theme.git\", tag = \"{tag}\" }}"
    );
    println!(
        "  idle-theme-css    = {{ git = \"https://github.com/IdleThought/idle-theme.git\", tag = \"{tag}\" }}"
    );
    println!(
        "  idle-theme-icons  = {{ git = \"https://github.com/IdleThought/idle-theme.git\", tag = \"{tag}\" }}"
    );
    println!(
        "  idle-theme-dioxus = {{ git = \"https://github.com/IdleThought/idle-theme.git\", tag = \"{tag}\" }}"
    );
    println!(
        "  idle-theme-check  = {{ git = \"https://github.com/IdleThought/idle-theme.git\", tag = \"{tag}\", default-features = false }}"
    );
}
