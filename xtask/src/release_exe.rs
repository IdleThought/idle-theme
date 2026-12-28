//! Standalone release packaging into `runnable-executable/` and direct CLI launch.

use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::sweep_target;

/// Workspace package built for standalone desktop release packaging.
pub const APP_PACKAGE: &str = "idle-theme-studio";
/// Base binary name produced by `APP_PACKAGE`.
pub const APP_BIN_NAME: &str = "idle-theme-studio";
/// Gitignored staging directory for the standalone release executable.
pub const RUNNABLE_DIR_NAME: &str = "runnable-executable";

/// Summary of cleaning `target/release/` while preserving a running release executable.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReleaseCleanSummary {
    pub bytes_before: u64,
    pub bytes_reclaimed: u64,
    pub bytes_after: u64,
    pub removed_entire_dir: bool,
    pub preserved_exe: Option<PathBuf>,
    pub skipped_entries: Vec<String>,
}

/// Returns the platform-specific executable filename for `APP_BIN_NAME`.
#[must_use]
pub fn app_exe_filename() -> String {
    format!("{APP_BIN_NAME}{}", std::env::consts::EXE_SUFFIX)
}

/// Builds the release binary, verifies zero loose DLLs, stages it atomically, and cleans `target/`.
pub fn run_package_release(repo_root: &Path, keep_debug: bool) -> Result<(), String> {
    let cargo = resolve_cargo();
    println!("[package-release] building {APP_PACKAGE} (--release)...");
    let status = Command::new(cargo)
        .current_dir(repo_root)
        .args(["build", "--release", "-p", APP_PACKAGE])
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("failed to spawn cargo build --release: {e}"))?;
    if !status.success() {
        return Err(format!(
            "cargo build --release -p {APP_PACKAGE} failed with exit status {status}"
        ));
    }

    let target_dir = repo_root.join("target");
    let release_dir = target_dir.join("release");
    verify_no_loose_dlls(&release_dir)?;
    verify_no_pdb_files(&release_dir)?;

    let bin_name = app_exe_filename();
    let src_bin = release_dir.join(&bin_name);
    let staging_dir = repo_root.join(RUNNABLE_DIR_NAME);
    let staged = stage_binary_atomically(&src_bin, &staging_dir, &bin_name)?;
    verify_clean_staging_dir(&staging_dir, &bin_name)?;
    let staged_len = fs::metadata(&staged).map(|m| m.len()).unwrap_or(0);
    println!(
        "[package-release] staged {} ({})",
        staged.display(),
        sweep_target::format_bytes(staged_len)
    );

    if keep_debug {
        let exe = std::env::current_exe().ok();
        let cleaned = clean_release_dir_preserving_running_exe(&release_dir, exe.as_deref())?;
        println!(
            "[package-release --keep-debug] cleaned release/: before={} reclaimed={} after={} removed_dir={}",
            sweep_target::format_bytes(cleaned.bytes_before),
            sweep_target::format_bytes(cleaned.bytes_reclaimed),
            sweep_target::format_bytes(cleaned.bytes_after),
            cleaned.removed_entire_dir
        );
        if let Some(preserved) = &cleaned.preserved_exe {
            println!("  preserved running exe: {}", preserved.display());
        }
        for skipped in &cleaned.skipped_entries {
            eprintln!("  [WARN] skipped: {skipped}");
        }
        sweep_target::run(repo_root, &[])?;
    } else {
        let exe = std::env::current_exe().ok();
        let wiped = sweep_target::clean_target_preserving_exe(&target_dir, exe.as_deref(), false)?;
        println!(
            "[package-release] wiped target/: before={} reclaimed={} after={} files={} dirs={}",
            sweep_target::format_bytes(wiped.bytes_before),
            sweep_target::format_bytes(wiped.bytes_reclaimed),
            sweep_target::format_bytes(wiped.bytes_after),
            wiped.removed_files,
            wiped.removed_dirs
        );
        if let Some(preserved) = &wiped.preserved_exe {
            println!("  preserved running exe: {}", preserved.display());
        }
        for skipped in &wiped.skipped_entries {
            eprintln!("  [WARN] skipped: {skipped}");
        }
    }
    Ok(())
}

/// Launches the pre-packaged executable directly from `runnable-executable/` without invoking Cargo.
pub fn run_release(repo_root: &Path) -> Result<(), String> {
    let bin_name = app_exe_filename();
    let exe_path = repo_root.join(RUNNABLE_DIR_NAME).join(&bin_name);
    if !exe_path.is_file() {
        return Err(format!(
            "Release executable not found at {}. Run `cargo xtask package-release` (or 0. Build Studio (Desktop - Release)) first.",
            exe_path.display()
        ));
    }
    let status = Command::new(&exe_path)
        .current_dir(repo_root)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("failed to launch {}: {e}", exe_path.display()))?;
    if !status.success() {
        return Err(format!(
            "{} exited with status {status}",
            exe_path.display()
        ));
    }
    Ok(())
}

/// Fails if any loose `.dll` file is present directly inside `release_dir`.
pub(crate) fn verify_no_loose_dlls(release_dir: &Path) -> Result<(), String> {
    let entries = fs::read_dir(release_dir)
        .map_err(|e| format!("failed to read release dir {}: {e}", release_dir.display()))?;
    let mut dlls = Vec::new();
    for entry in entries {
        let entry =
            entry.map_err(|e| format!("failed to read entry in {}: {e}", release_dir.display()))?;
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            continue;
        }
        let is_dll = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("dll"));
        if is_dll {
            dlls.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    if dlls.is_empty() {
        return Ok(());
    }
    dlls.sort();
    Err(format!(
        "found {} loose .dll file(s) in {}: {}",
        dlls.len(),
        release_dir.display(),
        dlls.join(", ")
    ))
}

/// Fails if any `.pdb` debug symbol file is present directly inside `release_dir`.
pub(crate) fn verify_no_pdb_files(release_dir: &Path) -> Result<(), String> {
    let entries = fs::read_dir(release_dir)
        .map_err(|e| format!("failed to read release dir {}: {e}", release_dir.display()))?;
    let mut pdbs = Vec::new();
    for entry in entries {
        let entry =
            entry.map_err(|e| format!("failed to read entry in {}: {e}", release_dir.display()))?;
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            continue;
        }
        let is_pdb = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("pdb"));
        if is_pdb {
            pdbs.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    if pdbs.is_empty() {
        return Ok(());
    }
    pdbs.sort();
    Err(format!(
        "found {} .pdb debug file(s) in {}: {}",
        pdbs.len(),
        release_dir.display(),
        pdbs.join(", ")
    ))
}

/// Verifies `staging_dir` contains only the regular file `expected_exe` and no extra artifacts.
pub(crate) fn verify_clean_staging_dir(
    staging_dir: &Path,
    expected_exe: &str,
) -> Result<(), String> {
    let entries = fs::read_dir(staging_dir)
        .map_err(|e| format!("failed to read staging dir {}: {e}", staging_dir.display()))?;
    let mut found_expected = false;
    let mut unexpected = Vec::new();
    for entry in entries {
        let entry =
            entry.map_err(|e| format!("failed to read entry in {}: {e}", staging_dir.display()))?;
        let file_name = entry.file_name().to_string_lossy().into_owned();
        let Ok(meta) = fs::symlink_metadata(entry.path()) else {
            unexpected.push(file_name);
            continue;
        };
        let is_regular = !sweep_target::is_symlink_or_reparse_meta(&meta) && meta.is_file();
        if file_name == expected_exe && is_regular {
            found_expected = true;
        } else {
            unexpected.push(file_name);
        }
    }
    if !found_expected {
        return Err(format!(
            "expected regular executable '{expected_exe}' missing from {}",
            staging_dir.display()
        ));
    }
    if unexpected.is_empty() {
        return Ok(());
    }
    unexpected.sort();
    Err(format!(
        "found {} unexpected artifact(s) in {}: {}",
        unexpected.len(),
        staging_dir.display(),
        unexpected.join(", ")
    ))
}

/// Atomically stages `src_bin` into `dst_dir/bin_filename` via a `.tmp` file.
pub(crate) fn stage_binary_atomically(
    src_bin: &Path,
    dst_dir: &Path,
    bin_filename: &str,
) -> Result<PathBuf, String> {
    let src_meta = fs::symlink_metadata(src_bin)
        .map_err(|e| format!("release binary not found at {}: {e}", src_bin.display()))?;
    if sweep_target::is_symlink_or_reparse_meta(&src_meta) || !src_meta.is_file() {
        return Err(format!(
            "release binary at {} is not a regular file",
            src_bin.display()
        ));
    }

    fs::create_dir_all(dst_dir)
        .map_err(|e| format!("failed to create {}: {e}", dst_dir.display()))?;
    if sweep_target::is_symlink_or_reparse(dst_dir) {
        return Err(format!(
            "refusing to stage into symlink/reparse directory {}",
            dst_dir.display()
        ));
    }

    let tmp_path = dst_dir.join(format!("{bin_filename}.tmp"));
    let dst_path = dst_dir.join(bin_filename);
    if tmp_path.exists() {
        let _ = fs::remove_file(&tmp_path);
    }
    fs::copy(src_bin, &tmp_path).map_err(|e| {
        format!(
            "failed to copy {} to {}: {e}",
            src_bin.display(),
            tmp_path.display()
        )
    })?;

    if dst_path.exists()
        && let Err(e) = fs::remove_file(&dst_path)
    {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!(
            "failed to replace {} (is {bin_filename} currently running? Close it and retry): {e}",
            dst_path.display()
        ));
    }
    if let Err(e) = fs::rename(&tmp_path, &dst_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!(
            "failed to finalize {} (is {bin_filename} currently running? Close it and retry): {e}",
            dst_path.display()
        ));
    }
    Ok(dst_path)
}

/// Returns `true` when `path` is strictly nested inside `dir`.
pub(crate) fn is_path_inside_dir(path: &Path, dir: &Path) -> bool {
    sweep_target::is_strict_ancestor(dir, path)
}

/// Cleans `release_dir`, preserving `current_exe` when it runs from inside `release_dir`.
pub(crate) fn clean_release_dir_preserving_running_exe(
    release_dir: &Path,
    current_exe: Option<&Path>,
) -> Result<ReleaseCleanSummary, String> {
    let meta = match fs::symlink_metadata(release_dir) {
        Ok(m) => m,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(ReleaseCleanSummary::default()),
        Err(err) => {
            return Err(format!(
                "failed to inspect release directory {}: {err}",
                release_dir.display()
            ));
        }
    };
    if sweep_target::is_symlink_or_reparse_meta(&meta) || !meta.is_dir() {
        return Err(format!(
            "refusing to clean non-directory or symlink/reparse path {}",
            release_dir.display()
        ));
    }

    let bytes_before = sweep_target::dir_size_no_follow(release_dir);
    let preserve = current_exe.filter(|exe| is_path_inside_dir(exe, release_dir));
    let wiped = sweep_target::clean_target_preserving_exe(release_dir, preserve, false)?;
    let mut skipped_entries = wiped.skipped_entries;
    let mut removed_entire_dir = false;
    if preserve.is_none() {
        match fs::remove_dir(release_dir) {
            Ok(()) => removed_entire_dir = true,
            Err(err) => skipped_entries.push(format!(
                "{}: remove_dir failed: {err}",
                release_dir.display()
            )),
        }
    }
    let bytes_after = if removed_entire_dir {
        0
    } else {
        sweep_target::dir_size_no_follow(release_dir)
    };
    Ok(ReleaseCleanSummary {
        bytes_before,
        bytes_reclaimed: bytes_before.saturating_sub(bytes_after),
        bytes_after,
        removed_entire_dir,
        preserved_exe: wiped.preserved_exe,
        skipped_entries,
    })
}

fn resolve_cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"))
}
