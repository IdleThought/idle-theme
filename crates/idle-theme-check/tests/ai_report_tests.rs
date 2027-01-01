//! AI-agent JSON report schema v2 and CLI flag integration tests.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use idle_theme_check::{FixSafety, LintConfig, LintRuleId, run_lint};
use serde_json::Value;

fn temp_dir(label: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "idle-theme-ai-report-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_file(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(path, text.as_bytes()).expect("write fixture");
}

#[test]
fn report_json_schema_v2_and_text_surface_all_rule_tiers_consistently() {
    let dir = temp_dir("schema-v2");
    write_file(
        &dir,
        "styles.css",
        ".it-card[data-glass=\"liquid\"] {\n  color: #38bdf8;\n  padding-left: 12px;\n  background: var(--bg-surface);\n  backdrop-filter: blur(8px);\n}\n.it-btn:focus-visible { outline: none; }\n.it-btn:hover { box-shadow: inset 0 1px 0 var(--it-bg-surface); }\n.it-btn.btn { margin: 0; }\n.modal-scrim { display: flex; }\n",
    );
    write_file(
        &dir,
        "ui.rs",
        "pub fn view() {\n  let _x = Some(1).unwrap();\n  let _v = rsx! {\n    div { class: \"it-topbar\", onclick: move |_| {},\n      button { \"Raw\" }\n      select { option { \"A\" } }\n      svg { view_box: \"0 0 24 24\" }\n    }\n  };\n}\n",
    );

    let cfg =
        LintConfig::from_toml_str("schema_version = 1\nlegacy_stage = \"strict\"\n").expect("cfg");
    let report = run_lint(&dir, &cfg).expect("lint");
    let json_raw = report.to_json_pretty().expect("json");
    let text = report.format_text();
    let parsed: Value = serde_json::from_str(&json_raw).expect("valid json");

    assert_eq!(parsed["schema_version"], 2);
    assert!(parsed["counts_by_fix_safety"]["safe"].as_u64().unwrap_or(0) > 0);
    assert!(
        parsed["counts_by_fix_safety"]["unsafe"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );
    assert!(
        parsed["counts_by_fix_safety"]["manual"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );
    assert!(text.contains("By fix_safety:"));
    assert!(text.contains("= suggest:"));

    let violations = parsed["violations"].as_array().expect("violations array");
    assert!(!violations.is_empty());
    for v in violations {
        let rule = v["rule"].as_str().expect("rule");
        assert!(v["rule_slug"].as_str().is_some_and(|s| !s.is_empty()));
        assert!(v["severity"].as_str().is_some_and(|s| !s.is_empty()));
        assert!(v["file"].as_str().is_some_and(|s| !s.is_empty()));
        assert!(v["line"].as_u64().is_some_and(|n| n >= 1));
        assert!(v["col"].as_u64().is_some_and(|n| n >= 1));
        assert!(v["message"].as_str().is_some_and(|s| !s.is_empty()));
        assert!(v["rationale"].as_str().is_some_and(|s| !s.is_empty()));
        let safety = v["fix_safety"].as_str().expect("fix_safety");
        assert!(matches!(safety, "safe" | "unsafe" | "manual"));
        assert!(text.contains(&format!("[{rule}] ({safety})")));
    }

    let find_safety = |r: LintRuleId| {
        report
            .violations
            .iter()
            .find(|v| v.rule == r)
            .map(|v| v.fix_safety)
    };
    assert_eq!(find_safety(LintRuleId::It001), Some(FixSafety::Manual));
    assert_eq!(find_safety(LintRuleId::It002), Some(FixSafety::Unsafe));
    assert_eq!(find_safety(LintRuleId::It009), Some(FixSafety::Safe));
    assert_eq!(find_safety(LintRuleId::It011), Some(FixSafety::Manual));
    assert_eq!(find_safety(LintRuleId::It016), Some(FixSafety::Safe));
    assert_eq!(find_safety(LintRuleId::It018), Some(FixSafety::Safe));
    assert_eq!(find_safety(LintRuleId::It019), Some(FixSafety::Safe));
    assert_eq!(find_safety(LintRuleId::It020), Some(FixSafety::Manual));
    assert_eq!(find_safety(LintRuleId::It021), Some(FixSafety::Unsafe));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn cli_binary_supports_json_fix_dry_run_and_unsafe_fixes() {
    let dir = temp_dir("cli-flags");
    let css_path = dir.join("app.css");
    let original = ".it-card {\n  padding-left: 12px;\n  background: var(--bg-surface);\n}\n";
    fs::write(&css_path, original).expect("write css");
    let bin = env!("CARGO_BIN_EXE_idle-theme-check");

    // 1. --fix --dry-run --format json leaves disk untouched.
    let dry_out = Command::new(bin)
        .args([
            "check",
            "--root",
            dir.to_str().expect("utf8 path"),
            "--format",
            "json",
            "--fix",
            "--dry-run",
        ])
        .output()
        .expect("run cli dry-run");
    let dry_json: Value =
        serde_json::from_slice(&dry_out.stdout).expect("valid dry-run json output");
    assert_eq!(dry_json["schema_version"], 2);
    assert_eq!(dry_json["fix_summary"]["dry_run"], true);
    assert_eq!(dry_json["fix_summary"]["mode"], "safe_only");
    assert_eq!(fs::read_to_string(&css_path).expect("read"), original);

    // 2. --fix --unsafe-fixes --format json applies both safe and unsafe repairs.
    let fix_out = Command::new(bin)
        .args([
            "lint",
            "--root",
            dir.to_str().expect("utf8 path"),
            "--format",
            "json",
            "--fix",
            "--unsafe-fixes",
        ])
        .output()
        .expect("run cli unsafe fix");
    assert!(
        fix_out.status.success(),
        "expected exit 0 after full fix: {}",
        String::from_utf8_lossy(&fix_out.stdout)
    );
    let fix_json: Value = serde_json::from_slice(&fix_out.stdout).expect("valid fix json output");
    assert_eq!(fix_json["fix_summary"]["mode"], "safe_and_unsafe");
    assert_eq!(fix_json["error_count"], 0);
    assert_eq!(fix_json["warning_count"], 0);
    let updated = fs::read_to_string(&css_path).expect("read updated");
    assert!(
        updated.contains("padding-inline-start: var(--it-space-3);"),
        "{updated}"
    );
    assert!(
        updated.contains("background: var(--it-bg-surface);"),
        "{updated}"
    );

    let _ = fs::remove_dir_all(&dir);
}
