//! Tests for permanent Google M3 / WCAG 2.2 / APG / Apple HIG lint rules (`IT018`–`IT021`).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use idle_theme_check::{LintConfig, LintRuleId, Severity, run_lint};

fn temp_dir(label: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "idle-theme-std-lint-{label}-{}-{n}",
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

#[test]
fn detects_it018_it019_it020_it021_and_honors_allow_comments() {
    let dir = temp_dir("rules");
    write_file(
        &dir,
        "bad.css",
        ".it-btn:focus-visible { outline: none; }\n\
         .it-card { padding-left: var(--it-space-2); text-align: left; }\n\
         .it-btn.is-active { box-shadow: inset 0 1px 0 var(--it-bg-surface); }\n\
         [dir=\"rtl\"] .it-card { padding-left: var(--it-space-2); }\n\
         .it-btn.is-selected:not(:focus-visible) { box-shadow: none; }\n",
    );
    write_file(
        &dir,
        "bad.rs",
        "pub fn view() {\n\
           let _v = rsx! {\n\
             div { onclick: move |_| {}, \"Click\" }\n\
             span { aria_disabled: \"true\", \"No\" }\n\
             button { class: \"it-btn\", tabindex: \"2\", \"Jump\" }\n\
             button { class: \"it-btn\", \"OK\" }\n\
           };\n\
         }\n",
    );
    write_file(
        &dir,
        "suppressed.css",
        ".it-card { /* idle-theme-allow: IT019 */ margin-left: var(--it-space-1); }\n",
    );

    let cfg = LintConfig::from_toml_str("schema_version = 1\n").expect("cfg");
    let report = run_lint(&dir, &cfg).expect("lint");
    let _ = fs::remove_dir_all(&dir);

    let count = |r: LintRuleId| report.violations.iter().filter(|v| v.rule == r).count();
    assert_eq!(count(LintRuleId::It018), 1, "{}", report.format_text());
    assert_eq!(count(LintRuleId::It019), 2, "{}", report.format_text());
    assert_eq!(count(LintRuleId::It020), 3, "{}", report.format_text());
    assert_eq!(count(LintRuleId::It021), 1, "{}", report.format_text());
    assert_eq!(report.error_count, 0, "{}", report.format_text());
    assert_eq!(report.warning_count, 7, "{}", report.format_text());
    assert!(
        report
            .violations
            .iter()
            .all(|v| v.severity == Severity::Warning),
        "default IT018-IT021 severity must be warning: {}",
        report.format_text()
    );
}

#[test]
fn error_override_upgrades_standards_rules_to_errors() {
    let dir = temp_dir("error-override");
    write_file(
        &dir,
        "bad.css",
        ".it-btn:focus-visible { outline: none; }\n\
         .it-card { padding-left: var(--it-space-2); text-align: left; }\n\
         .it-btn.is-active { box-shadow: inset 0 1px 0 var(--it-bg-surface); }\n",
    );
    write_file(
        &dir,
        "bad.rs",
        "pub fn view() {\n\
           let _v = rsx! {\n\
             div { onclick: move |_| {}, \"Click\" }\n\
             span { aria_disabled: \"true\", \"No\" }\n\
             button { class: \"it-btn\", tabindex: \"2\", \"Jump\" }\n\
           };\n\
         }\n",
    );
    let cfg = LintConfig::from_toml_str(
        "schema_version = 1\n[rules]\nIT018 = \"error\"\nIT019 = \"error\"\nIT020 = \"error\"\nIT021 = \"error\"\n",
    )
    .expect("cfg");
    let report = run_lint(&dir, &cfg).expect("lint");
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(report.error_count, 7, "{}", report.format_text());
    assert_eq!(report.warning_count, 0, "{}", report.format_text());
    assert!(
        report
            .violations
            .iter()
            .all(|v| v.severity == Severity::Error),
        "override must promote IT018-IT021 to error: {}",
        report.format_text()
    );
}

#[test]
fn off_override_disables_standards_rules() {
    let dir = temp_dir("override");
    write_file(
        &dir,
        "bad.css",
        ".it-btn:focus-visible { outline: none; }\n",
    );
    let cfg =
        LintConfig::from_toml_str("schema_version = 1\n[rules]\nIT018 = \"off\"\n").expect("cfg");
    let report = run_lint(&dir, &cfg).expect("lint");
    let _ = fs::remove_dir_all(&dir);
    assert!(report.violations.is_empty(), "{}", report.format_text());
}
