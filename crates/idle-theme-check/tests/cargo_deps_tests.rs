//! Integration tests for `IT022` (`[cargo_deps]`) and shared fleet dependency drift analysis.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use idle_theme_check::cargo_deps::{
    FleetDriftKind, FleetLockKind, FleetRepoAnalysis, analyze_fleet, evaluate_cargo_deps_policy,
    inspect_workspace, inspect_workspace_with_options,
};
use idle_theme_check::{LintConfig, LintRuleId, Severity, run_lint};

fn temp_dir(label: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "idle-theme-cargo-deps-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_file(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(p, text).expect("write file");
}

fn it022_hits(report: &idle_theme_check::LintReport) -> Vec<&idle_theme_check::Violation> {
    report
        .violations
        .iter()
        .filter(|v| v.rule == LintRuleId::It022)
        .collect()
}

#[test]
fn unconfigured_repo_and_explicit_disable_emit_zero_it022() {
    let dir = temp_dir("inactive");
    write_file(
        &dir,
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/a\"]\n[workspace.package]\nedition = \"2021\"\nrust-version = \"1.80\"\n",
    );
    write_file(
        &dir,
        "crates/a/Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies]\nserde = \"0.9\"\n",
    );

    let default_cfg = LintConfig::from_toml_str("schema_version = 1\n").expect("cfg");
    let r1 = run_lint(&dir, &default_cfg).expect("lint default");
    assert!(it022_hits(&r1).is_empty(), "{}", r1.format_text());

    let disabled_cfg = LintConfig::from_toml_str(
        "schema_version = 1\n[cargo_deps]\nenabled = false\nedition = \"2024\"\n",
    )
    .expect("disabled cfg");
    let r2 = run_lint(&dir, &disabled_cfg).expect("lint disabled");
    let _ = fs::remove_dir_all(&dir);
    assert!(it022_hits(&r2).is_empty(), "{}", r2.format_text());
}

#[test]
fn validates_toolchain_inheritance_conflicts_and_allow_list() {
    let dir = temp_dir("ws-inherit");
    write_file(
        &dir,
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n\
         [workspace.package]\nedition = \"2021\"\nrust-version = \"1.85\"\n\
         [workspace.dependencies]\nserde = \"1\"\nanyhow = \"1\"\n",
    );
    write_file(
        &dir,
        "crates/a/Cargo.toml",
        "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version.workspace = true\n\
         [dependencies]\nserde = \"1\"\nanyhow = \"1\"\nfoo = \"0.1\"\n",
    );
    write_file(
        &dir,
        "crates/b/Cargo.toml",
        "[package]\nname = \"b\"\nversion = \"0.1.0\"\nedition.workspace = true\nrust-version.workspace = true\n\
         [dependencies]\nserde.workspace = true\nfoo = \"0.2\"\n",
    );

    let cfg = LintConfig::from_toml_str(
        "schema_version = 1\n\
         [cargo_deps]\n\
         edition = \"2024\"\n\
         rust_version = \"1.95\"\n\
         resolver = \"3\"\n\
         require_workspace_inheritance = true\n\
         allow_non_workspace_deps = [\"anyhow\"]\n",
    )
    .expect("cfg");
    let report = run_lint(&dir, &cfg).expect("lint");
    let _ = fs::remove_dir_all(&dir);

    let hits = it022_hits(&report);
    let msgs: Vec<&str> = hits.iter().map(|v| v.message.as_str()).collect();
    assert!(
        msgs.iter().any(|m| m.contains("resolver is '2'")),
        "{msgs:?}"
    );
    assert!(
        msgs.iter()
            .any(|m| m.contains("workspace edition is '2021'")),
        "{msgs:?}"
    );
    assert!(
        msgs.iter()
            .any(|m| m.contains("workspace rust-version is '1.85'")),
        "{msgs:?}"
    );
    assert!(
        msgs.iter().any(|m| m.contains("duplicates edition")),
        "{msgs:?}"
    );
    assert!(
        msgs.iter().any(|m| m.contains("'serde' should inherit")),
        "{msgs:?}"
    );
    assert!(!msgs.iter().any(|m| m.contains("'anyhow'")), "{msgs:?}");
    assert!(
        msgs.iter()
            .any(|m| m.contains("conflicting versions declared for 'foo'")),
        "{msgs:?}"
    );
}

#[test]
fn checks_pinned_min_versions_idle_theme_tags_and_path_deps() {
    let dir = temp_dir("pins-tags");
    write_file(
        &dir,
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/app\", \"crates/idle-theme-local\"]\n\
         [workspace.dependencies]\n\
         dioxus = \"0.7.10\"\n\
         reqwest = \"0.12\"\n\
         serde = \"1.0\"\n\
         idle-theme-core = { git = \"https://github.com/IdleThought/idle-theme.git\", tag = \"v0.2.6\" }\n\
         idle-theme-css = { path = \"../other-idle-theme\" }\n",
    );
    write_file(
        &dir,
        "crates/idle-theme-local/Cargo.toml",
        "[package]\nname = \"idle-theme-local\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    write_file(
        &dir,
        "crates/app/Cargo.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\
         [dependencies]\n\
         idle-theme-local = { path = \"../idle-theme-local\" }\n\
         # idle-theme-allow: IT022\n\
         tokio = \"1.0\"\n",
    );

    let cfg = LintConfig::from_toml_str(
        "schema_version = 1\n\
         [cargo_deps]\n\
         idle_theme_tag = \"v0.2.7\"\n\
         forbid_idle_theme_path_dep = true\n\
         [cargo_deps.pinned_versions]\n\
         dioxus = \"=0.7.9\"\n\
         serde = \"1\"\n\
         tokio = \"2\"\n\
         [cargo_deps.min_versions]\n\
         reqwest = \"0.13.0\"\n",
    )
    .expect("cfg");
    let report = run_lint(&dir, &cfg).expect("lint");
    let _ = fs::remove_dir_all(&dir);

    let msgs: Vec<&str> = it022_hits(&report)
        .iter()
        .map(|v| v.message.as_str())
        .collect();
    assert!(
        msgs.iter()
            .any(|m| m.contains("idle-theme-core") && m.contains("v0.2.6")),
        "{msgs:?}"
    );
    assert!(
        msgs.iter()
            .any(|m| m.contains("path dependency forbidden for 'idle-theme-css'")),
        "{msgs:?}"
    );
    assert!(
        !msgs.iter().any(|m| m.contains("idle-theme-local")),
        "internal member must be exempt: {msgs:?}"
    );
    assert!(
        msgs.iter()
            .any(|m| m.contains("dioxus") && m.contains("=0.7.9")),
        "{msgs:?}"
    );
    assert!(
        !msgs.iter().any(|m| m.contains("serde")),
        "prefix pin 1 should accept 1.0: {msgs:?}"
    );
    assert!(
        !msgs.iter().any(|m| m.contains("tokio")),
        "allow comment should suppress tokio: {msgs:?}"
    );
    assert!(
        msgs.iter()
            .any(|m| m.contains("reqwest") && m.contains("below minimum")),
        "{msgs:?}"
    );
}

#[test]
fn detects_inconsistent_idle_theme_tags_without_fixed_tag() {
    let dir = temp_dir("tag-consistency");
    write_file(
        &dir,
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = []\n\
         [workspace.dependencies]\n\
         idle-theme-core = { git = \"https://github.com/IdleThought/idle-theme.git\", tag = \"v0.2.6\" }\n\
         idle-theme-css = { git = \"https://github.com/IdleThought/idle-theme.git\", tag = \"v0.2.7\" }\n",
    );
    let cfg = LintConfig::from_toml_str(
        "schema_version = 1\n[cargo_deps]\nrequire_consistent_idle_theme_tag = true\n",
    )
    .expect("cfg");
    let report = run_lint(&dir, &cfg).expect("lint");
    let _ = fs::remove_dir_all(&dir);
    let hits = it022_hits(&report);
    assert_eq!(hits.len(), 1, "{}", report.format_text());
    assert!(hits[0].message.contains("v0.2.6, v0.2.7"));
}

#[test]
fn lockfile_checks_respect_warn_non_blocking_error_and_ignores() {
    let dir = temp_dir("lockfile");
    write_file(
        &dir,
        "Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    write_file(
        &dir,
        "Cargo.lock",
        "version = 4\n\
         [[package]]\nname = \"rand\"\nversion = \"0.8.5\"\nsource = \"registry+https://x\"\n\
         [[package]]\nname = \"rand\"\nversion = \"0.9.0\"\nsource = \"registry+https://x\"\n\
         [[package]]\nname = \"ignored-dup\"\nversion = \"1.0.0\"\nsource = \"registry+https://x\"\n\
         [[package]]\nname = \"ignored-dup\"\nversion = \"2.0.0\"\nsource = \"registry+https://x\"\n\
         [[package]]\nname = \"serde\"\nversion = \"1.0.210\"\nsource = \"registry+https://x\"\n\
         [[package]]\nname = \"serde\"\nversion = \"1.0.220\"\nsource = \"registry+https://x\"\n",
    );

    let warn_cfg = LintConfig::from_toml_str(
        "schema_version = 1\n[rules]\nIT022 = \"error\"\n[cargo_deps]\ncheck_lockfile = \"warn\"\nreport_lock_patch_skew = true\nignore_lock_duplicates = [\"ignored-dup\"]\n",
    )
    .expect("warn cfg");
    let warn_report = run_lint(&dir, &warn_cfg).expect("lint warn");
    let warn_hits = it022_hits(&warn_report);
    assert_eq!(warn_hits.len(), 2, "{}", warn_report.format_text());
    assert!(
        warn_hits.iter().all(|v| v.severity == Severity::Warning),
        "check_lockfile=warn must remain non-blocking even when [rules] IT022=error: {}",
        warn_report.format_text()
    );

    let err_cfg = LintConfig::from_toml_str(
        "schema_version = 1\n[cargo_deps]\ncheck_lockfile = \"error\"\nignore_lock_duplicates = [\"ignored-dup\"]\n",
    )
    .expect("err cfg");
    let err_report = run_lint(&dir, &err_cfg).expect("lint err");
    let err_hits = it022_hits(&err_report);
    assert_eq!(err_hits.len(), 1, "{}", err_report.format_text());
    assert_eq!(err_hits[0].severity, Severity::Error);
    assert!(err_hits[0].message.contains("rand"));

    let off_cfg = LintConfig::from_toml_str(
        "schema_version = 1\n[rules]\nIT022 = \"off\"\n[cargo_deps]\ncheck_lockfile = \"error\"\n",
    )
    .expect("off cfg");
    let off_report = run_lint(&dir, &off_cfg).expect("lint off");
    let _ = fs::remove_dir_all(&dir);
    assert!(it022_hits(&off_report).is_empty());
}

#[test]
fn analyze_fleet_reports_toolchain_tag_major_spec_and_lock_drift_without_paths() {
    let base = temp_dir("fleet");
    let repo_theme = base.join("idle-theme");
    let repo_a = base.join("app-a");
    let repo_b = base.join("app-b");

    write_file(
        &repo_theme,
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = []\n[workspace.package]\nversion = \"0.2.7\"\nedition = \"2024\"\nrust-version = \"1.95\"\n",
    );
    write_file(
        &repo_a,
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = []\n[workspace.package]\nedition = \"2024\"\nrust-version = \"1.95\"\n\
         [workspace.dependencies]\nreqwest = \"0.12\"\ndioxus = \"0.7\"\nidle-theme-core = { git = \"https://github.com/IdleThought/idle-theme.git\", tag = \"v0.2.7\" }\n",
    );
    write_file(
        &repo_a,
        "Cargo.lock",
        "version = 4\n\
         [[package]]\nname = \"reqwest\"\nversion = \"0.12.5\"\nsource = \"registry+https://x\"\n\
         [[package]]\nname = \"rand\"\nversion = \"0.8.5\"\nsource = \"registry+https://x\"\n\
         [[package]]\nname = \"rand\"\nversion = \"0.9.1\"\nsource = \"registry+https://x\"\n",
    );
    write_file(
        &repo_b,
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = []\n[workspace.package]\nedition = \"2021\"\nrust-version = \"1.90\"\n\
         [workspace.dependencies]\nreqwest = \"0.13\"\ndioxus = \"0.7.10\"\nidle-theme-core = { git = \"https://github.com/IdleThought/idle-theme.git\", tag = \"v0.2.6\" }\n",
    );
    write_file(
        &repo_b,
        "Cargo.lock",
        "version = 4\n[[package]]\nname = \"reqwest\"\nversion = \"0.13.1\"\nsource = \"registry+https://x\"\n",
    );

    let analyses = vec![
        FleetRepoAnalysis {
            name: "idle-theme".to_string(),
            status: "ok".to_string(),
            detail: None,
            snapshot: inspect_workspace(&repo_theme, "idle-theme").expect("theme snap"),
            it022_errors: 0,
            it022_warnings: 0,
        },
        FleetRepoAnalysis {
            name: "app-a".to_string(),
            status: "ok".to_string(),
            detail: None,
            snapshot: inspect_workspace(&repo_a, "app-a").expect("a snap"),
            it022_errors: 0,
            it022_warnings: 0,
        },
        FleetRepoAnalysis {
            name: "app-b".to_string(),
            status: "ok".to_string(),
            detail: None,
            snapshot: inspect_workspace(&repo_b, "app-b").expect("b snap"),
            it022_errors: 0,
            it022_warnings: 0,
        },
    ];
    let report = analyze_fleet(analyses, false);
    let text = report.format_text();
    let json = report.to_json_pretty().expect("json");
    let base_s = base.to_string_lossy().to_string();
    let _ = fs::remove_dir_all(&base);

    assert_eq!(report.repos_checked, 3);
    assert_eq!(report.toolchain_drift.len(), 3);
    assert!(report.idle_theme_tag_drift.is_some());
    assert!(
        report
            .dep_drift
            .iter()
            .any(|d| d.crate_name == "reqwest" && d.kind == FleetDriftKind::MajorDrift)
    );
    assert!(
        report
            .dep_drift
            .iter()
            .any(|d| d.crate_name == "dioxus" && d.kind == FleetDriftKind::SpecSkew)
    );
    assert!(report.lockfile_findings.iter().any(|l| l.repo == "app-a"
        && l.crate_name == "rand"
        && l.kind == FleetLockKind::MultiMajor));
    assert!(
        report
            .cross_repo_lock_skew
            .iter()
            .any(|c| c.crate_name == "reqwest")
    );
    assert!(!text.contains(&base_s) && !json.contains(&base_s));
}

#[test]
fn inspect_without_lockfile_and_direct_policy_match_run_lint() {
    let dir = temp_dir("direct-policy");
    write_file(
        &dir,
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = []\n[workspace.package]\nedition = \"2021\"\n",
    );
    write_file(&dir, "Cargo.lock", "not valid toml {{{");
    let snap = inspect_workspace_with_options(&dir, "demo", false)
        .expect("skip malformed lockfile when include_lockfile=false")
        .expect("snapshot");
    assert!(snap.lockfile.is_none());

    let cfg = LintConfig::from_toml_str(
        "schema_version = 1\n[cargo_deps]\nresolver = \"3\"\nedition = \"2024\"\ncheck_lockfile = \"off\"\n",
    )
    .expect("cfg");
    let mut direct = evaluate_cargo_deps_policy(&dir, &cfg, &snap);
    direct.sort();
    let lint = run_lint(&dir, &cfg).expect("run_lint");
    let _ = fs::remove_dir_all(&dir);
    let lint_it022: Vec<_> = lint
        .violations
        .into_iter()
        .filter(|v| v.rule == LintRuleId::It022)
        .collect();
    assert_eq!(direct, lint_it022);
}
