//! Pure-`std` no-follow filesystem, path comparison, and formatting helpers for `sweep_target`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::sweep_target::TargetWipeSummary;

/// Returns `true` when `meta` represents a symlink or Windows NTFS reparse point.
pub(crate) fn is_symlink_or_reparse_meta(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

/// Returns `true` when `path` exists and is a symlink or Windows NTFS reparse point.
pub(crate) fn is_symlink_or_reparse(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| is_symlink_or_reparse_meta(&meta))
}

/// Returns `true` when `path` is a real directory (not a symlink or reparse point).
pub(crate) fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| !is_symlink_or_reparse_meta(&meta) && meta.is_dir())
}

/// Computes the total byte size of `path` without following symlinks or reparse points.
pub(crate) fn dir_size_no_follow(path: &Path) -> u64 {
    let Ok(root_meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if is_symlink_or_reparse_meta(&root_meta) {
        return 0;
    }
    if root_meta.is_file() {
        return root_meta.len();
    }
    if !root_meta.is_dir() {
        return 0;
    }
    let mut total = 0u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if is_symlink_or_reparse_meta(&meta) {
                continue;
            }
            if meta.is_file() {
                total = total.saturating_add(meta.len());
            } else if meta.is_dir() {
                stack.push(entry.path());
            }
        }
    }
    total
}

/// Computes `(total_bytes, newest_mtime)` inside `dir` in a single no-follow pass.
pub(crate) fn dir_stats_no_follow(dir: &Path) -> (u64, SystemTime) {
    let Ok(root_meta) = fs::symlink_metadata(dir) else {
        return (0, SystemTime::UNIX_EPOCH);
    };
    if is_symlink_or_reparse_meta(&root_meta) {
        return (0, SystemTime::UNIX_EPOCH);
    }
    if root_meta.is_file() {
        return (
            root_meta.len(),
            root_meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
        );
    }
    if !root_meta.is_dir() {
        return (0, SystemTime::UNIX_EPOCH);
    }
    let mut total = 0u64;
    let mut newest: Option<SystemTime> = None;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if is_symlink_or_reparse_meta(&meta) {
                continue;
            }
            if meta.is_file() {
                total = total.saturating_add(meta.len());
                if let Ok(modified) = meta.modified() {
                    newest = Some(newest.map_or(modified, |prev| prev.max(modified)));
                }
            } else if meta.is_dir() {
                stack.push(entry.path());
            }
        }
    }
    let mtime = newest
        .or_else(|| root_meta.modified().ok())
        .unwrap_or(SystemTime::UNIX_EPOCH);
    (total, mtime)
}

/// Recursively removes a file or directory without following symlinks or reparse points.
pub(crate) fn remove_dir_no_follow(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("failed to stat {}: {e}", path.display()))?;
    if is_symlink_or_reparse_meta(&meta) {
        return Err(format!(
            "refusing to follow or remove symlink/reparse point {}",
            path.display()
        ));
    }
    if !meta.is_dir() {
        return fs::remove_file(path)
            .map_err(|e| format!("failed to remove file {}: {e}", path.display()));
    }
    let entries =
        fs::read_dir(path).map_err(|e| format!("failed to read dir {}: {e}", path.display()))?;
    for entry in entries {
        let entry =
            entry.map_err(|e| format!("failed to read dir entry in {}: {e}", path.display()))?;
        remove_dir_no_follow(&entry.path())?;
    }
    fs::remove_dir(path).map_err(|e| format!("failed to remove dir {}: {e}", path.display()))
}

/// Normalizes a path for exact equality and ancestry comparisons across platforms.
pub(crate) fn normalize_for_compare(path: &Path) -> PathBuf {
    let resolved = resolve_with_existing_ancestor(path);
    let stripped = strip_windows_verbatim_prefix(&resolved);
    #[cfg(windows)]
    {
        PathBuf::from(stripped.to_string_lossy().to_ascii_lowercase())
    }
    #[cfg(not(windows))]
    {
        stripped
    }
}

/// Returns `true` when `ancestor` is a strict parent/ancestor directory of `descendant`.
pub(crate) fn is_strict_ancestor(ancestor: &Path, descendant: &Path) -> bool {
    let norm_anc = normalize_for_compare(ancestor);
    let norm_desc = normalize_for_compare(descendant);
    norm_anc != norm_desc && norm_desc.starts_with(&norm_anc)
}

/// Formats a byte count into a concise human-readable string.
pub(crate) fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let b = bytes as f64;
    if bytes >= 1024 * 1024 * 1024 {
        format!("{:.2} GiB", b / GIB)
    } else if bytes >= 1024 * 1024 {
        format!("{:.2} MiB", b / MIB)
    } else if bytes >= 1024 {
        format!("{:.1} KiB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

fn resolve_with_existing_ancestor(path: &Path) -> PathBuf {
    if let Ok(canon) = fs::canonicalize(path) {
        return canon;
    }
    let mut missing = Vec::new();
    let mut cursor = path;
    while let Some(parent) = cursor.parent() {
        if let Some(name) = cursor.file_name() {
            missing.push(name.to_os_string());
        }
        if let Ok(canon) = fs::canonicalize(parent) {
            let mut out = canon;
            for seg in missing.into_iter().rev() {
                out.push(seg);
            }
            return out;
        }
        cursor = parent;
    }
    path.to_path_buf()
}

fn strip_windows_verbatim_prefix(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let text = path.to_string_lossy();
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{rest}"));
        }
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
    }
    path.to_path_buf()
}

fn join_normalized_child(norm_dir: &Path, file_name: &std::ffi::OsStr) -> PathBuf {
    #[cfg(windows)]
    {
        norm_dir.join(file_name.to_string_lossy().to_ascii_lowercase())
    }
    #[cfg(not(windows))]
    {
        norm_dir.join(file_name)
    }
}

/// Recursively wipes entries inside `dir`, preserving `preserved_norm` and skipping symlinks.
pub(crate) fn wipe_dir_contents(
    dir: &Path,
    dir_norm: Option<&Path>,
    preserved_norm: Option<&Path>,
    dry_run: bool,
    summary: &mut TargetWipeSummary,
) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(err) => {
            summary
                .skipped_entries
                .push(format!("{}: read_dir failed: {err}", dir.display()));
            return;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(err) => {
                summary
                    .skipped_entries
                    .push(format!("{}: entry error: {err}", dir.display()));
                continue;
            }
        };
        let child = entry.path();
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(err) => {
                summary
                    .skipped_entries
                    .push(format!("{}: stat failed: {err}", child.display()));
                continue;
            }
        };
        if is_symlink_or_reparse_meta(&meta) {
            summary
                .skipped_entries
                .push(format!("symlink/reparse point: {}", child.display()));
            continue;
        }
        if let (Some(dn), Some(pres)) = (dir_norm, preserved_norm) {
            let child_norm = join_normalized_child(dn, &entry.file_name());
            if child_norm == pres {
                summary.preserved_exe = Some(child);
                continue;
            }
            if meta.is_dir() && pres.starts_with(&child_norm) {
                wipe_dir_contents(&child, Some(&child_norm), Some(pres), dry_run, summary);
                continue;
            }
        }
        if meta.is_dir() {
            wipe_dir_contents(&child, None, None, dry_run, summary);
            if dry_run {
                summary.removed_dirs += 1;
            } else {
                match fs::remove_dir(&child) {
                    Ok(()) => summary.removed_dirs += 1,
                    Err(err) => summary
                        .skipped_entries
                        .push(format!("{}: remove_dir failed: {err}", child.display())),
                }
            }
        } else if dry_run {
            summary.removed_files += 1;
            summary.bytes_reclaimed = summary.bytes_reclaimed.saturating_add(meta.len());
        } else {
            match fs::remove_file(&child) {
                Ok(()) => {
                    summary.removed_files += 1;
                    summary.bytes_reclaimed = summary.bytes_reclaimed.saturating_add(meta.len());
                }
                Err(err) => summary
                    .skipped_entries
                    .push(format!("{}: remove_file failed: {err}", child.display())),
            }
        }
    }
}
