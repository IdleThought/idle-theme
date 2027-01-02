//! Unit tests for `xtask::sweep_target` cache pruning and full `target/` wipes.

use std::fs::{self, File};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use crate::sweep_target::{clean_target_preserving_exe, run, sweep_with_budget};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn new(label: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("idle-theme-sweep-{label}-{pid}-{seq}"));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn write_sized_file(path: &std::path::Path, size: usize, fill: u8, mtime: SystemTime) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    let data = vec![fill; size];
    fs::write(path, &data).unwrap();
    let file = File::options().write(true).open(path).unwrap();
    file.set_modified(mtime).unwrap();
}

#[test]
fn age_pruning_keeps_single_newest_build_hash_per_crate_and_prunes_older() {
    let tmp = TempDirGuard::new("age");
    let target = tmp.path.join("target");
    let now = SystemTime::now();
    let five_days_ago = now - Duration::from_secs(5 * 86_400);
    let four_days_ago = now - Duration::from_secs(4 * 86_400);

    let older_hash = target.join("debug/build/demo/hash_old");
    let newer_hash = target.join("debug/build/demo/hash_new");
    let old_inc = target.join("debug/incremental/sess_old");
    write_sized_file(&older_hash.join("a.o"), 2048, b'a', five_days_ago);
    write_sized_file(&newer_hash.join("b.o"), 2048, b'b', four_days_ago);
    write_sized_file(&old_inc.join("c.bin"), 4096, b'c', five_days_ago);

    let summary = sweep_with_budget(
        &target,
        Duration::from_secs(2 * 86_400),
        u64::MAX,
        false,
        now,
    )
    .unwrap();

    assert!(!older_hash.exists(), "older build hash should be pruned");
    assert!(
        !old_inc.exists(),
        "old incremental session should be pruned"
    );
    assert!(
        newer_hash.exists(),
        "single newest build hash per crate must be preserved"
    );
    assert_eq!(summary.removed_dirs, 2);
    assert_eq!(summary.bytes_reclaimed, 6144);
    assert_eq!(summary.bytes_after, 2048);
}

#[test]
fn max_gb_budget_evicts_oldest_candidates_while_keeping_newest_build_hash() {
    let tmp = TempDirGuard::new("budget");
    let target = tmp.path.join("target");
    let now = SystemTime::now();

    let h_old = target.join("debug/build/demo/h_old");
    let h_new = target.join("debug/build/demo/h_new");
    let inc_old = target.join("debug/incremental/inc_old");
    let inc_new = target.join("debug/incremental/inc_new");

    write_sized_file(
        &inc_old.join("d.bin"),
        12_000,
        b'1',
        now - Duration::from_secs(300),
    );
    write_sized_file(
        &h_old.join("a.o"),
        12_000,
        b'2',
        now - Duration::from_secs(200),
    );
    write_sized_file(
        &inc_new.join("e.bin"),
        10_000,
        b'3',
        now - Duration::from_secs(100),
    );
    write_sized_file(
        &h_new.join("b.o"),
        8_000,
        b'4',
        now - Duration::from_secs(50),
    );

    // Budget allows keeping inc_new (10 KB) + h_new (8 KB) = 18 KB <= 20 KB.
    let summary =
        sweep_with_budget(&target, Duration::from_secs(2 * 86_400), 20_000, false, now).unwrap();

    assert!(
        !inc_old.exists(),
        "oldest incremental dir should be evicted"
    );
    assert!(!h_old.exists(), "older build hash should be evicted");
    assert!(inc_new.exists(), "newer incremental dir fits within budget");
    assert!(h_new.exists(), "newest build hash must survive");
    assert!(summary.bytes_after <= 20_000);
    assert_eq!(summary.removed_dirs, 2);
}

#[test]
fn dry_run_is_noop_and_reports_reclaimable_bytes() {
    let tmp = TempDirGuard::new("dryrun");
    let target = tmp.path.join("target");
    let now = SystemTime::now();
    let old = now - Duration::from_secs(10 * 86_400);

    let old_inc = target.join("debug/incremental/sess_old");
    let old_hash = target.join("debug/build/demo/h_old");
    let new_hash = target.join("debug/build/demo/h_new");
    write_sized_file(&old_inc.join("a.bin"), 4096, b'x', old);
    write_sized_file(&old_hash.join("b.o"), 2048, b'y', old);
    write_sized_file(&new_hash.join("c.o"), 1024, b'z', now);

    let summary = sweep_with_budget(
        &target,
        Duration::from_secs(2 * 86_400),
        u64::MAX,
        true,
        now,
    )
    .unwrap();

    assert!(old_inc.exists(), "dry-run must not delete incremental dir");
    assert!(old_hash.exists(), "dry-run must not delete build hash dir");
    assert!(new_hash.exists());
    assert_eq!(summary.removed_dirs, 2);
    assert_eq!(summary.bytes_reclaimed, 6144);
    assert_eq!(summary.bytes_after, 1024);
}

#[test]
fn clean_target_preserving_exe_dry_run_and_live_wipe() {
    let tmp = TempDirGuard::new("wipe");
    let target = tmp.path.join("target");
    let now = SystemTime::now();

    let xtask_exe = target.join("debug/xtask.exe");
    let build_obj = target.join("debug/build/foo/h1/a.o");
    let inc_bin = target.join("debug/incremental/s1/b.bin");
    let rel_exe = target.join("release/idle-theme-studio.exe");
    let duckdb = target.join("duckdb-sources/big.bin");

    write_sized_file(&xtask_exe, 512, b'X', now);
    write_sized_file(&build_obj, 4096, b'B', now);
    write_sized_file(&inc_bin, 2048, b'I', now);
    write_sized_file(&rel_exe, 8192, b'R', now);
    write_sized_file(&duckdb, 1024, b'D', now);

    let dry = clean_target_preserving_exe(&target, Some(&xtask_exe), true).unwrap();
    assert!(build_obj.exists() && inc_bin.exists() && rel_exe.exists() && duckdb.exists());
    assert!(xtask_exe.exists());
    assert_eq!(dry.bytes_reclaimed, 4096 + 2048 + 8192 + 1024);
    assert_eq!(dry.bytes_after, 512);
    assert!(dry.preserved_exe.is_some());

    let live = clean_target_preserving_exe(&target, Some(&xtask_exe), false).unwrap();
    assert_eq!(fs::read(&xtask_exe).unwrap(), vec![b'X'; 512]);
    assert!(!target.join("release").exists());
    assert!(!target.join("duckdb-sources").exists());
    assert!(!target.join("debug/build").exists());
    assert!(!target.join("debug/incremental").exists());
    assert_eq!(live.bytes_after, 512);
    assert!(live.preserved_exe.is_some());
    assert!(live.skipped_entries.is_empty());
}

#[test]
fn run_parses_all_flag_and_dry_run() {
    let tmp = TempDirGuard::new("run-cli");
    let file = tmp.path.join("target/debug/build/k/h/out.o");
    write_sized_file(&file, 1024, b'1', SystemTime::now());
    let args = vec!["--all".to_string(), "--dry-run".to_string()];
    run(&tmp.path, &args).unwrap();
    assert!(file.exists(), "dry-run via run() must preserve files");
}

#[test]
fn clean_target_preserving_exe_keeps_nested_exe_and_exact_bytes() {
    let tmp = TempDirGuard::new("wipe-nested");
    let target = tmp.path.join("target");
    let now = SystemTime::now();

    let nested_exe = target.join("debug/deps/xtask.exe");
    let sibling_lib = target.join("debug/deps/other.rlib");
    let sibling_dir = target.join("debug/deps/sub/a.o");
    let release_bin = target.join("release/app.exe");
    write_sized_file(&nested_exe, 333, b'E', now);
    write_sized_file(&sibling_lib, 1000, b'L', now);
    write_sized_file(&sibling_dir, 2000, b'S', now);
    write_sized_file(&release_bin, 4000, b'R', now);

    let live = clean_target_preserving_exe(&target, Some(&nested_exe), false).unwrap();
    assert_eq!(fs::read(&nested_exe).unwrap(), vec![b'E'; 333]);
    assert!(!sibling_lib.exists());
    assert!(!target.join("debug/deps/sub").exists());
    assert!(!target.join("release").exists());
    assert_eq!(live.bytes_reclaimed, 7000);
    assert_eq!(live.bytes_after, 333);
    assert!(live.preserved_exe.is_some());
    assert!(live.skipped_entries.is_empty());
}
