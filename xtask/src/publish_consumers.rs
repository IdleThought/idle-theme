//! Consumer repository inspection, upgrade execution, and shared git command helpers.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::TaskResult;
pub use crate::publish_manifest::{
    ConsumerConfig, DEFAULT_CONSUMERS_FILE, IDLE_THEME_GIT_URL, load_consumers,
    parse_consumers_toml, resolve_consumer_path, resolve_program, rewrite_consumer_cargo_toml,
};

const AI_CONTRACT_FILES: &[&str] = &["AI_UI_CONTRACT.md", "manifest.json"];

/// Read-only dry-run assessment for a single configured consumer repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DryRunConsumerStatus {
    /// Clean `main` checkout referencing `IDLE_THEME_GIT_URL`.
    WouldUpgrade,
    /// Path does not exist or cannot be accessed.
    WouldSkipMissing(String),
    /// `Cargo.toml` is missing or does not reference `IDLE_THEME_GIT_URL`.
    WouldSkipNotUsing,
    /// Checkout is not on `main` or has uncommitted changes.
    WouldSkipDirtyOrNonMain(String),
}

/// Execution outcome for a single consumer during a live `publish --upgrade-consumers` run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsumerOutcome {
    /// Upgraded, verified, committed, and pushed to `origin main`.
    UpgradedAndPushed,
    /// Upgraded and verified; left uncommitted or local-only per consumer flags.
    UpgradedLocalOnly(String),
    /// Skipped because the configured path does not exist or is inaccessible.
    SkippedMissing(String),
    /// Skipped because `Cargo.toml` does not reference `IDLE_THEME_GIT_URL`.
    SkippedNotUsing,
    /// Skipped because checkout is dirty or not on branch `main`.
    SkippedDirtyOrNonMain(String),
    /// Skipped commit because staged diff was empty after sync/verify.
    SkippedNoDiff,
    /// Failed during rewrite, copy, sync, verify, stage, commit, or push.
    Failed(String),
}

/// Named outcome for one consumer repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerResult {
    /// Consumer name from the manifest.
    pub name: String,
    /// Final status recorded for this consumer.
    pub outcome: ConsumerOutcome,
}

impl ConsumerResult {
    /// Returns `true` when the consumer did not fail.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        !matches!(self.outcome, ConsumerOutcome::Failed(_))
    }

    /// Short uppercase status label for summary tables.
    #[must_use]
    pub fn status_label(&self) -> String {
        match &self.outcome {
            ConsumerOutcome::UpgradedAndPushed => "UPGRADED & PUSHED".to_string(),
            ConsumerOutcome::UpgradedLocalOnly(note) => format!("UPGRADED ({note})"),
            ConsumerOutcome::SkippedMissing(detail) => format!("SKIP (path missing: {detail})"),
            ConsumerOutcome::SkippedNotUsing => "SKIP (not yet using idle-theme)".to_string(),
            ConsumerOutcome::SkippedDirtyOrNonMain(detail) => {
                format!("SKIP (dirty or not on main: {detail})")
            }
            ConsumerOutcome::SkippedNoDiff => "SKIP (no staged changes)".to_string(),
            ConsumerOutcome::Failed(step) => format!("FAIL ({step})"),
        }
    }
}

/// Inspects a consumer repository read-only for `--dry-run`.
#[must_use]
pub fn inspect_consumer_dry_run(
    base_dir: &Path,
    consumer: &ConsumerConfig,
) -> DryRunConsumerStatus {
    let repo_path = resolve_consumer_path(base_dir, &consumer.path);
    match check_consumer_state(&repo_path) {
        ConsumerState::Ready => DryRunConsumerStatus::WouldUpgrade,
        ConsumerState::Missing(d) => DryRunConsumerStatus::WouldSkipMissing(d),
        ConsumerState::NotUsing => DryRunConsumerStatus::WouldSkipNotUsing,
        ConsumerState::DirtyOrNonMain(d) => DryRunConsumerStatus::WouldSkipDirtyOrNonMain(d),
    }
}

enum ConsumerState {
    Ready,
    Missing(String),
    NotUsing,
    DirtyOrNonMain(String),
}

fn check_consumer_state(repo_path: &Path) -> ConsumerState {
    match repo_path.try_exists() {
        Ok(true) if repo_path.is_dir() => {}
        Ok(true) => return ConsumerState::Missing("not a directory".to_string()),
        Ok(false) => return ConsumerState::Missing("path does not exist".to_string()),
        Err(err) => return ConsumerState::Missing(err.to_string()),
    }
    let cargo_path = repo_path.join("Cargo.toml");
    let Ok(cargo_text) = fs::read_to_string(&cargo_path) else {
        return ConsumerState::NotUsing;
    };
    if !cargo_text.contains(IDLE_THEME_GIT_URL) {
        return ConsumerState::NotUsing;
    }
    let branch = match git_current_branch(repo_path) {
        Ok(b) => b,
        Err(err) => return ConsumerState::DirtyOrNonMain(err),
    };
    if branch != "main" {
        return ConsumerState::DirtyOrNonMain(format!("branch is '{branch}' (expected 'main')"));
    }
    match run_git_capture(repo_path, &["status", "--porcelain"]) {
        Ok(out) if out.trim().is_empty() => ConsumerState::Ready,
        Ok(_) => ConsumerState::DirtyOrNonMain("uncommitted changes present".to_string()),
        Err(err) => ConsumerState::DirtyOrNonMain(err),
    }
}

/// Prints the read-only dry-run status for every configured consumer.
pub fn print_dry_run_consumers(base_dir: &Path, consumers: &[ConsumerConfig], target_tag: &str) {
    println!(
        "\nConsumer upgrade preview ({} configured):",
        consumers.len()
    );
    for consumer in consumers {
        let status = match inspect_consumer_dry_run(base_dir, consumer) {
            DryRunConsumerStatus::WouldUpgrade => format!("WOULD UPGRADE -> {target_tag}"),
            DryRunConsumerStatus::WouldSkipMissing(d) => format!("WOULD SKIP: path missing ({d})"),
            DryRunConsumerStatus::WouldSkipNotUsing => {
                "WOULD SKIP: not yet using idle-theme".to_string()
            }
            DryRunConsumerStatus::WouldSkipDirtyOrNonMain(d) => {
                format!("WOULD SKIP: dirty/non-main ({d})")
            }
        };
        println!("  - {:<16} {status}", consumer.name);
    }
}

/// Upgrades every configured consumer sequentially, continuing past individual failures.
pub fn upgrade_all_consumers(
    ws_root: &Path,
    base_dir: &Path,
    consumers: &[ConsumerConfig],
    target_version: &str,
) -> Vec<ConsumerResult> {
    let mut results = Vec::with_capacity(consumers.len());
    for consumer in consumers {
        println!("\n--- Consumer: {} ---", consumer.name);
        let result = upgrade_consumer(ws_root, base_dir, consumer, target_version);
        println!("  [{}] {}", result.name, result.status_label());
        results.push(result);
    }
    results
}

/// Upgrades, verifies, and optionally commits and pushes one consumer repository.
pub fn upgrade_consumer(
    ws_root: &Path,
    base_dir: &Path,
    consumer: &ConsumerConfig,
    target_version: &str,
) -> ConsumerResult {
    let result = |outcome| ConsumerResult {
        name: consumer.name.clone(),
        outcome,
    };
    let repo_path = resolve_consumer_path(base_dir, &consumer.path);
    match check_consumer_state(&repo_path) {
        ConsumerState::Ready => {}
        ConsumerState::Missing(d) => return result(ConsumerOutcome::SkippedMissing(d)),
        ConsumerState::NotUsing => return result(ConsumerOutcome::SkippedNotUsing),
        ConsumerState::DirtyOrNonMain(d) => {
            return result(ConsumerOutcome::SkippedDirtyOrNonMain(d));
        }
    }
    let tag = format!("v{target_version}");
    if let Err(err) = rewrite_and_copy(ws_root, &repo_path, consumer, &tag) {
        return result(ConsumerOutcome::Failed(err));
    }
    for argv in &consumer.sync_cmds {
        if let Err(err) = run_external_argv(&repo_path, argv) {
            return result(ConsumerOutcome::Failed(format!("sync: {err}")));
        }
    }
    for argv in &consumer.verify_cmds {
        if let Err(err) = run_external_argv(&repo_path, argv) {
            return result(ConsumerOutcome::Failed(format!("verify: {err}")));
        }
    }
    if let Err(err) = stage_consumer_paths(&repo_path, &consumer.stage_paths) {
        return result(ConsumerOutcome::Failed(format!("stage: {err}")));
    }
    match git_diff_cached_has_changes(&repo_path) {
        Ok(false) => return result(ConsumerOutcome::SkippedNoDiff),
        Ok(true) => {}
        Err(err) => return result(ConsumerOutcome::Failed(format!("diff: {err}"))),
    }
    if !consumer.auto_commit {
        return result(ConsumerOutcome::UpgradedLocalOnly(
            "staged, auto_commit=false".to_string(),
        ));
    }
    let msg = format!("chore(theme): bump idle-theme to {tag}");
    if let Err(err) = run_git_capture(&repo_path, &["commit", "-m", &msg]) {
        return result(ConsumerOutcome::Failed(format!("commit: {err}")));
    }
    if !consumer.auto_push {
        return result(ConsumerOutcome::UpgradedLocalOnly(
            "committed, auto_push=false".to_string(),
        ));
    }
    if let Err(err) = run_git_capture(&repo_path, &["push", "origin", "main"]) {
        return result(ConsumerOutcome::Failed(format!("push: {err}")));
    }
    result(ConsumerOutcome::UpgradedAndPushed)
}

fn rewrite_and_copy(
    ws_root: &Path,
    repo_path: &Path,
    consumer: &ConsumerConfig,
    target_tag: &str,
) -> TaskResult<()> {
    let cargo_path = repo_path.join("Cargo.toml");
    let raw = fs::read_to_string(&cargo_path).map_err(|e| format!("read Cargo.toml: {e}"))?;
    let (updated, _) = rewrite_consumer_cargo_toml(&raw, target_tag)?;
    fs::write(&cargo_path, updated.as_bytes()).map_err(|e| format!("write Cargo.toml: {e}"))?;
    if consumer.copy_ai {
        let dest_dir = repo_path.join("ai");
        fs::create_dir_all(&dest_dir).map_err(|e| format!("create ai/: {e}"))?;
        for file in AI_CONTRACT_FILES {
            let src = ws_root.join("ai").join(file);
            let dst = dest_dir.join(file);
            fs::copy(&src, &dst).map_err(|e| format!("copy ai/{file}: {e}"))?;
        }
    }
    Ok(())
}

/// Stages existing paths in `stage_paths` plus tracked deletions inside those paths.
pub fn stage_consumer_paths(repo_path: &Path, stage_paths: &[String]) -> TaskResult<()> {
    let existing: Vec<&str> = stage_paths
        .iter()
        .map(String::as_str)
        .filter(|rel| repo_path.join(rel).exists())
        .collect();
    if existing.is_empty() {
        return Ok(());
    }
    let mut add_args = vec!["add", "--"];
    add_args.extend(existing.iter().copied());
    run_git_capture(repo_path, &add_args)?;

    let mut upd_args = vec!["add", "-u", "--"];
    upd_args.extend(existing.iter().copied());
    run_git_capture(repo_path, &upd_args)?;
    Ok(())
}

fn run_external_argv(cwd: &Path, argv: &[String]) -> TaskResult<()> {
    let Some((raw_prog, args)) = argv.split_first() else {
        return Err("empty command argv".to_string());
    };
    let prog = resolve_program(raw_prog);
    let label = argv.join(" ");
    let output = Command::new(prog)
        .current_dir(cwd)
        .args(args)
        .output()
        .map_err(|e| format!("{label} (spawn error: {e})"))?;
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !stdout.trim().is_empty() {
            eprintln!("{}", stdout.trim());
        }
        if !stderr.trim().is_empty() {
            eprintln!("{}", stderr.trim());
        }
        return Err(format!("{label} (exit {})", output.status));
    }
    Ok(())
}

pub(crate) fn git_current_branch(dir: &Path) -> TaskResult<String> {
    let out = run_git_capture(dir, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    Ok(out.trim().to_string())
}

pub(crate) fn git_diff_cached_has_changes(dir: &Path) -> TaskResult<bool> {
    let output = Command::new("git")
        .current_dir(dir)
        .args(["diff", "--cached", "--quiet"])
        .output()
        .map_err(|e| format!("git diff --cached --quiet: {e}"))?;
    match output.status.code() {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(format!(
            "git diff --cached --quiet failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )),
    }
}

pub(crate) fn run_git_capture(dir: &Path, args: &[&str]) -> TaskResult<String> {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .map_err(|e| format!("git {} spawn error: {e}", args.join(" ")))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "git {} failed ({}): {}",
            args.join(" "),
            output.status,
            stderr.trim()
        ));
    }
    Ok(stdout)
}
