//! Deterministic directory walker and file kind classifier.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use walkdir::WalkDir;

use crate::config::LintConfig;
use crate::glob::{matches_any_glob, normalize_rel_path};
use crate::model::CheckError;

/// Classified source file kind used for rule dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileKind {
    Css,
    Rust,
    Html,
    Script,
    CargoConfig,
    Other,
}

impl FileKind {
    /// Classifies a normalized repository-relative path by filename and extension.
    #[must_use]
    pub fn from_rel_path(rel: &str) -> Self {
        if rel == ".cargo/config.toml" || rel.ends_with("/.cargo/config.toml") {
            return Self::CargoConfig;
        }
        match rel.to_ascii_lowercase().rsplit('.').next() {
            Some("css") => Self::Css,
            Some("rs") => Self::Rust,
            Some("html" | "htm") => Self::Html,
            Some("ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs") => Self::Script,
            _ => Self::Other,
        }
    }
}

/// Raw bytes and metadata for one file selected for scanning.
#[derive(Debug, Clone)]
pub struct ScannedFile {
    pub rel_path: String,
    pub abs_path: PathBuf,
    pub kind: FileKind,
    pub raw_bytes: Vec<u8>,
}

/// Walks `config.scan_paths` (or `root` if empty), applies ignore globs, and returns sorted files.
pub fn walk_files(root: &Path, config: &LintConfig) -> Result<Vec<ScannedFile>, CheckError> {
    let mut found = BTreeMap::new();
    let targets: Vec<PathBuf> = if config.scan_paths.is_empty() {
        vec![root.to_path_buf()]
    } else {
        config.scan_paths.iter().map(|p| root.join(p)).collect()
    };
    for target in targets.into_iter().filter(|p| p.exists()) {
        if target.is_file() {
            register_file(root, &target, config, &mut found)?;
            continue;
        }
        let walker = WalkDir::new(&target)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| should_descend(root, e.path(), e.file_type().is_dir(), config));
        for entry in walker {
            let entry = entry.map_err(|e| CheckError::Io {
                path: target.display().to_string(),
                source: std::io::Error::other(e.to_string()),
            })?;
            if entry.file_type().is_file() {
                register_file(root, entry.path(), config, &mut found)?;
            }
        }
    }
    Ok(found.into_values().collect())
}

fn should_descend(root: &Path, path: &Path, is_dir: bool, cfg: &LintConfig) -> bool {
    let Ok(rel) = path.strip_prefix(root) else {
        return true;
    };
    let s = normalize_rel_path(rel);
    if !is_dir || s.is_empty() {
        return true;
    }
    let name = s.rsplit('/').next().unwrap_or(&s);
    !matches!(name, "target" | ".git" | "node_modules")
        && !matches_any_glob(&cfg.ignore_globs, &s)
        && !matches_any_glob(&cfg.ignore_globs, &format!("{s}/x"))
}

fn register_file(
    root: &Path,
    abs: &Path,
    cfg: &LintConfig,
    out: &mut BTreeMap<String, ScannedFile>,
) -> Result<(), CheckError> {
    let rel_path = normalize_rel_path(abs.strip_prefix(root).unwrap_or(abs));
    let kind = FileKind::from_rel_path(&rel_path);
    if kind == FileKind::Other || matches_any_glob(&cfg.ignore_globs, &rel_path) {
        return Ok(());
    }
    let raw_bytes = fs::read(abs).map_err(|source| CheckError::Io {
        path: abs.display().to_string(),
        source,
    })?;
    out.insert(
        rel_path.clone(),
        ScannedFile {
            rel_path,
            abs_path: abs.to_path_buf(),
            kind,
            raw_bytes,
        },
    );
    Ok(())
}
