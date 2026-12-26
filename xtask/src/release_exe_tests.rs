//! Unit tests for `xtask::release_exe` packaging, validation, and release cleanup.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::release_exe::{
    clean_release_dir_preserving_running_exe, is_path_inside_dir, stage_binary_atomically,
    verify_no_loose_dlls,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn new(label: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("idle-theme-relexe-{label}-{pid}-{seq}"));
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

#[test]
fn stage_binary_atomically_creates_and_overwrites_without_tmp_leftover() {
    let tmp = TempDirGuard::new("stage");
    let src_v1 = tmp.path.join("v1.exe");
    let src_v2 = tmp.path.join("v2.exe");
    let dst_dir = tmp.path.join("runnable-executable");
    fs::write(&src_v1, b"binary-v1").unwrap();
    fs::write(&src_v2, b"binary-v2-updated").unwrap();

    let staged_1 = stage_binary_atomically(&src_v1, &dst_dir, "app.exe").unwrap();
    assert_eq!(fs::read(&staged_1).unwrap(), b"binary-v1");
    assert!(!dst_dir.join("app.exe.tmp").exists());

    let staged_2 = stage_binary_atomically(&src_v2, &dst_dir, "app.exe").unwrap();
    assert_eq!(staged_1, staged_2);
    assert_eq!(fs::read(&staged_2).unwrap(), b"binary-v2-updated");
    assert!(!dst_dir.join("app.exe.tmp").exists());
}

#[test]
fn verify_no_loose_dlls_rejects_dlls_case_insensitively() {
    let tmp = TempDirGuard::new("dll");
    let rel_dir = tmp.path.join("release");
    fs::create_dir_all(&rel_dir).unwrap();
    fs::write(rel_dir.join("app.exe"), b"ok").unwrap();
    fs::write(rel_dir.join("foo.dll"), b"dll1").unwrap();
    fs::write(rel_dir.join("BAR.DLL"), b"dll2").unwrap();

    let err = verify_no_loose_dlls(&rel_dir).unwrap_err();
    assert!(err.contains("BAR.DLL"), "expected BAR.DLL in '{err}'");
    assert!(err.contains("foo.dll"), "expected foo.dll in '{err}'");

    fs::remove_file(rel_dir.join("foo.dll")).unwrap();
    fs::remove_file(rel_dir.join("BAR.DLL")).unwrap();
    assert!(verify_no_loose_dlls(&rel_dir).is_ok());
}

#[test]
fn stage_binary_atomically_errors_when_source_missing() {
    let tmp = TempDirGuard::new("missing");
    let dst_dir = tmp.path.join("runnable-executable");
    let err = stage_binary_atomically(&tmp.path.join("nope.exe"), &dst_dir, "app.exe").unwrap_err();
    assert!(err.contains("not found"), "unexpected error: {err}");
    assert!(!dst_dir.join("app.exe").exists());
}

#[test]
fn is_path_inside_dir_distinguishes_release_debug_and_prefix_tricks() {
    let tmp = TempDirGuard::new("inside");
    let release_dir = tmp.path.join("target/release");
    let debug_dir = tmp.path.join("target/debug");
    let sibling_dir = tmp.path.join("target/release-extra");
    fs::create_dir_all(&release_dir).unwrap();
    fs::create_dir_all(&debug_dir).unwrap();
    fs::create_dir_all(&sibling_dir).unwrap();

    let rel_exe = release_dir.join("xtask.exe");
    let dbg_exe = debug_dir.join("xtask.exe");
    let sib_exe = sibling_dir.join("xtask.exe");
    fs::write(&rel_exe, b"r").unwrap();
    fs::write(&dbg_exe, b"d").unwrap();
    fs::write(&sib_exe, b"s").unwrap();

    assert!(is_path_inside_dir(&rel_exe, &release_dir));
    assert!(!is_path_inside_dir(&dbg_exe, &release_dir));
    assert!(!is_path_inside_dir(&sib_exe, &release_dir));
    assert!(!is_path_inside_dir(&release_dir, &release_dir));
}

#[test]
fn clean_release_dir_preserving_running_exe_handles_debug_and_release_exe() {
    let tmp = TempDirGuard::new("cleanrel");
    let target = tmp.path.join("target");
    let debug_dir = target.join("debug");
    let release_dir = target.join("release");
    fs::create_dir_all(&debug_dir).unwrap();
    fs::create_dir_all(release_dir.join("deps")).unwrap();
    let dbg_exe = debug_dir.join("xtask.exe");
    let rel_exe = release_dir.join("xtask.exe");
    fs::write(&dbg_exe, b"dbg").unwrap();
    fs::write(&rel_exe, b"rel-xtask").unwrap();
    fs::write(release_dir.join("idle-theme-studio.exe"), b"studio").unwrap();
    fs::write(release_dir.join("deps/lib.rlib"), b"lib").unwrap();

    // When running from release/, sibling artifacts vanish while release/xtask.exe stays.
    let kept = clean_release_dir_preserving_running_exe(&release_dir, Some(&rel_exe)).unwrap();
    assert!(!kept.removed_entire_dir);
    assert!(kept.preserved_exe.is_some());
    assert_eq!(fs::read(&rel_exe).unwrap(), b"rel-xtask");
    assert!(!release_dir.join("idle-theme-studio.exe").exists());
    assert!(!release_dir.join("deps").exists());

    // When running from debug/, target/release/ is removed completely.
    let removed = clean_release_dir_preserving_running_exe(&release_dir, Some(&dbg_exe)).unwrap();
    assert!(removed.removed_entire_dir);
    assert!(!release_dir.exists());
    assert!(dbg_exe.exists());
}
