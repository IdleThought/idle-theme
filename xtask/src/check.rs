//! Full 10-step `cargo xtask check` acceptance gate orchestrator.

use std::path::Path;
use std::process::Command;

use idle_theme_check::{
    DeterminismStatus, LintConfig, run_lint, verify_all_builtin_wcag, verify_determinism,
};

use crate::{TaskResult, hygiene, purity, release};

/// Result of one acceptance gate step executed by `cargo xtask check`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepOutcome {
    /// Human-readable step label.
    pub name: String,
    /// Whether the step passed.
    pub passed: bool,
    /// Concise summary or failure detail.
    pub detail: String,
}

/// Runs all 10 workspace acceptance checks and prints a final pass/fail summary.
pub fn run_check(root: &Path, offline: bool) -> TaskResult<bool> {
    let mut outcomes = Vec::with_capacity(10);
    let mut step = 0usize;

    let mut run_step = |name: &str, f: &mut dyn FnMut() -> (bool, String)| {
        step += 1;
        println!("[STEP {step}/10] {name}");
        let (passed, detail) = f();
        let tag = if passed { "PASS" } else { "FAIL" };
        println!("[{tag}] {name}: {detail}");
        outcomes.push(StepOutcome {
            name: name.to_string(),
            passed,
            detail,
        });
    };

    run_step("cargo fmt --all -- --check", &mut || {
        run_cargo_step(root, &["fmt", "--all", "--", "--check"], false)
    });
    run_step("cargo clippy (default features)", &mut || {
        run_cargo_step(
            root,
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
            offline,
        )
    });
    run_step("cargo clippy (--all-features)", &mut || {
        run_cargo_step(
            root,
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--all-features",
                "--",
                "-D",
                "warnings",
            ],
            offline,
        )
    });
    run_step("cargo test --workspace", &mut || {
        run_workspace_tests(root, offline, false)
    });
    run_step("cargo test --workspace --all-features", &mut || {
        run_workspace_tests(root, offline, true)
    });
    run_step("idle-theme-check lint", &mut || check_lint(root));
    run_step("verify-determinism", &mut || {
        check_determinism(root, offline)
    });
    run_step("verify-wcag (16x11)", &mut check_wcag);
    run_step(
        "dependency-purity",
        &mut || match purity::run_dependency_purity(root, offline) {
            Ok(detail) => (true, detail),
            Err(errs) => (false, errs.join("; ")),
        },
    );
    run_step("repo-hygiene", &mut || check_hygiene(root));

    let passed_count = outcomes.iter().filter(|o| o.passed).count();
    let total = outcomes.len();
    println!("\n=== xtask check summary ({passed_count}/{total} passed) ===");
    for o in &outcomes {
        let tag = if o.passed { "PASS" } else { "FAIL" };
        println!("  [{tag}] {} -- {}", o.name, o.detail);
    }
    Ok(passed_count == total)
}

fn run_workspace_tests(root: &Path, offline: bool, all_features: bool) -> (bool, String) {
    let mut ws_args = vec!["test", "--workspace", "--exclude", "xtask"];
    let mut xtask_args = vec!["test", "-p", "xtask", "--lib"];
    if all_features {
        ws_args.push("--all-features");
        xtask_args.push("--all-features");
    }
    let Some((ws_p, ws_f, ws_i)) = run_cargo_test_counts(root, &ws_args, offline) else {
        return (false, "workspace tests failed".to_string());
    };
    let Some((xt_p, xt_f, xt_i)) = run_cargo_test_counts(root, &xtask_args, offline) else {
        return (false, "xtask lib tests failed".to_string());
    };
    (
        true,
        format!(
            "{} passed, {} failed, {} ignored (workspace={ws_p}, xtask={xt_p})",
            ws_p + xt_p,
            ws_f + xt_f,
            ws_i + xt_i
        ),
    )
}

fn run_cargo_test_counts(
    root: &Path,
    args: &[&str],
    offline: bool,
) -> Option<(usize, usize, usize)> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = Command::new(cargo);
    cmd.current_dir(root);
    if offline {
        cmd.arg("--offline");
    }
    cmd.args(args);
    let output = match cmd.output() {
        Ok(o) => o,
        Err(err) => {
            eprintln!("spawn error: {err}");
            return None;
        }
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        let out_t = stdout.trim();
        let err_t = stderr.trim();
        if !out_t.is_empty() && !err_t.is_empty() {
            eprintln!("{out_t}\n{err_t}");
        } else {
            eprintln!("{out_t}{err_t}");
        }
        return None;
    }
    Some(tally_test_results(&stdout))
}

fn run_cargo_step(root: &Path, args: &[&str], offline: bool) -> (bool, String) {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = Command::new(cargo);
    cmd.current_dir(root);
    if offline {
        cmd.arg("--offline");
    }
    cmd.args(args);
    let output = match cmd.output() {
        Ok(o) => o,
        Err(err) => return (false, format!("spawn error: {err}")),
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        let out_t = stdout.trim();
        let err_t = stderr.trim();
        if !out_t.is_empty() && !err_t.is_empty() {
            eprintln!("{out_t}\n{err_t}");
        } else {
            eprintln!("{out_t}{err_t}");
        }
        return (false, format!("exit status {}", output.status));
    }
    (true, "ok".to_string())
}

fn tally_test_results(stdout: &str) -> (usize, usize, usize) {
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut ignored = 0usize;
    for line in stdout.lines() {
        if !line.starts_with("test result:") {
            continue;
        }
        let mut prev: Option<&str> = None;
        for tok in line.split_whitespace() {
            if let Some(p) = prev
                && let Ok(num) = p.parse::<usize>()
            {
                if tok.starts_with("passed") {
                    passed += num;
                } else if tok.starts_with("failed") {
                    failed += num;
                } else if tok.starts_with("ignored") {
                    ignored += num;
                }
            }
            prev = Some(tok);
        }
    }
    (passed, failed, ignored)
}

fn check_lint(root: &Path) -> (bool, String) {
    let cfg = match LintConfig::load_for_root(root, None) {
        Ok(c) => c,
        Err(err) => return (false, format!("config error: {err}")),
    };
    let report = match run_lint(root, &cfg) {
        Ok(r) => r,
        Err(err) => return (false, format!("lint error: {err}")),
    };
    if report.has_errors() {
        eprint!("{}", report.format_text());
    }
    (
        !report.has_errors(),
        format!(
            "{} files, {} errors, {} warnings",
            report.scanned_files, report.error_count, report.warning_count
        ),
    )
}

fn check_determinism(root: &Path, offline: bool) -> (bool, String) {
    let disk_ver = std::fs::read_to_string(root.join("Cargo.toml"))
        .ok()
        .and_then(|text| release::read_workspace_version(&text).ok());
    if let Some(ver) = disk_ver
        && ver != env!("CARGO_PKG_VERSION")
    {
        return check_determinism_via_subprocess(root, offline);
    }
    match verify_determinism(&root.join("ai"), &root.join("ts")) {
        Ok(report) => {
            let matched = report
                .entries
                .iter()
                .filter(|e| e.status == DeterminismStatus::Match)
                .count();
            let total = report.entries.len();
            let ok = report.ok && matched == total && total == 11;
            if !ok {
                for entry in &report.entries {
                    eprintln!("  {:?} {} {}", entry.status, entry.sha256, entry.path);
                }
            }
            (ok, format!("{matched}/{total} artifacts match SHA-256"))
        }
        Err(err) => (false, format!("determinism error: {err}")),
    }
}

fn check_determinism_via_subprocess(root: &Path, offline: bool) -> (bool, String) {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = Command::new(cargo);
    cmd.current_dir(root);
    if offline {
        cmd.arg("--offline");
    }
    cmd.args([
        "run",
        "-p",
        "idle-theme-check",
        "--",
        "verify-determinism",
        "--ai-dir",
        "ai",
        "--ts-dir",
        "ts",
    ]);
    let output = match cmd.output() {
        Ok(o) => o,
        Err(err) => return (false, format!("spawn error: {err}")),
    };
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let combined = format!(
            "{}{}",
            stdout.trim(),
            if stderr.is_empty() { "" } else { "\n" }
        );
        eprintln!("{combined}{}", stderr.trim());
        return (false, format!("exit status {}", output.status));
    }
    (
        true,
        "11/11 artifacts match SHA-256 (rebuilt idle-theme-check)".to_string(),
    )
}

fn check_wcag() -> (bool, String) {
    let s = verify_all_builtin_wcag();
    let ok = s.failures.is_empty();
    if !ok {
        for f in &s.failures {
            eprintln!("  {f}");
        }
    }
    (
        ok,
        format!(
            "{}x{}, theme {:.2}-{:.2}:1, swatch {:.2}-{:.2}:1, {} failures",
            s.themes_checked,
            s.swatches_checked,
            s.min_theme_ratio,
            s.max_theme_ratio,
            s.min_swatch_ratio,
            s.max_swatch_ratio,
            s.failures.len()
        ),
    )
}

fn check_hygiene(root: &Path) -> (bool, String) {
    match hygiene::run_repo_hygiene(root) {
        Ok(report) => {
            if !report.issues.is_empty() {
                for issue in &report.issues {
                    eprintln!("  {issue}");
                }
            }
            (
                report.issues.is_empty(),
                format!(
                    "{} files scanned, {} issues",
                    report.files_scanned,
                    report.issues.len()
                ),
            )
        }
        Err(err) => (false, err),
    }
}
