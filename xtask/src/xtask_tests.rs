//! Unit and integration tests for `xtask`.

use std::path::PathBuf;

use crate::cli::{Command, parse_from, resolve_release_version};
use crate::hygiene::{
    check_run_xml_basic, find_local_path_leak, find_username_leak, run_repo_hygiene,
};
use crate::purity::{BANNED_DIOXUS_CRATES, validate_banned_crates, validate_direct_deps};
use crate::release::{
    check_tag_available, format_manual_checklist, is_tag_list_empty, is_valid_semver,
    read_workspace_version, run_release_prep, update_workspace_version,
};

#[test]
fn cli_parses_all_subcommands_and_flags() {
    assert!(matches!(
        parse_from(["xtask", "check"]).unwrap().command,
        Command::Check { offline: false }
    ));
    assert!(matches!(
        parse_from(["xtask", "check", "--offline"]).unwrap().command,
        Command::Check { offline: true }
    ));
    assert!(matches!(
        parse_from(["xtask", "lint", "--path", "crates"])
            .unwrap()
            .command,
        Command::Lint { .. }
    ));
    assert!(matches!(
        parse_from(["xtask", "export-contract", "--check"])
            .unwrap()
            .command,
        Command::ExportContract { check: true, .. }
    ));
    assert!(matches!(
        parse_from([
            "xtask",
            "export-ts",
            "--out",
            "target/ts-bridge",
            "--legacy-aliases"
        ])
        .unwrap()
        .command,
        Command::ExportTs {
            legacy_aliases: true,
            ..
        }
    ));
    assert!(matches!(
        parse_from(["xtask", "verify-determinism"]).unwrap().command,
        Command::VerifyDeterminism { .. }
    ));
    assert!(matches!(
        parse_from(["xtask", "verify-wcag"]).unwrap().command,
        Command::VerifyWcag
    ));
    assert!(matches!(
        parse_from(["xtask", "release-prep", "--version", "0.2.0"])
            .unwrap()
            .command,
        Command::ReleasePrep { .. }
    ));
    assert!(matches!(
        parse_from(["xtask", "release-prep", "--dry-run", "0.1.0"])
            .unwrap()
            .command,
        Command::ReleasePrep { dry_run: true, .. }
    ));
    assert!(matches!(
        parse_from(["xtask", "release", "--dry-run"])
            .unwrap()
            .command,
        Command::ReleasePrep { dry_run: true, .. }
    ));
    assert!(matches!(
        parse_from(["xtask", "bump", "0.2.0", "--dry-run"])
            .unwrap()
            .command,
        Command::Bump { dry_run: true, .. }
    ));
    assert!(matches!(
        parse_from(["xtask", "sweep-target"]).unwrap().command,
        Command::SweepTarget {
            dry_run: false,
            max_age_days: 2,
            max_gb: 3,
            all: false,
        }
    ));
    assert!(matches!(
        parse_from([
            "xtask",
            "sweep-target",
            "--dry-run",
            "--max-age-days",
            "5",
            "--max-gb",
            "7",
            "--all"
        ])
        .unwrap()
        .command,
        Command::SweepTarget {
            dry_run: true,
            max_age_days: 5,
            max_gb: 7,
            all: true,
        }
    ));
    assert!(matches!(
        parse_from(["xtask", "package-release"]).unwrap().command,
        Command::PackageRelease {
            keep_debug: false,
            clean_all: false,
        }
    ));
    assert!(matches!(
        parse_from(["xtask", "package-release", "--keep-debug"])
            .unwrap()
            .command,
        Command::PackageRelease {
            keep_debug: true,
            clean_all: false,
        }
    ));
    assert!(matches!(
        parse_from(["xtask", "package-release", "--clean-all"])
            .unwrap()
            .command,
        Command::PackageRelease {
            keep_debug: false,
            clean_all: true,
        }
    ));
    assert!(parse_from(["xtask", "package-release", "--keep-debug", "--clean-all"]).is_err());
    assert!(matches!(
        parse_from(["xtask", "run-release"]).unwrap().command,
        Command::RunRelease
    ));
    assert_eq!(
        resolve_release_version(Some("0.2.0"), None).unwrap(),
        Some("0.2.0")
    );
    assert!(resolve_release_version(Some("0.2.0"), Some("0.3.0")).is_err());
}

#[test]
fn semver_validation_accepts_valid_and_rejects_invalid() {
    for good in [
        "0.1.0",
        "1.2.3",
        "1.0.0-alpha.1",
        "2.0.0+build.42",
        "0.2.0-rc.1+abc",
    ] {
        assert!(is_valid_semver(good), "expected valid SemVer: {good}");
    }
    for bad in ["", "v0.1.0", "01.0.0", "1.0", "1.0.0.0", "1.0.0-", "1.0.0+"] {
        assert!(!is_valid_semver(bad), "expected invalid SemVer: {bad}");
    }
}

#[test]
fn workspace_version_update_preserves_lf_and_comments() {
    let sample = "[workspace]\nresolver = \"3\"\n\n[workspace.package]\n# keep comment\nversion = \"0.1.0\"\nedition = \"2024\"\n";
    let updated = update_workspace_version(sample, "0.2.0").unwrap();
    assert_eq!(read_workspace_version(sample).unwrap(), "0.1.0");
    assert_eq!(read_workspace_version(&updated).unwrap(), "0.2.0");
    assert!(updated.contains("version = \"0.2.0\""));
    assert!(updated.contains("# keep comment"));
    assert!(!updated.contains('\r'));
    assert!(updated.ends_with('\n'));
    assert!(update_workspace_version(sample, "v0.2.0").is_err());
}

#[test]
fn purity_validators_match_exact_deps_and_allow_windows_link() {
    let core_tree = "idle-theme-core v0.1.0\nserde v1.0.230\nthiserror v2.0.21\n";
    assert!(validate_direct_deps("idle-theme-core", core_tree, &["serde", "thiserror"]).is_ok());
    assert!(
        validate_direct_deps(
            "idle-theme-core",
            "idle-theme-core v0.1.0\nserde v1.0.0\n",
            &["serde", "thiserror"]
        )
        .is_err()
    );

    let headless_ok = "idle-theme-dioxus v0.1.0\ndioxus v0.7.10\nwindows-link v0.2.1\n";
    assert!(validate_banned_crates("idle-theme-dioxus", headless_ok, BANNED_DIOXUS_CRATES).is_ok());

    for bad in [
        "wry v0.50.0",
        "dioxus-desktop v0.7.10",
        "windows-sys v0.59.0",
        "webkit2gtk-sys v2.0.0",
    ] {
        let tree = format!("idle-theme-dioxus v0.1.0\n{bad}\n");
        assert!(
            validate_banned_crates("idle-theme-dioxus", &tree, BANNED_DIOXUS_CRATES).is_err(),
            "expected banned hit for {bad}"
        );
    }
}

#[test]
fn hygiene_detects_path_and_username_leaks_without_false_positives() {
    let win_path = format!("{}:{}Users{}alice{}repo", "C", "\\", "\\", "\\");
    let unix_path = format!("/{}/{}/repo", "Users", "alice");
    let file_uri = format!("{}://{}/repo", "file", "/C");
    assert!(find_local_path_leak(&win_path).is_some());
    assert!(find_local_path_leak(&unix_path).is_some());
    assert!(find_local_path_leak(&file_uri).is_some());
    assert!(find_local_path_leak("workingDirectory=\"file://$PROJECT_DIR$\"").is_none());
    assert!(find_local_path_leak("emit:\\n").is_none());

    assert!(find_username_leak("https://github.com/IdleThought/repo.git", Some("idle")).is_none());
    assert!(find_username_leak("owned by idle locally", Some("idle")).is_some());
    assert!(find_username_leak("owned by alice locally", Some("alice")).is_some());
    assert!(
        find_username_leak(
            "https://github.com/IdleThought/idle-theme.git",
            Some("alice")
        )
        .is_none()
    );
}

#[test]
fn run_xml_basic_validates_markers_and_entities() {
    let good = "<component name=\"ProjectRunConfigurationManager\">\n  <configuration name=\"A &amp; B\" type=\"CargoCommandRunConfiguration\">\n    <option name=\"workingDirectory\" value=\"file://$PROJECT_DIR$\" />\n  </configuration>\n</component>\n";
    assert!(check_run_xml_basic(".run/ok.run.xml", good).is_empty());

    let bad = "<component name=\"ProjectRunConfigurationManager\">\n  <configuration name=\"A & B\" type=\"CargoCommandRunConfiguration\">\n    <option name=\"workingDirectory\" value=\"file://$PROJECT_DIR$\" />\n  </configuration>\n</component>\n";
    assert!(!check_run_xml_basic(".run/bad.run.xml", bad).is_empty());

    let shell_ok = "<component name=\"ProjectRunConfigurationManager\">\n  <configuration name=\"Run App\" type=\"ShConfigurationType\">\n    <option name=\"SCRIPT_WORKING_DIRECTORY\" value=\"$PROJECT_DIR$\" />\n  </configuration>\n</component>\n";
    assert!(check_run_xml_basic(".run/shell.run.xml", shell_ok).is_empty());

    let missing_type = "<component name=\"ProjectRunConfigurationManager\">\n  <configuration name=\"NoType\">\n    <option name=\"workingDirectory\" value=\"$PROJECT_DIR$\" />\n  </configuration>\n</component>\n";
    assert!(!check_run_xml_basic(".run/notype.run.xml", missing_type).is_empty());

    let alias_bad = "<component name=\"ProjectRunConfigurationManager\">\n  <configuration name=\"Alias\" type=\"CargoCommandRunConfiguration\">\n    <option name=\"command\" value=\"xtask sweep-target\" />\n    <option name=\"workingDirectory\" value=\"file://$PROJECT_DIR$\" />\n  </configuration>\n</component>\n";
    assert!(!check_run_xml_basic(".run/alias.run.xml", alias_bad).is_empty());
}

#[test]
fn repo_hygiene_skips_binary_files_in_runnable_executable() {
    let dir = std::env::temp_dir().join(format!("idle-theme-hygiene-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("runnable-executable")).unwrap();
    std::fs::write(
        dir.join(".gitignore"),
        "/runnable-executable\ndocs/spec/000-ecosystem-audit.md\ndocs/spec/000-ecosystem-inventory.json\n.idle-theme-consumers.local.toml\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("runnable-executable/app.exe"),
        [0xFFu8, 0xFE, 0x00, 0x01],
    )
    .unwrap();
    let report = run_repo_hygiene(&dir).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        report.issues.is_empty(),
        "unexpected issues: {:?}",
        report.issues
    );
}

#[test]
fn manual_checklist_numbers_sequentially_for_same_and_bumped_versions() {
    let same = format_manual_checklist("0.1.0", "0.1.0", "v0.1.0");
    assert_eq!(same.len(), 5);
    for (idx, line) in same.iter().enumerate() {
        let prefix = format!("{}. ", idx + 1);
        assert!(
            line.starts_with(&prefix),
            "expected prefix '{prefix}' in '{line}'"
        );
    }
    assert!(same[0].contains("cargo xtask check"));
    assert!(
        same.iter()
            .all(|line| !line.starts_with("6. ") && !line.starts_with("7. "))
    );

    let bumped = format_manual_checklist("0.1.0", "0.2.0", "v0.2.0");
    assert_eq!(bumped.len(), 7);
    for (idx, line) in bumped.iter().enumerate() {
        let prefix = format!("{}. ", idx + 1);
        assert!(
            line.starts_with(&prefix),
            "expected prefix '{prefix}' in '{line}'"
        );
    }
    assert!(bumped[0].contains("cargo xtask bump 0.2.0"));
}

#[test]
fn release_prep_runs_read_only_on_workspace_root() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let ok = run_release_prep(&root, Some("99.99.99"), true).unwrap();
    assert!(ok);
    assert!(check_tag_available(&root, "v99.99.99"));
    assert!(!run_release_prep(&root, Some("not-a-semver"), true).unwrap());
}

#[test]
fn release_prep_detects_existing_tags_read_only() {
    assert!(is_tag_list_empty(""));
    assert!(is_tag_list_empty("   \n"));
    assert!(!is_tag_list_empty("v0.1.0\n"));

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let Ok(out) = std::process::Command::new("git")
        .current_dir(&root)
        .args(["tag", "-l", "v*"])
        .output()
    else {
        return;
    };
    if !out.status.success() {
        return;
    }
    let tags = String::from_utf8_lossy(&out.stdout);
    if let Some(existing_tag) = tags
        .lines()
        .map(str::trim)
        .find(|tag| tag.strip_prefix('v').is_some_and(is_valid_semver))
    {
        let ver = existing_tag.trim_start_matches('v');
        assert!(!check_tag_available(&root, existing_tag));
        assert!(!run_release_prep(&root, Some(ver), true).unwrap());
    }
}

#[test]
fn cli_parses_lint_fix_and_audit_consumers_flags() {
    assert!(matches!(
        parse_from([
            "xtask",
            "lint",
            "--path",
            "crates",
            "--format",
            "json",
            "--fix",
            "--dry-run",
            "--unsafe-fixes"
        ])
        .unwrap()
        .command,
        Command::Lint {
            fix: true,
            dry_run: true,
            unsafe_fixes: true,
            ..
        }
    ));
    assert!(matches!(
        parse_from([
            "xtask",
            "audit-consumers",
            "--repo",
            ".",
            "--format",
            "json",
            "--fix",
            "--dry-run"
        ])
        .unwrap()
        .command,
        Command::AuditConsumers {
            fix: true,
            dry_run: true,
            ..
        }
    ));
    assert!(matches!(
        parse_from(["xtask", "consumer-check", "--only", "demo"])
            .unwrap()
            .command,
        Command::AuditConsumers { .. }
    ));
}

#[test]
fn audit_consumers_handles_clean_and_missing_repos_gracefully() {
    let dir = std::env::temp_dir().join(format!("idle-theme-audit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let good = dir.join("good_repo");
    std::fs::create_dir_all(&good).unwrap();
    std::fs::write(
        good.join("panel.css"),
        ".it-card {\n  background: var(--it-bg-surface);\n}\n",
    )
    .unwrap();
    let missing = dir.join("missing_repo");

    let opts = crate::audit::AuditOptions {
        repos: vec![good, missing],
        consumers_file: PathBuf::from(".idle-theme-consumers.local.toml"),
        only: Vec::new(),
        json: true,
        fix_options: idle_theme_check::FixOptions::default(),
        check_ai_contract: false,
    };
    let ok = crate::audit::run_audit_consumers(&dir, &opts).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok);
}

#[test]
fn cli_parses_audit_deps_and_runs_fleet_check() {
    assert!(matches!(
        parse_from([
            "xtask",
            "audit-deps",
            "--repo",
            ".",
            "--format",
            "json",
            "--strict",
            "--fail-on-lock",
            "--lock-patch-skew",
            "--include-self",
            "false"
        ])
        .unwrap()
        .command,
        Command::AuditDeps(args)
            if args.strict && args.fail_on_lock && args.lock_patch_skew && !args.include_self
    ));
    assert!(matches!(
        parse_from(["xtask", "deps-audit", "--only", "demo"])
            .unwrap()
            .command,
        Command::AuditDeps(_)
    ));

    let dir = std::env::temp_dir().join(format!("idle-theme-audit-deps-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let repo_a = dir.join("repo_a");
    let repo_b = dir.join("repo_b");
    std::fs::create_dir_all(&repo_a).unwrap();
    std::fs::create_dir_all(&repo_b).unwrap();
    std::fs::write(
        repo_a.join("Cargo.toml"),
        "[workspace]\nresolver = \"3\"\nmembers = []\n[workspace.package]\nedition = \"2024\"\nrust-version = \"1.95\"\n[workspace.dependencies]\nreqwest = \"0.12\"\n",
    )
    .unwrap();
    std::fs::write(
        repo_b.join("Cargo.toml"),
        "[workspace]\nresolver = \"3\"\nmembers = []\n[workspace.package]\nedition = \"2024\"\nrust-version = \"1.95\"\n[workspace.dependencies]\nreqwest = \"0.13\"\n",
    )
    .unwrap();
    let missing = dir.join("missing_repo");

    let base_args = crate::audit_deps::AuditDepsArgs {
        repo: vec![repo_a, repo_b, missing],
        consumers_file: PathBuf::from(".idle-theme-consumers.local.toml"),
        include_self: false,
        only: Vec::new(),
        format: crate::cli::ReportFormat::Json,
        json: true,
        check_lockfile: true,
        lock_patch_skew: false,
        strict: false,
        fail_on_lock: false,
    };
    assert!(crate::audit_deps::run_audit_deps(&dir, &base_args).unwrap());

    let mut strict_args = base_args;
    strict_args.strict = true;
    assert!(!crate::audit_deps::run_audit_deps(&dir, &strict_args).unwrap());
    let _ = std::fs::remove_dir_all(&dir);
}
