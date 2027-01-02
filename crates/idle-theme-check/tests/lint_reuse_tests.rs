//! Integration tests for reuse-first advisory rule `IT023`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use idle_theme_check::{LintConfig, LintRuleId, RuleSeverityOverride, Severity, run_lint};

fn temp_fixture(label: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "idle-theme-it023-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp fixture dir");
    dir
}

fn write_file(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create fixture parent");
    }
    fs::write(path, body).expect("write fixture file");
}

fn it023_hits(dir: &Path, cfg: &LintConfig) -> Vec<(String, Severity, String)> {
    let report = run_lint(dir, cfg).expect("run lint");
    report
        .violations
        .into_iter()
        .filter(|v| v.rule == LintRuleId::It023)
        .map(|v| (v.file, v.severity, v.message))
        .collect()
}

fn default_cfg() -> LintConfig {
    LintConfig {
        scan_paths: vec![".".to_string()],
        ..LintConfig::default()
    }
}

#[test]
fn it023_flags_duplicate_css_classes_as_warn_by_default() {
    let dir = temp_fixture("css-pos");
    write_file(
        &dir,
        "styles/app.css",
        ".custom-modal { display: flex; }\n\
         .tab-bar { gap: var(--it-sp-2); }\n\
         .empty-state { padding: var(--it-sp-4); }\n\
         .kpi-card { border-radius: var(--it-radius-md); }\n",
    );

    let hits = it023_hits(&dir, &default_cfg());
    let _ = fs::remove_dir_all(&dir);

    assert_eq!(hits.len(), 4, "expected 4 IT023 CSS hits, got: {hits:?}");
    assert!(hits.iter().all(|(_, sev, _)| *sev == Severity::Warning));
    for needle in [".custom-modal", ".tab-bar", ".empty-state", ".kpi-card"] {
        assert!(
            hits.iter().any(|(_, _, msg)| msg.contains(needle)),
            "missing hit for {needle}: {hits:?}"
        );
    }
}

#[test]
fn it023_flags_raw_rsx_html_and_ts_patterns() {
    let dir = temp_fixture("multi-lang-pos");
    write_file(
        &dir,
        "src/view.rs",
        "use dioxus::prelude::*;\n\
         fn view() -> Element {\n\
             rsx! {\n\
                 details { summary { \"Open\" } }\n\
                 dialog { \"Hi\" }\n\
                 progress { value: \"10\", max: \"100\" }\n\
                 div { role: \"tablist\", \"Tabs\" }\n\
                 button { role: \"switch\", \"Toggle\" }\n\
                 input { r#type: \"range\" }\n\
             }\n\
         }\n",
    );
    write_file(
        &dir,
        "public/index.html",
        "<!doctype html><html><body>\n\
         <dialog>Hello</dialog>\n\
         <div role=\"tablist\">Tabs</div>\n\
         </body></html>\n",
    );
    write_file(
        &dir,
        "src/widget.ts",
        "export function make() {\n\
           const d = document.createElement(\"dialog\");\n\
           d.setAttribute(\"role\", \"switch\");\n\
           return d;\n\
         }\n",
    );

    let hits = it023_hits(&dir, &default_cfg());
    let _ = fs::remove_dir_all(&dir);

    let rs_hits = hits
        .iter()
        .filter(|(f, _, _)| f.ends_with("view.rs"))
        .count();
    let html_hits = hits
        .iter()
        .filter(|(f, _, _)| f.ends_with("index.html"))
        .count();
    let ts_hits = hits
        .iter()
        .filter(|(f, _, _)| f.ends_with("widget.ts"))
        .count();

    assert_eq!(rs_hits, 6, "expected 6 RSX IT023 hits: {hits:?}");
    assert_eq!(html_hits, 2, "expected 2 HTML IT023 hits: {hits:?}");
    assert_eq!(ts_hits, 2, "expected 2 TS IT023 hits: {hits:?}");
}

#[test]
fn it023_allows_canonical_classes_and_internal_exempt_paths() {
    let dir = temp_fixture("clean-exempt");
    write_file(
        &dir,
        "src/canonical.rs",
        "use dioxus::prelude::*;\n\
         fn view() -> Element {\n\
             rsx! {\n\
                 details { class: \"it-disclosure\", summary { \"Open\" } }\n\
                 dialog { class: \"it-modal\", \"Hi\" }\n\
                 progress { class: \"it-progress\", value: \"10\", max: \"100\" }\n\
                 div { class: \"it-tabs\", role: \"tablist\", \"Tabs\" }\n\
                 button { class: \"it-switch\", role: \"switch\", \"Toggle\" }\n\
                 input { class: \"it-slider\", r#type: \"range\" }\n\
             }\n\
         }\n",
    );
    write_file(
        &dir,
        "crates/idle-theme-dioxus/src/internal.rs",
        "fn view() { rsx! { dialog { \"Internal\" } } }\n",
    );
    write_file(
        &dir,
        "crates/idle-theme-css/styles/internal.css",
        ".custom-modal { display: block; }\n",
    );
    write_file(
        &dir,
        "ts/generated.ts",
        "// @generated by idle-theme-check export-ts\nexport const d = document.createElement(\"dialog\");\n",
    );

    let hits = it023_hits(&dir, &default_cfg());
    let _ = fs::remove_dir_all(&dir);
    assert!(hits.is_empty(), "expected zero IT023 hits, got: {hits:?}");
}

#[test]
fn it023_supports_allow_comment_and_rule_severity_overrides() {
    let dir = temp_fixture("overrides");
    write_file(
        &dir,
        "styles/app.css",
        "/* idle-theme-allow: IT023 */\n\
         .custom-modal { display: flex; }\n\
         .kpi-card { display: grid; }\n",
    );

    let warn_hits = it023_hits(&dir, &default_cfg());
    assert_eq!(
        warn_hits.len(),
        1,
        "allow comment should suppress one hit: {warn_hits:?}"
    );
    assert_eq!(warn_hits[0].1, Severity::Warning);
    assert!(warn_hits[0].2.contains(".kpi-card"));

    let mut err_overrides = BTreeMap::new();
    err_overrides.insert(LintRuleId::It023, RuleSeverityOverride::Error);
    let err_cfg = LintConfig {
        rules: err_overrides,
        ..default_cfg()
    };
    let err_hits = it023_hits(&dir, &err_cfg);
    assert_eq!(err_hits.len(), 1);
    assert_eq!(err_hits[0].1, Severity::Error);

    let mut off_overrides = BTreeMap::new();
    off_overrides.insert(LintRuleId::It023, RuleSeverityOverride::Off);
    let off_cfg = LintConfig {
        rules: off_overrides,
        ..default_cfg()
    };
    let off_hits = it023_hits(&dir, &off_cfg);
    let _ = fs::remove_dir_all(&dir);
    assert!(off_hits.is_empty(), "off override should silence IT023");
}
