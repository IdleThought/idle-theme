//! Unit and regression tests for Tier 3 advisory rules `IT013`-`IT017`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use idle_theme_check::{LegacyStage, LintConfig, LintRuleId, Severity, render_ts_files, run_lint};

fn temp_dir(label: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "idle-theme-advisory-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_file(root: &Path, rel: &str, content: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dir");
    }
    fs::write(path, content.as_bytes()).expect("write fixture");
}

fn rule_hits(
    report: &idle_theme_check::LintReport,
    rule: LintRuleId,
) -> Vec<&idle_theme_check::Violation> {
    report
        .violations
        .iter()
        .filter(|v| v.rule == rule)
        .collect()
}

#[test]
fn it013_stacked_legacy_button_classes_positive_and_clean() {
    let dir = temp_dir("it013");
    write_file(
        &dir,
        "bad.rs",
        r#"
pub fn bad_btn() {
    let _ = rsx! {
        button { class: "it-btn btn btn-primary", "Trade" }
    };
}
"#,
    );
    write_file(
        &dir,
        "bad.html",
        "<!doctype html><html><body><button class=\"it-btn btn-secondary\">Save</button></body></html>\n",
    );
    write_file(
        &dir,
        "bad.ts",
        r#"
export function mk(): HTMLButtonElement {
  const b = document.createElement("button");
  b.className = "it-btn btn-danger";
  return b;
}
"#,
    );
    write_file(&dir, "bad.css", ".it-btn.btn { padding: 0; }\n");
    write_file(
        &dir,
        "good.rs",
        r#"
pub fn good_btn() {
    let _ = rsx! {
        ItButton { "Trade" }
        button { class: "it-btn is-primary", "Pure" }
        div { class: "btn-group", "Group" }
    };
}
"#,
    );
    write_file(&dir, "good.css", ".it-btn.is-primary { padding: 0; }\n");

    let report = run_lint(&dir, &LintConfig::default()).expect("lint");
    let hits = rule_hits(&report, LintRuleId::It013);
    assert_eq!(hits.len(), 4, "got:\n{}", report.format_text());
    assert!(hits.iter().all(|v| v.severity == Severity::Warning));
    assert!(hits.iter().all(|v| v.file.starts_with("bad")));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn it014_app_local_overlay_classes_and_internal_exemptions() {
    let dir = temp_dir("it014");
    write_file(
        &dir,
        "app.css",
        ".modal-scrim { display: flex; }\n.modal-backdrop { display: flex; }\n.info-tip-popover { display: block; }\n.slide-confirm-track { display: flex; }\n",
    );
    write_file(
        &dir,
        "page.html",
        "<!doctype html><html><head><style>.modal-backdrop { padding: 0; }</style></head><body></body></html>\n",
    );
    write_file(
        &dir,
        "canonical.css",
        ".it-modal-backdrop { display: flex; }\n.it-infotip-popover { display: block; }\n.it-slide-confirm { display: flex; }\n",
    );
    write_file(
        &dir,
        "crates/idle-theme-css/styles/dialogs.css",
        ".modal-scrim { display: flex; }\n",
    );

    let report = run_lint(&dir, &LintConfig::default()).expect("lint");
    let hits = rule_hits(&report, LintRuleId::It014);
    assert_eq!(hits.len(), 5, "got:\n{}", report.format_text());
    assert!(hits.iter().all(|v| v.severity == Severity::Warning));
    assert!(
        hits.iter()
            .all(|v| v.file == "app.css" || v.file == "page.html")
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn it015_unwrapped_select_positive_wrapped_and_exempt() {
    let dir = temp_dir("it015");
    write_file(
        &dir,
        "bad.rs",
        r#"
pub fn bad_sel() {
    let _ = rsx! {
        select { option { "A" } }
    };
}
"#,
    );
    write_file(
        &dir,
        "bad.html",
        "<!doctype html><html><body><select><option>A</option></select></body></html>\n",
    );
    write_file(
        &dir,
        "bad.ts",
        r#"
export function mk(): HTMLSelectElement {
  return document.createElement("select");
}
"#,
    );
    write_file(
        &dir,
        "good.rs",
        r#"
pub fn good_sel() {
    let _ = rsx! {
        ItSelect { options: vec![], value: "".to_string() }
        div { class: "it-select-wrap",
            select { option { "A" } }
        }
    };
}
"#,
    );
    write_file(
        &dir,
        "good.html",
        "<!doctype html><html><body><div class=\"it-select-wrap\"><select><option>A</option></select></div></body></html>\n",
    );
    write_file(
        &dir,
        "good.ts",
        r#"
export function mk(): HTMLDivElement {
  const wrap = document.createElement("div");
  wrap.className = "it-select-wrap";
  const sel = document.createElement("select");
  wrap.appendChild(sel);
  return wrap;
}
"#,
    );
    write_file(
        &dir,
        "crates/idle-theme-dioxus/src/controls_inputs.rs",
        "pub fn internal() { let _ = rsx! { select { option { \"A\" } } }; }\n",
    );

    let report = run_lint(&dir, &LintConfig::default()).expect("lint");
    let hits = rule_hits(&report, LintRuleId::It015);
    assert_eq!(hits.len(), 3, "got:\n{}", report.format_text());
    assert!(hits.iter().all(|v| v.severity == Severity::Warning));
    assert!(hits.iter().all(|v| v.file.starts_with("bad")));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn it016_legacy_data_theme_attrs_positive_and_clean() {
    let dir = temp_dir("it016");
    write_file(
        &dir,
        "bad.rs",
        r#"
pub fn bad_attrs() {
    let _ = rsx! {
        div { "data-glass": "liquid", "data-density": "compact" }
    };
}
"#,
    );
    write_file(
        &dir,
        "bad.css",
        "[data-glow=\"subtle\"] { padding: 0; }\n[data-corners=\"soft\"] { margin: 0; }\n",
    );
    write_file(
        &dir,
        "bad.ts",
        r#"
export function setLegacy(el: HTMLElement): void {
  el.setAttribute("data-glass", "crisp");
  el.dataset.density = "compact";
  el.dataset.glassMode = "ok";
}
"#,
    );
    write_file(
        &dir,
        "good.rs",
        r#"
pub fn good_attrs() {
    let _ = rsx! {
        div { "data-it-glass": "liquid", "data-it-glow": "off", "data-it-corners": "modern", "data-it-density": "compact" }
    };
}
"#,
    );
    write_file(
        &dir,
        "good.css",
        "[data-it-glass=\"liquid\"] { padding: 0; }\n[data-glass-custom=\"x\"] { margin: 0; }\n",
    );

    let report = run_lint(&dir, &LintConfig::default()).expect("lint");
    let hits = rule_hits(&report, LintRuleId::It016);
    assert_eq!(hits.len(), 6, "got:\n{}", report.format_text());
    assert!(hits.iter().all(|v| v.severity == Severity::Warning));
    assert!(hits.iter().all(|v| v.file.starts_with("bad")));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn it017_canonical_theme_toggle_repo_wide_detection_and_exempt_bridge() {
    let ts_files = render_ts_files(false);

    // 1. Consumer topbar without toggle (even with exempt theme/theme_apply.ts present) -> warns.
    let missing_dir = temp_dir("it017-missing");
    write_file(
        &missing_dir,
        "ui/src/theme/theme_apply.ts",
        ts_files.get("theme_apply.ts").expect("theme_apply.ts"),
    );
    write_file(
        &missing_dir,
        "ui/src/views/topbar.ts",
        "export function mountTopbar(): HTMLElement { const el = document.createElement(\"header\"); el.className = \"it-topbar\"; return el; }\n",
    );
    let r1 = run_lint(&missing_dir, &LintConfig::default()).expect("lint missing");
    assert_eq!(rule_hits(&r1, LintRuleId::It017).len(), 1);
    assert_eq!(
        rule_hits(&r1, LintRuleId::It017)[0].severity,
        Severity::Warning
    );
    let _ = fs::remove_dir_all(&missing_dir);

    // 2. Sibling consumer module uses ItThemeToggle -> passes.
    let present_dir = temp_dir("it017-present");
    write_file(
        &present_dir,
        "src/topbar.rs",
        "pub fn topbar() { let _ = rsx! { div { class: \"it-topbar\" } }; }\n",
    );
    write_file(
        &present_dir,
        "src/header_actions.rs",
        "pub fn actions() { let _ = rsx! { ItThemeToggle {} }; }\n",
    );
    let r2 = run_lint(&present_dir, &LintConfig::default()).expect("lint present");
    assert!(rule_hits(&r2, LintRuleId::It017).is_empty());
    let _ = fs::remove_dir_all(&present_dir);

    // 3. Backend-only crate without any topbar -> passes.
    let backend_dir = temp_dir("it017-backend");
    write_file(
        &backend_dir,
        "src/lib.rs",
        "pub fn add(a: i32, b: i32) -> i32 { a + b }\n",
    );
    let r3 = run_lint(&backend_dir, &LintConfig::default()).expect("lint backend");
    assert!(rule_hits(&r3, LintRuleId::It017).is_empty());
    let _ = fs::remove_dir_all(&backend_dir);
}

#[test]
fn rule_severity_overrides_and_targeted_inline_allow_comments() {
    let dir = temp_dir("overrides-and-allow");
    write_file(
        &dir,
        "allow_sample.rs",
        r#"
pub fn mixed() {
    let _ = rsx! {
        // idle-theme-allow: IT015 — custom domain dropdown
        select { "data-glass": "liquid", option { "A" } }
        select { option { "B" } } // idle-theme-allow: IT015 — inline
        // idle-theme-allow: IT01*
        select { option { "C" } }
        div { "// idle-theme-allow: IT015" }
        select { option { "D" } }
    };
}
"#,
    );
    write_file(
        &dir,
        "allow_css.css",
        "/* idle-theme-allow: IT014 -- legacy print overlay */\n.modal-scrim { display: flex; }\n.modal-backdrop { display: flex; }\n",
    );
    write_file(
        &dir,
        "allow.html",
        "<!doctype html><html><body>\n<!-- idle-theme-allow: IT015 -->\n<select><option>Ok</option></select>\n</body></html>\n",
    );

    let default_report = run_lint(&dir, &LintConfig::default()).expect("default lint");
    let it015 = rule_hits(&default_report, LintRuleId::It015);
    assert_eq!(
        it015.len(),
        2,
        "only C and D should trigger IT015:\n{}",
        default_report.format_text()
    );
    assert_eq!(
        rule_hits(&default_report, LintRuleId::It016).len(),
        1,
        "IT015 allow must NOT suppress IT016 on same line"
    );
    assert_eq!(rule_hits(&default_report, LintRuleId::It014).len(), 1);

    let err_cfg =
        LintConfig::from_toml_str("[rules]\nIT015 = \"error\"\nIT014 = \"off\"\n").expect("cfg");
    let err_report = run_lint(&dir, &err_cfg).expect("err lint");
    assert!(rule_hits(&err_report, LintRuleId::It014).is_empty());
    assert_eq!(rule_hits(&err_report, LintRuleId::It015).len(), 2);
    assert!(
        rule_hits(&err_report, LintRuleId::It015)
            .iter()
            .all(|v| v.severity == Severity::Error)
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn generated_ts_bridge_passes_strict_lint_with_zero_findings() {
    let ts_files = render_ts_files(false);
    let strict_dir = temp_dir("ts-bridge-strict");
    for name in [
        "tooltip.ts",
        "primitives.ts",
        "theme_apply.ts",
        "theme_types.ts",
    ] {
        let content = ts_files.get(name).expect("generated ts file");
        write_file(&strict_dir, name, content);
    }
    let cfg = LintConfig {
        legacy_stage: LegacyStage::Strict,
        scan_paths: vec![".".to_string()],
        ..LintConfig::default()
    };
    let report = run_lint(&strict_dir, &cfg).expect("strict lint ts bridge");
    let _ = fs::remove_dir_all(&strict_dir);

    assert_eq!(report.scanned_files, 4);
    assert!(
        report.violations.is_empty(),
        "unexpected violations:\n{}",
        report.format_text()
    );
    assert_eq!(report.error_count, 0);
    assert_eq!(report.warning_count, 0);

    // Also verify all 8 generated artifacts emit zero IT013-IT017 advisory findings.
    let all_dir = temp_dir("ts-bridge-all-advisory");
    for (name, content) in &ts_files {
        write_file(&all_dir, name, content);
    }
    let all_report = run_lint(&all_dir, &cfg).expect("advisory lint all ts bridge files");
    let _ = fs::remove_dir_all(&all_dir);
    let adv_hits: Vec<_> = all_report
        .violations
        .iter()
        .filter(|v| {
            matches!(
                v.rule,
                LintRuleId::It013
                    | LintRuleId::It014
                    | LintRuleId::It015
                    | LintRuleId::It016
                    | LintRuleId::It017
            )
        })
        .collect();
    assert!(
        adv_hits.is_empty(),
        "unexpected advisory hits: {adv_hits:?}"
    );
}
