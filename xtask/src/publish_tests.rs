//! Unit and isolated temp-git integration tests for `cargo xtask publish`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::cli::{Command as CliCommand, parse_from};
use crate::publish::{
    BumpKind, PublishOptions, bump_semver, cargo_config_has_patch, resolve_target_version,
    run_publish_with_hooks,
};
use crate::publish_consumers::{
    ConsumerConfig, ConsumerOutcome, DryRunConsumerStatus, IDLE_THEME_GIT_URL,
    inspect_consumer_dry_run, parse_consumers_toml, rewrite_consumer_cargo_toml,
    stage_consumer_paths, upgrade_consumer,
};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn new(label: &str) -> Self {
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("idle-theme-pub-{label}-{pid}-{seq}"));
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

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {} failed in {}: {}",
        args.join(" "),
        dir.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn init_repo_with_bare_remote(base: &Path, name: &str) -> (PathBuf, PathBuf) {
    let bare = base.join(format!("{name}.git"));
    let work = base.join(name);
    fs::create_dir_all(&bare).unwrap();
    fs::create_dir_all(&work).unwrap();
    git(&bare, &["init", "--bare"]);
    git(&bare, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(&work, &["init"]);
    git(&work, &["symbolic-ref", "HEAD", "refs/heads/main"]);
    git(&work, &["config", "user.name", "Test User"]);
    git(&work, &["config", "user.email", "test@example.invalid"]);
    git(&work, &["config", "core.autocrlf", "false"]);
    git(&work, &["config", "commit.gpgsign", "false"]);
    git(&work, &["config", "tag.gpgsign", "false"]);
    let remote = bare.to_string_lossy().into_owned();
    git(&work, &["remote", "add", "origin", &remote]);
    (work, bare)
}

fn default_opts(consumers_file: PathBuf) -> PublishOptions {
    PublishOptions {
        bump: None,
        version: None,
        message: None,
        upgrade_consumers: false,
        consumers_file,
        dry_run: false,
        no_push: false,
    }
}

fn write_lf(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, content.as_bytes()).unwrap();
}

#[test]
fn cli_parses_publish_flags_and_rejects_conflicts() {
    let parsed = parse_from(["xtask", "publish"]).unwrap();
    match parsed.command {
        CliCommand::Publish {
            bump,
            version,
            upgrade_consumers,
            consumers_file,
            dry_run,
            no_push,
            ..
        } => {
            assert_eq!(bump, None);
            assert_eq!(version, None);
            assert!(!upgrade_consumers);
            assert_eq!(
                consumers_file,
                PathBuf::from(".idle-theme-consumers.local.toml")
            );
            assert!(!dry_run);
            assert!(!no_push);
        }
        other => panic!("unexpected command: {other:?}"),
    }

    let full = parse_from([
        "xtask",
        "publish",
        "--bump",
        "minor",
        "--message",
        "ship it",
        "--upgrade-consumers",
        "--consumers-file",
        "custom.toml",
        "--dry-run",
        "--no-push",
    ])
    .unwrap();
    assert!(matches!(
        full.command,
        CliCommand::Publish {
            bump: Some(BumpKind::Minor),
            upgrade_consumers: true,
            dry_run: true,
            no_push: true,
            ..
        }
    ));
    assert!(parse_from(["xtask", "publish", "--version", "1.2.3"]).is_ok());
    assert!(parse_from(["xtask", "publish", "--bump", "patch", "--version", "1.2.3"]).is_err());
}

#[test]
fn semver_bumping_and_cargo_config_patch_detection() {
    assert_eq!(bump_semver("0.1.2", BumpKind::Patch).unwrap(), "0.1.3");
    assert_eq!(bump_semver("0.1.2", BumpKind::Minor).unwrap(), "0.2.0");
    assert_eq!(bump_semver("0.1.2", BumpKind::Major).unwrap(), "1.0.0");
    assert_eq!(
        bump_semver("1.4.2-rc.1+build.9", BumpKind::Patch).unwrap(),
        "1.4.3"
    );
    assert!(bump_semver("v0.1.2", BumpKind::Patch).is_err());
    assert_eq!(
        resolve_target_version("0.1.2", None, None).unwrap(),
        "0.1.3"
    );
    assert_eq!(
        resolve_target_version("0.1.2", Some(BumpKind::Major), Some("0.5.0")).unwrap(),
        "0.5.0"
    );
    assert!(resolve_target_version("0.1.2", None, Some("bad")).is_err());

    assert!(!cargo_config_has_patch("[alias]\nxtask = \"run -p xtask --\"\n").unwrap());
    assert!(!cargo_config_has_patch("# [patch.\"https://example.invalid/a.git\"]\n").unwrap());
    assert!(
        cargo_config_has_patch(
            "[patch.\"https://github.com/IdleThought/idle-theme.git\"]\nidle-theme-core = { path = \"../x\" }\n"
        )
        .unwrap()
    );
}

#[test]
fn rewrite_consumer_cargo_toml_only_touches_idle_theme_lines() {
    let input = format!(
        "# keep {IDLE_THEME_GIT_URL} tag = \"v0.0.1\"\n\
         [workspace.dependencies]\n\
         other = {{ git = \"https://github.com/example/other.git\", tag = \"v9.9.9\" }}\n\
         idle-theme-core = {{ git = \"{IDLE_THEME_GIT_URL}\", tag = \"v0.1.2\" }}\n\
         idle-theme-check = {{ git = \"{IDLE_THEME_GIT_URL}\", tag = \"v0.1.2\", default-features = false }} # inline\n"
    );
    let (out, count) = rewrite_consumer_cargo_toml(&input, "v0.1.3").unwrap();
    assert_eq!(count, 2);
    assert!(!out.contains('\r'));
    assert!(out.ends_with('\n'));
    assert!(out.contains("# keep"));
    assert!(out.contains("tag = \"v0.0.1\""));
    assert!(out.contains("tag = \"v9.9.9\""));
    assert!(out.contains(&format!(
        "idle-theme-core = {{ git = \"{IDLE_THEME_GIT_URL}\", tag = \"v0.1.3\" }}"
    )));
    assert!(out.contains(&format!(
        "idle-theme-check = {{ git = \"{IDLE_THEME_GIT_URL}\", tag = \"v0.1.3\", default-features = false }} # inline"
    )));
    let untagged =
        format!("idle-theme-core = {{ git = \"{IDLE_THEME_GIT_URL}\", branch = \"main\" }}\n");
    assert!(rewrite_consumer_cargo_toml(&untagged, "v0.1.3").is_err());
    assert!(rewrite_consumer_cargo_toml(&input, "0.1.3").is_err());
}

#[test]
fn parse_consumers_toml_applies_defaults_and_validates() {
    let raw = r#"
[[consumer]]
name = "minimal"
path = "../minimal"

[[consumer]]
name = "full"
path = "../full"
copy_ai = true
sync_cmds = [["cargo", "xtask", "sync-theme"]]
verify_cmds = [["cargo", "xtask", "check-theme"]]
stage_paths = ["Cargo.toml", "Cargo.lock", "ai"]
auto_commit = false
auto_push = false
"#;
    let parsed = parse_consumers_toml(raw).unwrap();
    assert_eq!(parsed.len(), 2);
    assert!(!parsed[0].copy_ai);
    assert!(parsed[0].auto_commit);
    assert!(parsed[0].auto_push);
    assert_eq!(parsed[0].stage_paths, vec!["Cargo.toml", "Cargo.lock"]);
    assert!(parsed[1].copy_ai);
    assert!(!parsed[1].auto_commit);
    assert!(!parsed[1].auto_push);
    assert!(parse_consumers_toml("[[consumer]]\nname = \"\"\npath = \"../a\"\n").is_err());
    assert!(
        parse_consumers_toml("[[consumer]]\nname = \"a\"\npath = \"../a\"\nsync_cmds = [[]]\n")
            .is_err()
    );
}

#[test]
fn publish_commits_releasable_paths_and_pushes_annotated_tag() {
    let tmp = TempDirGuard::new("theme-ok");
    let (work, bare) = init_repo_with_bare_remote(&tmp.path, "idle-theme");
    write_lf(
        &work.join("Cargo.toml"),
        "[workspace.package]\nversion = \"0.1.2\"\nedition = \"2024\"\n",
    );
    write_lf(
        &work.join(".gitignore"),
        ".idle-theme-consumers.local.toml\n",
    );
    write_lf(
        &work.join("ai/manifest.json"),
        "{\"idle_theme_version\":\"0.1.2\"}\n",
    );
    git(&work, &["add", "--", "Cargo.toml", ".gitignore", "ai"]);
    git(&work, &["commit", "-m", "initial"]);
    git(&work, &["push", "-u", "origin", "main"]);

    write_lf(&work.join("scripts/check-theme.sh"), "#!/usr/bin/env sh\n");
    write_lf(&work.join(".idea/idle-theme.iml"), "<module/>\n");
    write_lf(
        &work.join(".idle-theme-consumers.local.toml"),
        "consumer = []\n",
    );

    let opts = default_opts(work.join(".idle-theme-consumers.local.toml"));
    let ok = run_publish_with_hooks(&work, &opts, |root| {
        write_lf(
            &root.join("ai/manifest.json"),
            "{\"idle_theme_version\":\"0.1.3\"}\n",
        );
        Ok(true)
    })
    .unwrap();
    assert!(ok);

    let cargo_after = fs::read_to_string(work.join("Cargo.toml")).unwrap();
    assert!(cargo_after.contains("version = \"0.1.3\""));
    let tree = git(&work, &["ls-tree", "-r", "--name-only", "HEAD"]);
    assert!(tree.contains("scripts/check-theme.sh"));
    assert!(!tree.contains(".idea/idle-theme.iml"));
    assert!(!tree.contains(".idle-theme-consumers.local.toml"));
    assert_eq!(git(&work, &["cat-file", "-t", "v0.1.3"]).trim(), "tag");
    assert_eq!(git(&bare, &["cat-file", "-t", "v0.1.3"]).trim(), "tag");
    assert_eq!(
        git(&bare, &["log", "-1", "--format=%s", "refs/heads/main"]).trim(),
        "release: v0.1.3"
    );
}

#[test]
fn publish_aborts_before_git_mutation_when_verification_fails() {
    let tmp = TempDirGuard::new("theme-fail");
    let (work, bare) = init_repo_with_bare_remote(&tmp.path, "idle-theme");
    write_lf(
        &work.join("Cargo.toml"),
        "[workspace.package]\nversion = \"0.1.2\"\nedition = \"2024\"\n",
    );
    git(&work, &["add", "--", "Cargo.toml"]);
    git(&work, &["commit", "-m", "initial"]);
    git(&work, &["push", "-u", "origin", "main"]);
    let head_before = git(&work, &["rev-parse", "HEAD"]);

    let opts = default_opts(work.join(".idle-theme-consumers.local.toml"));
    let ok = run_publish_with_hooks(&work, &opts, |_| Ok(false)).unwrap();
    assert!(!ok);
    assert_eq!(git(&work, &["rev-parse", "HEAD"]), head_before);
    assert!(git(&work, &["tag", "-l", "v0.1.3"]).trim().is_empty());
    assert!(git(&bare, &["tag", "-l", "v0.1.3"]).trim().is_empty());
}

fn setup_consumer_repo(base: &Path, name: &str, cargo_toml: &str) -> (PathBuf, PathBuf) {
    let (work, bare) = init_repo_with_bare_remote(base, name);
    write_lf(&work.join("Cargo.toml"), cargo_toml);
    write_lf(&work.join("Cargo.lock"), "version = 4\n");
    write_lf(&work.join("ai/manifest.json"), "{}\n");
    git(&work, &["add", "--", "Cargo.toml", "Cargo.lock", "ai"]);
    git(&work, &["commit", "-m", "initial"]);
    git(&work, &["push", "-u", "origin", "main"]);
    (work, bare)
}

#[test]
fn consumer_upgrade_handles_all_four_outcomes_and_dry_run() {
    let tmp = TempDirGuard::new("consumers");
    let ws_root = tmp.path.join("idle-theme");
    write_lf(&ws_root.join("ai/AI_UI_CONTRACT.md"), "# contract v0.1.3\n");
    write_lf(&ws_root.join("ai/manifest.json"), "{\"v\":\"0.1.3\"}\n");
    let dep_line = format!(
        "[workspace.dependencies]\nidle-theme-core = {{ git = \"{IDLE_THEME_GIT_URL}\", tag = \"v0.1.2\" }}\n"
    );

    let (ok_work, ok_bare) = setup_consumer_repo(&tmp.path, "app-ok", &dep_line);
    let (skip_work, _) = setup_consumer_repo(
        &tmp.path,
        "app-unmigrated",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\n",
    );
    let (dirty_work, _) = setup_consumer_repo(&tmp.path, "app-dirty", &dep_line);
    write_lf(&dirty_work.join("untracked.txt"), "wip\n");
    let (fail_work, fail_bare) = setup_consumer_repo(&tmp.path, "app-fail", &dep_line);

    let make_cfg = |name: &str, path: PathBuf, verify_cmds: Vec<Vec<String>>| ConsumerConfig {
        name: name.to_string(),
        path,
        copy_ai: true,
        sync_cmds: Vec::new(),
        verify_cmds,
        stage_paths: vec![
            "Cargo.toml".to_string(),
            "Cargo.lock".to_string(),
            "ai".to_string(),
        ],
        auto_commit: true,
        auto_push: true,
    };

    let cfg_ok = make_cfg(
        "app-ok",
        ok_work.clone(),
        vec![vec!["git".to_string(), "--version".to_string()]],
    );
    let cfg_skip = make_cfg("app-unmigrated", skip_work.clone(), Vec::new());
    let cfg_dirty = make_cfg("app-dirty", dirty_work.clone(), Vec::new());
    let cfg_missing = make_cfg("app-missing", tmp.path.join("no-such-repo"), Vec::new());
    let cfg_fail = make_cfg(
        "app-fail",
        fail_work.clone(),
        vec![vec![
            "git".to_string(),
            "rev-parse".to_string(),
            "--verify".to_string(),
            "refs/heads/does-not-exist-xyz".to_string(),
        ]],
    );

    assert_eq!(
        inspect_consumer_dry_run(&tmp.path, &cfg_ok),
        DryRunConsumerStatus::WouldUpgrade
    );
    assert_eq!(
        inspect_consumer_dry_run(&tmp.path, &cfg_skip),
        DryRunConsumerStatus::WouldSkipNotUsing
    );
    assert!(matches!(
        inspect_consumer_dry_run(&tmp.path, &cfg_dirty),
        DryRunConsumerStatus::WouldSkipDirtyOrNonMain(_)
    ));
    assert!(matches!(
        inspect_consumer_dry_run(&tmp.path, &cfg_missing),
        DryRunConsumerStatus::WouldSkipMissing(_)
    ));

    let res_ok = upgrade_consumer(&ws_root, &tmp.path, &cfg_ok, "0.1.3");
    assert_eq!(res_ok.outcome, ConsumerOutcome::UpgradedAndPushed);
    assert!(
        fs::read_to_string(ok_work.join("Cargo.toml"))
            .unwrap()
            .contains("v0.1.3")
    );
    assert_eq!(
        fs::read_to_string(ok_work.join("ai/AI_UI_CONTRACT.md")).unwrap(),
        "# contract v0.1.3\n"
    );
    assert_eq!(
        git(&ok_bare, &["log", "-1", "--format=%s", "refs/heads/main"]).trim(),
        "chore(theme): bump idle-theme to v0.1.3"
    );

    let res_skip = upgrade_consumer(&ws_root, &tmp.path, &cfg_skip, "0.1.3");
    assert_eq!(res_skip.outcome, ConsumerOutcome::SkippedNotUsing);
    assert!(!skip_work.join("ai/AI_UI_CONTRACT.md").exists());

    let res_dirty = upgrade_consumer(&ws_root, &tmp.path, &cfg_dirty, "0.1.3");
    assert!(matches!(
        res_dirty.outcome,
        ConsumerOutcome::SkippedDirtyOrNonMain(_)
    ));
    assert!(
        fs::read_to_string(dirty_work.join("Cargo.toml"))
            .unwrap()
            .contains("v0.1.2")
    );

    let fail_bare_head = git(&fail_bare, &["rev-parse", "refs/heads/main"]);
    let fail_work_head = git(&fail_work, &["rev-parse", "HEAD"]);
    let res_fail = upgrade_consumer(&ws_root, &tmp.path, &cfg_fail, "0.1.3");
    assert!(matches!(res_fail.outcome, ConsumerOutcome::Failed(_)));
    assert!(
        fs::read_to_string(fail_work.join("Cargo.toml"))
            .unwrap()
            .contains("v0.1.3")
    );
    assert_eq!(git(&fail_work, &["rev-parse", "HEAD"]), fail_work_head);
    assert_eq!(
        git(&fail_bare, &["rev-parse", "refs/heads/main"]),
        fail_bare_head
    );
}

#[test]
fn stage_consumer_paths_stages_deleted_and_added_dist_assets() {
    let tmp = TempDirGuard::new("dist-stage");
    let (work, _) = init_repo_with_bare_remote(&tmp.path, "app-dist");
    write_lf(&work.join("dist/old-hash.js"), "old\n");
    git(&work, &["add", "--", "dist"]);
    git(&work, &["commit", "-m", "initial dist"]);

    fs::remove_file(work.join("dist/old-hash.js")).unwrap();
    write_lf(&work.join("dist/new-hash.js"), "new\n");

    stage_consumer_paths(&work, &["dist".to_string()]).unwrap();
    let status = git(&work, &["status", "--porcelain"]);
    assert!(
        status.contains("old-hash.js") && status.contains("new-hash.js"),
        "expected both old and new dist assets staged, got: {status}"
    );
    assert!(!status.lines().any(|l| l.starts_with("??")));
}
