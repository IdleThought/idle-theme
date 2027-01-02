//! Repository-wide hygiene checks: zero Node, zero CDN, UTF-8/LF, path/user privacy, and `.run/`.

use std::fs;
use std::path::Path;

use walkdir::WalkDir;

use crate::TaskResult;

const SKIP_DIRS: &[&str] = &[".git", "target", ".idea", "runnable-executable"];
const IGNORED_LOCAL_FILES: &[&str] = &[
    "docs/spec/000-ecosystem-audit.md",
    "docs/spec/000-ecosystem-inventory.json",
    ".cargo/config.local.toml",
    ".idle-theme-consumers.local.toml",
];
const BANNED_NODE_NAMES: &[&str] = &[
    "node_modules",
    "package.json",
    "package-lock.json",
    "pnpm-lock.yaml",
    "yarn.lock",
];
const BANNED_CDN_PARTS: &[(&str, &str)] = &[
    ("fonts.", "googleapis.com"),
    ("fonts.", "gstatic.com"),
    ("cdn.", "jsdelivr.net"),
    ("unpkg", ".com"),
    ("cdnjs.", "cloudflare.com"),
    ("img.", "shields.io"),
    ("badgen", ".net"),
];
const WIN_PATH_SEGMENTS: &[&str] = &["users/", "devl/", "program", "windows/", "temp/"];

/// Summary of repository-wide hygiene verification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HygieneReport {
    /// Total files inspected (excluding `.git`, `target`, `.idea`, and local-only files).
    pub files_scanned: usize,
    /// List of actionable hygiene issues (empty on pass).
    pub issues: Vec<String>,
}

/// Detects local absolute filesystem path leaks (triple-slash file URIs, Unix home, or Windows drive paths).
#[must_use]
pub fn find_local_path_leak(line: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    if !bytes.contains(&b'/') && !bytes.contains(&b':') {
        return None;
    }
    let lower = line.to_ascii_lowercase();
    find_local_path_leak_lower(line, &lower)
}

fn find_local_path_leak_lower(line: &str, lower: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    if !bytes.contains(&b'/') && !bytes.contains(&b':') {
        return None;
    }
    let file_uri = concat!("file", ":///");
    if let Some(pos) = lower.find(file_uri) {
        return Some(pos + 1);
    }
    for prefix in ["/users/", "/home/"] {
        let mut rest = lower;
        let mut offset = 0usize;
        while let Some(pos) = rest.find(prefix) {
            let abs = offset + pos;
            let after = &rest[pos + prefix.len()..];
            let seg_len = after
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-' || *b == b'.')
                .count();
            if seg_len > 0 && after.as_bytes().get(seg_len) == Some(&b'/') {
                return Some(abs + 1);
            }
            offset = abs + prefix.len();
            rest = after;
        }
    }
    for i in 0..bytes.len().saturating_sub(3) {
        if !bytes[i].is_ascii_alphabetic() || bytes[i + 1] != b':' {
            continue;
        }
        let prev_ok = i == 0 || (!bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_');
        if !prev_ok {
            continue;
        }
        if bytes[i + 2] == b'\\' && (bytes[i + 3].is_ascii_alphanumeric() || bytes[i + 3] == b'\\')
        {
            return Some(i + 1);
        }
        if bytes[i + 2] == b'/' {
            let tail = &lower[i + 3..];
            if WIN_PATH_SEGMENTS.iter().any(|seg| tail.starts_with(seg)) {
                return Some(i + 1);
            }
        }
    }
    None
}

/// Detects runtime OS username leaks outside the public `IdleThought` handle.
#[must_use]
pub fn find_username_leak(line: &str, os_user: Option<&str>) -> Option<usize> {
    let user = os_user?.trim();
    if user.len() < 3 {
        return None;
    }
    let needle = user.to_ascii_lowercase();
    let lower = line.to_ascii_lowercase();
    find_username_leak_lower(&lower, Some(&needle))
}

fn find_username_leak_lower(lower: &str, needle: Option<&str>) -> Option<usize> {
    let needle = needle?;
    let mut start = 0usize;
    while let Some(rel_pos) = lower[start..].find(needle) {
        let pos = start + rel_pos;
        let word_start = lower[..pos]
            .rfind(|c: char| !c.is_ascii_alphanumeric())
            .map_or(0, |idx| idx + 1);
        let word_end = lower[pos..]
            .find(|c: char| !c.is_ascii_alphanumeric())
            .map_or(lower.len(), |off| pos + off);
        if &lower[word_start..word_end] != "idlethought" {
            return Some(pos + 1);
        }
        start = pos + needle.len();
    }
    None
}

/// Performs structural and XML-entity checks on a `.run/*.run.xml` configuration file.
#[must_use]
pub fn check_run_xml_basic(rel: &str, text: &str) -> Vec<String> {
    let mut issues = Vec::new();
    for required in [
        "<component name=\"ProjectRunConfigurationManager\">",
        "</component>",
        "$PROJECT_DIR$",
    ] {
        if !text.contains(required) {
            issues.push(format!("{rel}: missing required marker '{required}'"));
        }
    }
    let is_cargo = text.contains("type=\"CargoCommandRunConfiguration\"");
    let is_shell = text.contains("type=\"ShConfigurationType\"");
    if !is_cargo && !is_shell {
        issues.push(format!(
            "{rel}: missing required configuration type (CargoCommandRunConfiguration or ShConfigurationType)"
        ));
    }
    if is_cargo && text.contains("name=\"command\" value=\"xtask ") {
        issues.push(format!(
            "{rel}: Cargo alias 'xtask ...' is rejected by IntelliJ IDEA 2026.3; use 'run --package xtask -- <subcommand>'"
        ));
    }
    let bytes = text.as_bytes();
    for (idx, &b) in bytes.iter().enumerate() {
        if b != b'&' {
            continue;
        }
        let tail = &text[idx..];
        let valid_entity = ["&amp;", "&lt;", "&gt;", "&quot;", "&apos;"]
            .iter()
            .any(|ent| tail.starts_with(ent));
        if !valid_entity {
            let line = text[..idx].bytes().filter(|&c| c == b'\n').count() + 1;
            issues.push(format!("{rel}:{line}: unescaped '&' in XML"));
        }
    }
    issues
}

/// Walks the repository and enforces Node, CDN, encoding, privacy, `.gitignore`, and `.run/` checks.
pub fn run_repo_hygiene(root: &Path) -> TaskResult<HygieneReport> {
    let os_user_lower = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .ok()
        .map(|u| u.trim().to_ascii_lowercase())
        .filter(|u| u.len() >= 3);
    let mut issues = Vec::new();
    let mut files_scanned = 0usize;
    let banned_hosts: Vec<String> = BANNED_CDN_PARTS
        .iter()
        .map(|(a, b)| format!("{a}{b}"))
        .collect();

    check_gitignore_entries(root, &mut issues);

    let walker = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| {
            let name = entry.file_name().to_string_lossy();
            !(entry.file_type().is_dir() && SKIP_DIRS.contains(&name.as_ref()))
        });

    for entry in walker {
        let entry = entry.map_err(|e| format!("walkdir error: {e}"))?;
        let name = entry.file_name().to_string_lossy();
        let rel = entry
            .path()
            .strip_prefix(root)
            .unwrap_or(entry.path())
            .to_string_lossy()
            .replace('\\', "/");
        if BANNED_NODE_NAMES.contains(&name.as_ref()) {
            issues.push(format!("{rel}: forbidden Node.js artifact"));
            continue;
        }
        if !entry.file_type().is_file() || IGNORED_LOCAL_FILES.contains(&rel.as_str()) {
            continue;
        }
        files_scanned += 1;
        inspect_file(
            entry.path(),
            &rel,
            &banned_hosts,
            os_user_lower.as_deref(),
            &mut issues,
        );
    }

    Ok(HygieneReport {
        files_scanned,
        issues,
    })
}

fn check_gitignore_entries(root: &Path, issues: &mut Vec<String>) {
    let path = root.join(".gitignore");
    let Ok(text) = fs::read_to_string(&path) else {
        issues.push(".gitignore: missing root .gitignore".to_string());
        return;
    };
    for required in [
        "/runnable-executable",
        "docs/spec/000-ecosystem-audit.md",
        "docs/spec/000-ecosystem-inventory.json",
        ".idle-theme-consumers.local.toml",
    ] {
        if !text.lines().any(|line| line.trim() == required) {
            issues.push(format!(".gitignore: missing ignore entry '{required}'"));
        }
    }
}

fn inspect_file(
    abs: &Path,
    rel: &str,
    banned_hosts: &[String],
    os_user: Option<&str>,
    issues: &mut Vec<String>,
) {
    let bytes = match fs::read(abs) {
        Ok(b) => b,
        Err(err) => {
            issues.push(format!("{rel}: failed to read file: {err}"));
            return;
        }
    };
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        issues.push(format!("{rel}: contains UTF-8 BOM"));
    }
    let Ok(text) = core::str::from_utf8(&bytes) else {
        issues.push(format!("{rel}: invalid UTF-8 bytes"));
        return;
    };
    if bytes.contains(&b'\r') {
        issues.push(format!("{rel}: contains CR/CRLF line endings"));
    }
    let check_cdn = !rel.starts_with("crates/idle-theme-check/tests/fixtures/");
    let mut lower = String::new();
    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        lower.clear();
        lower.push_str(line);
        lower.make_ascii_lowercase();
        if check_cdn && let Some(host) = banned_hosts.iter().find(|h| lower.contains(h.as_str())) {
            issues.push(format!(
                "{rel}:{line_no}: forbidden external CDN host '{host}'"
            ));
        }
        if let Some(col) = find_local_path_leak_lower(line, &lower) {
            issues.push(format!("{rel}:{line_no}:{col}: local absolute path leak"));
        }
        if let Some(col) = find_username_leak_lower(&lower, os_user) {
            issues.push(format!("{rel}:{line_no}:{col}: local OS username leak"));
        }
    }
    if rel.starts_with(".run/") && rel.ends_with(".run.xml") {
        issues.extend(check_run_xml_basic(rel, text));
    }
}
