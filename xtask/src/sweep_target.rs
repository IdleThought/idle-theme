//! Pure-`std` `target/` cache hygiene and full wipe preserving the running `xtask` executable.

use std::cmp::Reverse;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

#[allow(unused_imports)]
pub(crate) use crate::sweep_target_fs::{
    dir_size_no_follow, format_bytes, is_strict_ancestor, is_symlink_or_reparse,
    is_symlink_or_reparse_meta, remove_dir_no_follow,
};
use crate::sweep_target_fs::{
    dir_stats_no_follow, is_real_dir, normalize_for_compare, wipe_dir_contents,
};

/// Default maximum age in days for active-dev `target/` pruning.
pub const DEFAULT_MAX_AGE_DAYS: u64 = 2;
/// Default maximum `target/` size in GiB for active-dev cache eviction.
pub const DEFAULT_MAX_GB: u64 = 3;

const BYTES_PER_GIB: u64 = 1024 * 1024 * 1024;
const SECS_PER_DAY: u64 = 86_400;

/// Options controlling `cargo xtask sweep-target`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweepOptions {
    /// Preview deletions without removing any files or directories.
    pub dry_run: bool,
    /// Maximum age in days for evictable build hashes and incremental sessions.
    pub max_age_days: u64,
    /// Target budget cap in GiB for `target/` during active development.
    pub max_gb: u64,
    /// Wipe everything under `target/` except the running `xtask` executable.
    pub all: bool,
}

impl Default for SweepOptions {
    fn default() -> Self {
        Self {
            dry_run: false,
            max_age_days: DEFAULT_MAX_AGE_DAYS,
            max_gb: DEFAULT_MAX_GB,
            all: false,
        }
    }
}

/// Summary of a full `target/` wipe operation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TargetWipeSummary {
    pub bytes_before: u64,
    pub bytes_reclaimed: u64,
    pub bytes_after: u64,
    pub removed_files: usize,
    pub removed_dirs: usize,
    pub preserved_exe: Option<PathBuf>,
    pub skipped_entries: Vec<String>,
}

/// Summary of a budgeted active-dev sweep operation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SweepSummary {
    pub bytes_before: u64,
    pub bytes_reclaimed: u64,
    pub bytes_after: u64,
    pub removed_dirs: usize,
    pub skipped_entries: Vec<String>,
}

struct PruneCandidate {
    path: PathBuf,
    size: u64,
    mtime: SystemTime,
}

/// Recursively wipes everything under `target_dir` except `preserve_exe` (if strictly inside).
pub(crate) fn clean_target_preserving_exe(
    target_dir: &Path,
    preserve_exe: Option<&Path>,
    dry_run: bool,
) -> Result<TargetWipeSummary, String> {
    let meta = match fs::symlink_metadata(target_dir) {
        Ok(m) => m,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(TargetWipeSummary::default()),
        Err(err) => {
            return Err(format!(
                "failed to inspect target directory {}: {err}",
                target_dir.display()
            ));
        }
    };
    if is_symlink_or_reparse_meta(&meta) || !meta.is_dir() {
        return Err(format!(
            "refusing to clean non-directory or symlink/reparse path {}",
            target_dir.display()
        ));
    }

    let bytes_before = dir_size_no_follow(target_dir);
    let target_norm = preserve_exe.and_then(|exe| {
        let norm_t = normalize_for_compare(target_dir);
        let norm_e = normalize_for_compare(exe);
        (norm_t != norm_e && norm_e.starts_with(&norm_t)).then_some((norm_t, norm_e))
    });

    let mut summary = TargetWipeSummary {
        bytes_before,
        ..TargetWipeSummary::default()
    };
    let (dn, pn) = match &target_norm {
        Some((t, e)) => (Some(t.as_path()), Some(e.as_path())),
        None => (None, None),
    };
    wipe_dir_contents(target_dir, dn, pn, dry_run, &mut summary);
    summary.bytes_after = if dry_run || summary.skipped_entries.is_empty() {
        bytes_before.saturating_sub(summary.bytes_reclaimed)
    } else {
        dir_size_no_follow(target_dir)
    };
    Ok(summary)
}

/// Prunes old/over-budget build hashes and incremental sessions under `target_dir`.
pub(crate) fn sweep_with_budget(
    target_dir: &Path,
    max_age: Duration,
    max_bytes: u64,
    dry_run: bool,
    now: SystemTime,
) -> Result<SweepSummary, String> {
    let meta = match fs::symlink_metadata(target_dir) {
        Ok(m) => m,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(SweepSummary::default()),
        Err(err) => {
            return Err(format!(
                "failed to inspect target directory {}: {err}",
                target_dir.display()
            ));
        }
    };
    if is_symlink_or_reparse_meta(&meta) || !meta.is_dir() {
        return Err(format!(
            "refusing to sweep non-directory or symlink/reparse path {}",
            target_dir.display()
        ));
    }

    let bytes_before = dir_size_no_follow(target_dir);
    let candidates = collect_prune_candidates(target_dir);
    let cutoff = now.checked_sub(max_age).unwrap_or(SystemTime::UNIX_EPOCH);

    let mut selected = Vec::new();
    let mut remaining = Vec::new();
    let mut phase1_bytes = 0u64;
    for cand in candidates {
        if cand.mtime < cutoff {
            phase1_bytes = phase1_bytes.saturating_add(cand.size);
            selected.push(cand);
        } else {
            remaining.push(cand);
        }
    }

    let mut projected = bytes_before.saturating_sub(phase1_bytes);
    if projected > max_bytes {
        remaining.sort_by(|a, b| {
            a.mtime
                .cmp(&b.mtime)
                .then_with(|| Reverse(a.size).cmp(&Reverse(b.size)))
                .then_with(|| a.path.cmp(&b.path))
        });
        for cand in remaining {
            if projected <= max_bytes {
                break;
            }
            projected = projected.saturating_sub(cand.size);
            selected.push(cand);
        }
    }

    let mut summary = SweepSummary {
        bytes_before,
        ..SweepSummary::default()
    };
    for cand in selected {
        if dry_run {
            summary.removed_dirs += 1;
            summary.bytes_reclaimed = summary.bytes_reclaimed.saturating_add(cand.size);
            continue;
        }
        match remove_dir_no_follow(&cand.path) {
            Ok(()) => {
                summary.removed_dirs += 1;
                summary.bytes_reclaimed = summary.bytes_reclaimed.saturating_add(cand.size);
            }
            Err(err) => summary.skipped_entries.push(err),
        }
    }
    summary.bytes_after = if dry_run || summary.skipped_entries.is_empty() {
        bytes_before.saturating_sub(summary.bytes_reclaimed)
    } else {
        dir_size_no_follow(target_dir)
    };
    Ok(summary)
}

/// Runs `sweep-target` against `<repo_root>/target` using structured options.
pub fn run_with_options(repo_root: &Path, opts: &SweepOptions) -> Result<(), String> {
    let target_dir = repo_root.join("target");
    let mode = if opts.dry_run { "dry-run" } else { "live" };
    if opts.all {
        let exe = std::env::current_exe().ok();
        let summary = clean_target_preserving_exe(&target_dir, exe.as_deref(), opts.dry_run)?;
        println!(
            "[sweep-target --all ({mode})] before={} reclaimed={} after={} files={} dirs={}",
            format_bytes(summary.bytes_before),
            format_bytes(summary.bytes_reclaimed),
            format_bytes(summary.bytes_after),
            summary.removed_files,
            summary.removed_dirs
        );
        if let Some(preserved) = &summary.preserved_exe {
            println!("  preserved running exe: {}", preserved.display());
        }
        for skipped in &summary.skipped_entries {
            eprintln!("  [WARN] skipped: {skipped}");
        }
        return Ok(());
    }

    let max_age = Duration::from_secs(opts.max_age_days.saturating_mul(SECS_PER_DAY));
    let max_bytes = opts.max_gb.saturating_mul(BYTES_PER_GIB);
    let summary = sweep_with_budget(
        &target_dir,
        max_age,
        max_bytes,
        opts.dry_run,
        SystemTime::now(),
    )?;
    println!(
        "[sweep-target ({mode}, <= {} GiB / {}d)] before={} reclaimed={} after={} dirs={}",
        opts.max_gb,
        opts.max_age_days,
        format_bytes(summary.bytes_before),
        format_bytes(summary.bytes_reclaimed),
        format_bytes(summary.bytes_after),
        summary.removed_dirs
    );
    for skipped in &summary.skipped_entries {
        eprintln!("  [WARN] skipped: {skipped}");
    }
    Ok(())
}

/// Parses CLI-style flags and executes `sweep-target` against `<repo_root>/target`.
pub fn run(repo_root: &Path, args: &[String]) -> Result<(), String> {
    let opts = parse_args(args)?;
    run_with_options(repo_root, &opts)
}

fn parse_args(args: &[String]) -> Result<SweepOptions, String> {
    let mut opts = SweepOptions::default();
    let mut idx = 0usize;
    while idx < args.len() {
        match args[idx].as_str() {
            "--dry-run" => opts.dry_run = true,
            "--all" => opts.all = true,
            "--max-age-days" => {
                idx += 1;
                let raw = args
                    .get(idx)
                    .ok_or_else(|| "missing value for --max-age-days".to_string())?;
                opts.max_age_days = raw
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --max-age-days value '{raw}'"))?;
            }
            "--max-gb" => {
                idx += 1;
                let raw = args
                    .get(idx)
                    .ok_or_else(|| "missing value for --max-gb".to_string())?;
                opts.max_gb = raw
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --max-gb value '{raw}'"))?;
            }
            other => return Err(format!("unknown sweep-target flag '{other}'")),
        }
        idx += 1;
    }
    Ok(opts)
}

fn collect_prune_candidates(target_dir: &Path) -> Vec<PruneCandidate> {
    let mut out = Vec::new();
    let Ok(profiles) = fs::read_dir(target_dir) else {
        return out;
    };
    for profile in profiles.flatten() {
        let profile_path = profile.path();
        if !is_real_dir(&profile_path) {
            continue;
        }
        collect_build_hash_candidates(&profile_path.join("build"), &mut out);
        collect_incremental_candidates(&profile_path.join("incremental"), &mut out);
    }
    out
}

fn collect_build_hash_candidates(build_dir: &Path, out: &mut Vec<PruneCandidate>) {
    let Ok(crates) = fs::read_dir(build_dir) else {
        return;
    };
    for krate in crates.flatten() {
        let crate_path = krate.path();
        if !is_real_dir(&crate_path) {
            continue;
        }
        let Ok(hashes) = fs::read_dir(&crate_path) else {
            continue;
        };
        let mut versions = Vec::new();
        for hash_entry in hashes.flatten() {
            let hash_path = hash_entry.path();
            if !is_real_dir(&hash_path) {
                continue;
            }
            let (size, mtime) = dir_stats_no_follow(&hash_path);
            versions.push(PruneCandidate {
                size,
                mtime,
                path: hash_path,
            });
        }
        // Always protect the single newest build/<crate>/<hash> directory.
        versions.sort_by(|a, b| b.mtime.cmp(&a.mtime).then_with(|| b.path.cmp(&a.path)));
        out.extend(versions.into_iter().skip(1));
    }
}

fn collect_incremental_candidates(inc_dir: &Path, out: &mut Vec<PruneCandidate>) {
    let Ok(sessions) = fs::read_dir(inc_dir) else {
        return;
    };
    for session in sessions.flatten() {
        let session_path = session.path();
        if !is_real_dir(&session_path) {
            continue;
        }
        let (size, mtime) = dir_stats_no_follow(&session_path);
        out.push(PruneCandidate {
            size,
            mtime,
            path: session_path,
        });
    }
}
