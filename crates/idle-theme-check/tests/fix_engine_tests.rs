//! Auto-repair engine tests covering safe `--fix`, gated `--unsafe-fixes`, dry-run, and idempotency.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use idle_theme_check::{FixMode, FixOptions, LintConfig, LintRuleId, run_lint_with_fixes};

fn temp_dir(label: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "idle-theme-fix-test-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write_bytes(root: &Path, rel: &str, bytes: &[u8]) -> PathBuf {
    let p = root.join(rel);
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(&p, bytes).expect("write file");
    p
}

fn write_text(root: &Path, rel: &str, text: &str) -> PathBuf {
    write_bytes(root, rel, text.as_bytes())
}

#[test]
fn safe_fix_repairs_it009_it011_it016_it018_it019_and_is_idempotent() {
    let dir = temp_dir("safe-all");
    let css_path = write_bytes(
        &dir,
        "panel.css",
        b"\xEF\xBB\xBF.it-card[data-glass=\"liquid\"] {\r\n  background: var(--bg-surface);\r\n  border-color: var(--border-default);\r\n  padding-left: var(--it-space-2);\r\n  text-align: right;\r\n}\r\n.it-btn:focus-visible {\r\n  outline: none;\r\n}\r\n.it-input:focus {\r\n  outline-width: 0;\r\n}\r\n[dir=\"rtl\"] .it-card {\r\n  padding-left: var(--it-space-2);\r\n}\r\n.it-card {\r\n  --bg-surface: var(--it-bg-surface);\r\n}\r\n.suppressed {\r\n  /* idle-theme-allow: IT019 */\r\n  margin-left: var(--it-space-1);\r\n}\r\n",
    );
    let html_path = write_text(
        &dir,
        "index.html",
        "<!doctype html><html><body>\n<div data-density=\"compact\" style=\"color: var(--text-primary);\">Hi</div>\n<style>.it-card { padding-right: var(--it-space-1); }</style>\n</body></html>\n",
    );
    let rs_path = write_text(
        &dir,
        "view.rs",
        "pub fn view() {\n  let _s = \"color: var(--text-muted)\";\n  let _v = rsx! {\n    div { style: \"color: var(--text-muted); background: var(--bg-elevated);\", \"data-glow\": \"subtle\", data_corners: \"soft\", \"ok\" }\n  };\n}\n#[cfg(test)]\nmod tests {\n  const _X: &str = \"var(--bg-surface)\";\n}\n",
    );
    let ts_path = write_text(
        &dir,
        "theme.ts",
        "export function patch(el: HTMLElement): void {\n  el.setAttribute(\"data-glass\", \"crisp\");\n  el.dataset.density = \"compact\";\n  el.dataset.glassMode = \"keep\";\n  el.style.color = \"var(--text-primary)\";\n  const _tpl = `<div data-corners=\"sharp\">x</div>`;\n}\n",
    );

    let cfg = LintConfig::from_toml_str(
        "schema_version = 1\nlegacy_stage = \"strict\"\n[rules]\nIT016 = \"error\"\nIT018 = \"error\"\nIT019 = \"error\"\n",
    )
    .expect("cfg");

    let safe_opts = FixOptions::from_flags(true, false, false);
    assert_eq!(safe_opts.mode, FixMode::SafeOnly);
    let report = run_lint_with_fixes(&dir, &cfg, safe_opts).expect("safe fix run");
    let fx = report.fix_summary.as_ref().expect("fix summary");
    assert_eq!(fx.unsafe_fixes_count, 0);
    assert!(fx.safe_fixes_count > 0);
    assert_eq!(fx.files_changed, 4);

    let css_bytes = fs::read(&css_path).expect("read css");
    assert!(!css_bytes.starts_with(&[0xEF, 0xBB, 0xBF]));
    assert!(!css_bytes.contains(&b'\r'));
    let css = String::from_utf8(css_bytes).expect("utf8 css");
    assert!(css.contains("[data-it-glass=\"liquid\"]"), "{css}");
    assert!(css.contains("background: var(--it-bg-surface);"), "{css}");
    assert!(
        css.contains("border-color: var(--it-border-default);"),
        "{css}"
    );
    assert!(
        css.contains("padding-inline-start: var(--it-space-2);"),
        "{css}"
    );
    assert!(css.contains("text-align: end;"), "{css}");
    assert!(css.contains("outline: 2px solid transparent;"), "{css}");
    assert!(!css.contains("outline: none;"), "{css}");
    assert!(!css.contains("outline-width: 0;"), "{css}");
    assert!(
        css.contains("[dir=\"rtl\"] .it-card {\n  padding-left: var(--it-space-2);\n}"),
        "rtl selector must remain untouched:\n{css}"
    );
    assert!(
        css.contains("--bg-surface: var(--it-bg-surface);"),
        "legacy definition stays manual:\n{css}"
    );
    assert!(
        css.contains("margin-left: var(--it-space-1);"),
        "suppressed line stays untouched:\n{css}"
    );

    let html = fs::read_to_string(&html_path).expect("read html");
    assert!(html.contains("data-it-density=\"compact\""), "{html}");
    assert!(html.contains("var(--it-text-primary)"), "{html}");
    assert!(
        html.contains("padding-inline-end: var(--it-space-1);"),
        "{html}"
    );

    let rs = fs::read_to_string(&rs_path).expect("read rs");
    assert!(
        rs.contains("let _s = \"color: var(--text-muted)\";"),
        "non-RSX string literal stays untouched:\n{rs}"
    );
    assert!(
        rs.contains("style: \"color: var(--it-text-muted); background: var(--it-bg-elevated);\""),
        "{rs}"
    );
    assert!(rs.contains("\"data-it-glow\": \"subtle\""), "{rs}");
    assert!(rs.contains("data_it_corners: \"soft\""), "{rs}");
    assert!(
        rs.contains("const _X: &str = \"var(--bg-surface)\";"),
        "cfg(test) must stay untouched:\n{rs}"
    );

    let ts = fs::read_to_string(&ts_path).expect("read ts");
    assert!(
        ts.contains("setAttribute(\"data-it-glass\", \"crisp\")"),
        "{ts}"
    );
    assert!(ts.contains("el.dataset.itDensity = \"compact\";"), "{ts}");
    assert!(ts.contains("el.dataset.glassMode = \"keep\";"), "{ts}");
    assert!(ts.contains("var(--it-text-primary)"), "{ts}");
    assert!(ts.contains("data-it-corners=\"sharp\""), "{ts}");

    // Second run must be a complete no-op (idempotency).
    let second = run_lint_with_fixes(&dir, &cfg, safe_opts).expect("second safe fix");
    let fx2 = second.fix_summary.as_ref().expect("second summary");
    assert_eq!(fx2.files_changed, 0, "second run changed files: {fx2:?}");
    assert_eq!(fx2.fixes_count, 0, "second run applied fixes: {fx2:?}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn unsafe_fixes_are_gated_and_repair_it002_and_it021_idempotently() {
    let dir = temp_dir("unsafe-gated");
    let css_path = write_text(
        &dir,
        "layout.css",
        ".it-card[data-glass=\"crisp\"]:hover {\n  padding-left: 12px;\n  padding: 0 8px 1px 16px;\n  border-radius: 6px;\n  font-size: 13px;\n  margin-top: 96px;\n  z-index: 999;\n  box-shadow: inset 0 1px 0 var(--it-bg-surface);\n}\n.it-btn.is-active, .it-btn.is-selected {\n  box-shadow: inset 0 1px 0 var(--it-bg-surface);\n}\n.it-btn:hover::after {\n  box-shadow: inset 0 1px 0 var(--it-bg-surface);\n}\n",
    );
    let cfg = LintConfig::from_toml_str(
        "schema_version = 1\n[rules]\nIT016 = \"warn\"\nIT019 = \"warn\"\nIT021 = \"warn\"\n",
    )
    .expect("cfg");

    // Default --fix must NOT touch IT002 or IT021.
    let safe_report = run_lint_with_fixes(&dir, &cfg, FixOptions::from_flags(true, false, false))
        .expect("safe run");
    let after_safe = fs::read_to_string(&css_path).expect("read after safe");
    assert!(
        after_safe.contains("padding-inline-start: 12px;"),
        "{after_safe}"
    );
    assert!(
        after_safe.contains("data-it-glass=\"crisp\""),
        "{after_safe}"
    );
    assert!(after_safe.contains("z-index: 999;"), "{after_safe}");
    assert!(!after_safe.contains(":not(:focus-visible)"), "{after_safe}");
    assert_eq!(
        safe_report
            .fix_summary
            .as_ref()
            .expect("fx")
            .unsafe_fixes_count,
        0
    );

    // Gated --unsafe-fixes repairs IT002 (within buckets) and IT021 (non-pseudo selectors).
    let unsafe_opts = FixOptions::from_flags(true, true, false);
    let unsafe_report = run_lint_with_fixes(&dir, &cfg, unsafe_opts).expect("unsafe run");
    let fx = unsafe_report.fix_summary.as_ref().expect("unsafe fx");
    assert!(fx.unsafe_fixes_count > 0);
    assert!(fx.counts_by_rule.contains_key("IT002"));
    assert!(fx.counts_by_rule.contains_key("IT021"));

    let after_unsafe = fs::read_to_string(&css_path).expect("read after unsafe");
    assert!(
        after_unsafe.contains(".it-card[data-it-glass=\"crisp\"]:hover:not(:focus-visible)"),
        "{after_unsafe}"
    );
    assert!(
        after_unsafe.contains("padding-inline-start: var(--it-space-3);"),
        "{after_unsafe}"
    );
    assert!(
        after_unsafe.contains("padding: 0 var(--it-space-2) 1px var(--it-space-4);"),
        "{after_unsafe}"
    );
    assert!(
        after_unsafe.contains("border-radius: var(--it-radius-sm);"),
        "{after_unsafe}"
    );
    assert!(
        after_unsafe.contains("font-size: var(--it-text-sm);"),
        "{after_unsafe}"
    );
    assert!(
        after_unsafe.contains("margin-top: 96px;"),
        "large layout offset (>48px) must stay untouched:\n{after_unsafe}"
    );
    assert!(
        after_unsafe.contains("z-index: var(--it-z-shutdown);"),
        "{after_unsafe}"
    );
    assert!(
        after_unsafe.contains(
            ".it-btn.is-active:not(:focus-visible), .it-btn.is-selected:not(:focus-visible)"
        ),
        "{after_unsafe}"
    );
    assert!(
        after_unsafe.contains(".it-btn:hover::after"),
        "pseudo-element selector must stay untouched:\n{after_unsafe}"
    );

    // Idempotency on second --unsafe-fixes run.
    let second = run_lint_with_fixes(&dir, &cfg, unsafe_opts).expect("second unsafe run");
    let fx2 = second.fix_summary.as_ref().expect("second fx");
    assert_eq!(fx2.files_changed, 0, "{fx2:?}");
    assert_eq!(fx2.fixes_count, 0, "{fx2:?}");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dry_run_leaves_disk_untouched_and_noop_safety_preserves_clean_files() {
    let dir = temp_dir("dry-run-noop");
    let raw =
        ".it-card {\n  padding-left: var(--it-space-2);\n  background: var(--bg-surface);\n}\n";
    let dirty_path = write_text(&dir, "dirty.css", raw);
    let clean_raw = ".it-card {\n  padding-inline-start: var(--it-space-2);\n  background: var(--it-bg-surface);\n}\n";
    let clean_path = write_text(&dir, "clean.css", clean_raw);
    let off_raw = ".it-card {\n  margin-left: var(--it-space-1);\n}\n";
    let off_path = write_text(&dir, "off.css", off_raw);
    let rust_raw = "pub fn bad() { let _x = Some(1).unwrap(); }\n";
    let rust_path = write_text(&dir, "unsafe_manual.rs", rust_raw);

    let cfg =
        LintConfig::from_toml_str("schema_version = 1\n[rules]\nIT019 = \"warn\"\n").expect("cfg");
    let dry = run_lint_with_fixes(&dir, &cfg, FixOptions::from_flags(true, false, true))
        .expect("dry run");
    let fx = dry.fix_summary.as_ref().expect("fx");
    assert!(fx.dry_run);
    assert_eq!(fx.files_changed, 2);
    assert_eq!(fs::read_to_string(&dirty_path).expect("dirty"), raw);
    assert_eq!(fs::read_to_string(&clean_path).expect("clean"), clean_raw);
    assert_eq!(fs::read_to_string(&off_path).expect("off"), off_raw);
    assert_eq!(fs::read_to_string(&rust_path).expect("rust"), rust_raw);

    // Confirm rust manual IT011 (.unwrap()) is NOT modified by --fix.
    let applied =
        run_lint_with_fixes(&dir, &cfg, FixOptions::from_flags(true, true, false)).expect("apply");
    assert_eq!(fs::read_to_string(&rust_path).expect("rust"), rust_raw);
    assert!(
        applied
            .violations
            .iter()
            .any(|v| v.rule == LintRuleId::It011 && v.file == "unsafe_manual.rs")
    );

    // Rule disabled via [rules] = "off" leaves file untouched.
    let off_dir = temp_dir("rule-off");
    let off_file = write_text(&off_dir, "keep.css", off_raw);
    let off_cfg =
        LintConfig::from_toml_str("schema_version = 1\n[rules]\nIT019 = \"off\"\n").expect("cfg");
    let off_report = run_lint_with_fixes(
        &off_dir,
        &off_cfg,
        FixOptions::from_flags(true, true, false),
    )
    .expect("off run");
    assert_eq!(
        off_report.fix_summary.as_ref().expect("fx").files_changed,
        0
    );
    assert_eq!(fs::read_to_string(&off_file).expect("keep"), off_raw);

    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&off_dir);
}

#[test]
fn bare_cr_encoding_fix_re_lints_line_numbers_accurately() {
    let dir = temp_dir("bare-cr");
    let path = write_bytes(
        &dir,
        "cr.css",
        b".it-card {\r  padding-left: var(--it-space-1);\r}\r.it-btn:focus-visible {\r  outline: none;\r}\r",
    );
    let cfg = LintConfig::from_toml_str("schema_version = 1\n").expect("cfg");
    let report = run_lint_with_fixes(&dir, &cfg, FixOptions::from_flags(true, false, false))
        .expect("fix bare cr");
    assert_eq!(report.error_count, 0, "{}", report.format_text());
    let text = fs::read_to_string(&path).expect("read");
    assert!(!text.contains('\r'));
    assert!(
        text.contains("padding-inline-start: var(--it-space-1);"),
        "{text}"
    );
    assert!(text.contains("outline: 2px solid transparent;"), "{text}");
    let _ = fs::remove_dir_all(&dir);
}
