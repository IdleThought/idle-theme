//! Positive and negative fixture tests covering IT001-IT012 across all 4 consuming app patterns.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use idle_theme_check::{
    CheckError, FALLBACK_CONFIG_FILE, LegacyStage, LintConfig, LintRuleId, PRIMARY_CONFIG_FILE,
    Severity, discover_config_path, run_lint,
};

fn fixtures_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from("../.."))
}

fn temp_dir(label: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "idle-theme-check-test-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp fixture dir");
    dir
}

fn write_file(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dir");
    }
    fs::write(path, bytes).expect("write fixture file");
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
fn config_discovery_and_legacy_stage_aliases() {
    let dir = temp_dir("cfg-discovery");
    assert_eq!(discover_config_path(&dir), None);

    write_file(
        &dir,
        FALLBACK_CONFIG_FILE,
        b"schema_version = 1\nlegacy_stage = \"a\"\n",
    );
    let fb = discover_config_path(&dir).expect("fallback config found");
    assert!(fb.ends_with(FALLBACK_CONFIG_FILE));
    let cfg_a = LintConfig::load_for_root(&dir, None).expect("load fallback");
    assert_eq!(cfg_a.legacy_stage, LegacyStage::Compat);

    write_file(
        &dir,
        PRIMARY_CONFIG_FILE,
        b"schema_version = 1\nlegacy_stage = \"b\"\n",
    );
    let pri = discover_config_path(&dir).expect("primary config preferred");
    assert!(pri.ends_with(PRIMARY_CONFIG_FILE));
    let cfg_b = LintConfig::load_for_root(&dir, None).expect("load primary");
    assert_eq!(cfg_b.legacy_stage, LegacyStage::Strict);

    let compat = LintConfig::from_toml_str("legacy_stage = \"compat\"").expect("compat");
    assert_eq!(compat.legacy_stage, LegacyStage::Compat);
    let strict = LintConfig::from_toml_str("legacy_stage = \"strict\"").expect("strict");
    assert_eq!(strict.legacy_stage, LegacyStage::Strict);
    assert!(LintConfig::from_toml_str("schema_version = 99").is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn idle_market_fixtures_cover_series_chart_exemption_blur_and_button_parity() {
    let cfg = LintConfig::from_toml_str(
        r#"
schema_version = 1
app_id = "idle-market"
scan_paths = ["idle_market"]
allow_var_prefixes = ["--series-"]
"#,
    )
    .expect("config");

    let report = run_lint(&fixtures_root(), &cfg).expect("lint");
    assert_eq!(rule_hits(&report, LintRuleId::It007).len(), 1);
    assert_eq!(rule_hits(&report, LintRuleId::It008).len(), 1);
    assert_eq!(rule_hits(&report, LintRuleId::It003).len(), 1);
    let it006 = rule_hits(&report, LintRuleId::It006);
    assert_eq!(it006.len(), 3, "expected 3 IT006 hits, got {it006:?}");
    assert!(
        it006.iter().any(|v| v.message.contains("aria-label")),
        "expected missing aria-label on .it-icon-btn"
    );
    assert!(
        report
            .violations
            .iter()
            .all(|v| !v.message.contains("--series-price")),
        "--series-price should be allowlisted"
    );
}

#[test]
fn idle_resource_fixtures_cover_raw_color_legacy_stages_and_rust_safety() {
    let compat_cfg = LintConfig::from_toml_str(
        r#"
schema_version = 1
app_id = "idle-resource"
legacy_stage = "a"
scan_paths = ["idle_resource"]
"#,
    )
    .expect("compat config");

    let compat = run_lint(&fixtures_root(), &compat_cfg).expect("lint compat");
    assert_eq!(rule_hits(&compat, LintRuleId::It001).len(), 1);
    assert_eq!(rule_hits(&compat, LintRuleId::It007).len(), 1);
    let it009_compat = rule_hits(&compat, LintRuleId::It009);
    assert_eq!(it009_compat.len(), 1);
    assert_eq!(it009_compat[0].severity, Severity::Warning);

    // Production unsafe + unwrap + expect + panic! = 4; #[cfg(test)] hits ignored.
    let it011 = rule_hits(&compat, LintRuleId::It011);
    assert_eq!(it011.len(), 4, "expected 4 IT011 hits, got {it011:?}");

    let strict_cfg = LintConfig::from_toml_str(
        r#"
schema_version = 1
app_id = "idle-resource"
legacy_stage = "b"
scan_paths = ["idle_resource"]
"#,
    )
    .expect("strict config");
    let strict = run_lint(&fixtures_root(), &strict_cfg).expect("lint strict");
    let it009_strict = rule_hits(&strict, LintRuleId::It009);
    assert_eq!(it009_strict.len(), 1);
    assert_eq!(it009_strict[0].severity, Severity::Error);
}

#[test]
fn idle_sync_fixtures_cover_layout_vars_dims_emoji_title_and_create_element() {
    let cfg = LintConfig::from_toml_str(
        r#"
schema_version = 1
app_id = "idle-sync"
scan_paths = ["idle_sync"]
allow_domain_files = ["idle_sync/domain_layout.css"]
allow_layout_files = ["idle_sync/domain_layout.css"]
allow_var_prefixes = ["--is-"]
"#,
    )
    .expect("config");

    let report = run_lint(&fixtures_root(), &cfg).expect("lint");
    assert!(
        report
            .violations
            .iter()
            .all(|v| !v.file.ends_with("domain_layout.css")),
        "domain_layout.css should be clean: {:?}",
        report.violations
    );
    assert_eq!(rule_hits(&report, LintRuleId::It002).len(), 3);
    assert_eq!(rule_hits(&report, LintRuleId::It004).len(), 1);
    assert_eq!(rule_hits(&report, LintRuleId::It005).len(), 1);
    assert_eq!(rule_hits(&report, LintRuleId::It006).len(), 1);
}

#[test]
fn idle_sim_craft_fixtures_cover_status_cliff_coep_and_native_title() {
    let cfg = LintConfig::from_toml_str(
        r#"
schema_version = 1
app_id = "idle-sim-craft"
scan_paths = ["idle_sim_craft"]
allow_domain_files = ["idle_sim_craft/domain_nikke.css"]
"#,
    )
    .expect("config");

    // Without allow_vars = ["--status-cliff"], domain_nikke.css is allow_domain_files (local def ok),
    // while normal.css MUST reject var(--status-cliff) with IT007.
    let report = run_lint(&fixtures_root(), &cfg).expect("lint");
    assert!(
        report
            .violations
            .iter()
            .all(|v| !v.file.ends_with("domain_nikke.css")),
        "domain_nikke.css should be clean: {:?}",
        report.violations
    );
    let it007 = rule_hits(&report, LintRuleId::It007);
    assert_eq!(it007.len(), 1);
    assert!(it007[0].file.ends_with("normal.css"));
    assert_eq!(rule_hits(&report, LintRuleId::It010).len(), 2);
    assert_eq!(rule_hits(&report, LintRuleId::It005).len(), 2);
    assert_eq!(rule_hits(&report, LintRuleId::It003).len(), 1);
}

#[test]
fn dynamic_hygiene_path_leak_patch_override_line_caps_and_rule_overrides() {
    let dir = temp_dir("hygiene");
    write_file(&dir, "bom_crlf.css", b"\xEF\xBB\xBF.it-card {\r\n}\r\n");

    let mut big_rs = String::new();
    for i in 0..405 {
        big_rs.push_str(&format!("pub const N_{i}: usize = {i};\n"));
    }
    write_file(&dir, "oversized.rs", big_rs.as_bytes());

    let leak_win = format!(
        "pub const LEAK: &str = \"{}:\\\\Users\\\\example\\\\f.rs\";\n",
        "C"
    );
    let leak_unix = format!(
        "pub const UNIX_LEAK: &str = \"/{}/example/project\";\n",
        "home"
    );
    write_file(
        &dir,
        "leaks.rs",
        format!("{leak_win}{leak_unix}").as_bytes(),
    );

    write_file(
        &dir,
        ".cargo/config.toml",
        b"[patch.\"https://github.com/IdleThought/idle-theme.git\"]\nidle-theme-core = { path = \"../idle-theme/crates/idle-theme-core\" }\n",
    );

    let cfg = LintConfig::from_toml_str(
        r#"
schema_version = 1
[rules]
IT012 = "warn"
"#,
    )
    .expect("config");

    let report = run_lint(&dir, &cfg).expect("lint");
    assert_eq!(rule_hits(&report, LintRuleId::It010).len(), 2);
    assert!(
        rule_hits(&report, LintRuleId::It011).len() >= 3,
        "expected BOM + CRLF + local [patch], got {:?}",
        rule_hits(&report, LintRuleId::It011)
    );
    let it012 = rule_hits(&report, LintRuleId::It012);
    assert_eq!(it012.len(), 1);
    assert_eq!(it012[0].severity, Severity::Warning);

    // Disable IT012 via rule override and confirm it disappears.
    let off_cfg = LintConfig::from_toml_str("[rules]\nIT012 = \"off\"\n").expect("off config");
    let off_report = run_lint(&dir, &off_cfg).expect("lint off");
    assert!(rule_hits(&off_report, LintRuleId::It012).is_empty());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn allow_long_files_exempts_exact_paths_and_rejects_wildcards() {
    let dir = temp_dir("allow-long");
    let mut big_rs = String::new();
    for i in 0..405 {
        big_rs.push_str(&format!("pub const LINE_{i}: usize = {i};\n"));
    }
    write_file(&dir, "crates/app/src/legacy_screen.rs", big_rs.as_bytes());
    write_file(&dir, "crates/app/src/other_screen.rs", big_rs.as_bytes());

    let cfg = LintConfig::from_toml_str(
        r#"
schema_version = 1
allow_long_files = ["crates/app/src/legacy_screen.rs"]
"#,
    )
    .expect("exact allow_long_files config should parse");

    let report = run_lint(&dir, &cfg).expect("lint with exact allowlist");
    let it012 = rule_hits(&report, LintRuleId::It012);
    assert_eq!(
        it012.len(),
        1,
        "expected only other_screen.rs IT012, got {it012:?}"
    );
    assert_eq!(it012[0].file, "crates/app/src/other_screen.rs");
    assert_eq!(it012[0].severity, Severity::Error);

    let invalid_entries = [
        "crates/**/*.rs",
        "crates/app/src/screen_?.rs",
        "crates/app/src/screen_[12].rs",
        "crates/app/src/{a,b}.rs",
        "",
        "crates/app/src/",
        "/crates/app/src/a.rs",
        "../outside.rs",
    ];
    for bad in invalid_entries {
        let toml_cfg = format!("schema_version = 1\nallow_long_files = [\"{bad}\"]\n");
        let err = LintConfig::from_toml_str(&toml_cfg)
            .expect_err(&format!("expected allow_long_files to reject '{bad}'"));
        assert!(
            matches!(err, CheckError::InvalidConfig { .. }),
            "expected InvalidConfig for '{bad}', got {err:?}"
        );
    }

    let programmatic = LintConfig {
        allow_long_files: vec!["crates/**/*.rs".to_string()],
        ..LintConfig::default()
    };
    assert!(matches!(
        run_lint(&dir, &programmatic),
        Err(CheckError::InvalidConfig { .. })
    ));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn enum_variant_match_and_if_let_rsx_branches_catch_it005_it006_and_it003() {
    let dir = temp_dir("enum-variant-rsx");
    write_file(
        &dir,
        "rivals.rs",
        br#"
pub enum RivalTab {
    Overview,
    Compare(u32),
    Edit { name: &'static str },
    Filtered(usize),
}

pub enum RivalState {
    Editing(u32),
    Deleting { id: u32 },
}

pub fn render_rivals(active_tab: RivalTab, state: RivalState, button: Option<&str>, title: RivalTab) {
    let _view = rsx! {
        div { class: "it-card",
            match active_tab {
                RivalTab::Overview => rsx! {
                    button { title: "Native tooltip", "Inspect" }
                },
                RivalTab::Compare(id) => rsx! {
                    svg { view_box: "0 0 24 24" }
                },
                RivalTab::Edit { name } => rsx! {
                    button { "Save {name}" }
                },
                RivalTab::Filtered(n) if n > 0 => rsx! {
                    button { class: "it-btn", "Valid" }
                },
                _ => rsx! {},
            }
            if let RivalState::Editing(id) = state {
                button { title: "Edit tip", "Edit {id}" }
            }
            if let RivalState::Deleting { id } = state {
                button { "Delete {id}" }
            }
            if let Some(x) = button {
                span { "{x}" }
            }
            match title {
                RivalTab::Overview => rsx! { span { "ok" } },
                _ => rsx! { span { "ok" } },
            }
        }
    };
}
"#,
    );

    let cfg = LintConfig::from_toml_str("schema_version = 1\n").expect("config");
    let report = run_lint(&dir, &cfg).expect("lint");
    assert_eq!(
        rule_hits(&report, LintRuleId::It006).len(),
        4,
        "expected 4 IT006 hits, got:\n{}",
        report.format_text()
    );
    assert_eq!(
        rule_hits(&report, LintRuleId::It005).len(),
        2,
        "expected 2 IT005 hits, got:\n{}",
        report.format_text()
    );
    assert_eq!(
        rule_hits(&report, LintRuleId::It003).len(),
        1,
        "expected 1 IT003 hit, got:\n{}",
        report.format_text()
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn it006_flags_text_only_theme_toggle_buttons_without_false_positives() {
    let dir = temp_dir("theme-toggle-it006");
    write_file(
        &dir,
        "bad_toggles.rs",
        br#"
pub fn bad_views(dark: bool, kind: ThemeKind) {
    let lbl = if dark { "Light".to_string() } else { "Dark".to_string() };
    let _v = rsx! {
        div { class: "it-topbar",
            ItButton { "Light" }
            ItButton { if dark { "Light" } else { "Dark" } }
            ItButton { "{lbl}" }
            ItButton { {lbl} }
            ItButton {
                match kind {
                    ThemeKind::Dark => "Light",
                    ThemeKind::Light => "Dark",
                }
            }
            button { r#type: "button", class: "it-btn is-sm", span { "Light Mode" } }
            button { r#type: "button", class: "it-btn", "Toggle Dark / Light Theme" }
        }
    };
}
"#,
    );
    write_file(
        &dir,
        "bad.html",
        br#"<!doctype html><html><body><button class="it-btn">Light</button></body></html>"#,
    );
    write_file(
        &dir,
        "bad.ts",
        br#"
export function makeToggle(isDark: boolean): HTMLButtonElement {
  const btn = document.createElement("button");
  btn.className = "it-btn";
  btn.textContent = isDark ? "Light" : "Dark";
  return btn;
}
"#,
    );
    write_file(
        &dir,
        "good.rs",
        br#"
pub fn good_views(count: usize) {
    let _v = rsx! {
        div { class: "it-topbar",
            ItThemeToggle { on_toggle: move |_| {} }
            ItButton { "Pause" }
            ItButton { "Highlight" }
            ItButton { "Light {count}" }
            ItButton { span { "Light" } span { "Preset" } }
            button { r#type: "button", class: "it-segmented-btn", "Light" }
        }
    };
}
"#,
    );
    write_file(
        &dir,
        "good.html",
        br#"<!doctype html><html><body><button class="it-segmented-btn">Light</button></body></html>"#,
    );
    let ts_files = idle_theme_check::render_ts_files(false);
    let theme_apply = ts_files.get("theme_apply.ts").expect("theme_apply.ts");
    write_file(&dir, "theme_apply.ts", theme_apply.as_bytes());

    let cfg = LintConfig::from_toml_str("schema_version = 1\n").expect("config");
    let report = run_lint(&dir, &cfg).expect("lint");
    let it006 = rule_hits(&report, LintRuleId::It006);
    assert_eq!(
        it006.len(),
        9,
        "expected 9 IT006 toggle hits (7 rs + 1 html + 1 ts), got:\n{}",
        report.format_text()
    );
    assert!(
        it006
            .iter()
            .all(|v| v.message.contains("icon-only guideline")),
        "expected icon-only theme toggle messages, got: {it006:?}"
    );
    assert!(
        report.violations.iter().all(|v| v.file.starts_with("bad")),
        "unexpected violations on good files or theme_apply.ts:\n{}",
        report.format_text()
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn workspace_self_lint_passes_with_zero_errors_and_zero_warnings() {
    let root = workspace_root();
    let cfg = LintConfig::load_for_root(&root, None).expect("load root .idle-theme-check.toml");
    assert!(
        cfg.allow_long_files.is_empty(),
        "root .idle-theme-check.toml must keep allow_long_files empty"
    );
    let report = run_lint(&root, &cfg).expect("self-lint workspace");
    assert_eq!(
        report.error_count,
        0,
        "unexpected errors:\n{}",
        report.format_text()
    );
    assert_eq!(
        report.warning_count,
        0,
        "unexpected warnings:\n{}",
        report.format_text()
    );
    assert!(report.scanned_files > 40);
}
