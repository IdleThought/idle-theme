//! Headless `dioxus-ssr` and `idle-theme-check` contract tests for `ItSecretInput`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
use idle_theme_check::{LegacyStage, LintConfig, LintRuleId, RuleSeverityOverride, run_lint};
use idle_theme_core::{AppearanceMode, Density, ThemeConfig};
use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES};
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn temp_dir(label: &str) -> PathBuf {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "idle-theme-secret-input-{label}-{}-{n}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp audit dir");
    dir
}

fn strip_style_blocks(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<style") {
        out.push_str(&rest[..start]);
        let Some(end_rel) = rest[start..].find("</style>") else {
            return out;
        };
        rest = &rest[start + end_rel + "</style>".len()..];
    }
    out.push_str(rest);
    out
}

fn extract_open_tags<'a>(html: &'a str, tag: &str) -> Vec<&'a str> {
    let pattern = format!("<{tag}");
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(idx) = rest.find(&pattern) {
        let after_name = &rest[idx + pattern.len()..];
        let is_exact = after_name
            .as_bytes()
            .first()
            .is_some_and(|b| matches!(b, b' ' | b'>' | b'/' | b'\n' | b'\t'));
        let Some(end) = rest[idx..].find('>') else {
            break;
        };
        if is_exact {
            out.push(&rest[idx..=idx + end]);
        }
        rest = &rest[idx + end + 1..];
    }
    out
}

fn extract_attr_values<'a>(html: &'a str, attr: &str) -> Vec<&'a str> {
    let pattern = format!("{attr}=\"");
    let mut out = Vec::new();
    let mut rest = html;
    while let Some(idx) = rest.find(&pattern) {
        let prev = idx
            .checked_sub(1)
            .and_then(|p| rest.as_bytes().get(p))
            .copied();
        let valid_boundary = matches!(prev, None | Some(b' ' | b'\n' | b'\t' | b'<'));
        let after = &rest[idx + pattern.len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        if valid_boundary {
            out.push(&after[..end]);
        }
        rest = &after[end + 1..];
    }
    out
}

fn assert_icons_and_classes(label: &str, body: &str) {
    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    for val in extract_attr_values(body, "class") {
        for tok in val.split_whitespace() {
            if tok.starts_with("it-") {
                assert!(
                    defined.contains(tok),
                    "{label}: unregistered class '.{tok}'"
                );
                assert!(
                    BASE_BUNDLE_CSS.contains(&format!(".{tok}")),
                    "{label}: class '.{tok}' missing from BASE_BUNDLE_CSS"
                );
            }
        }
    }
    let svgs = extract_open_tags(body, "svg");
    assert!(!svgs.is_empty(), "{label}: expected canonical icon SVGs");
    for svg in svgs {
        assert!(
            svg.contains("class=\"it-icon\""),
            "{label}: <svg> missing class=\"it-icon\": {svg}"
        );
        assert!(
            svg.contains("data-it-icon=\""),
            "{label}: <svg> missing data-it-icon: {svg}"
        );
    }
}

fn run_strict_html_lint(label: &str, body: &str) {
    assert_icons_and_classes(label, body);
    let dir = temp_dir(label);
    let html_doc = format!("<!doctype html>\n<html><body>\n{body}\n</body></html>\n");
    fs::write(dir.join("specimen.html"), html_doc.as_bytes()).expect("write specimen html");

    let mut rules = BTreeMap::new();
    for rule in [
        LintRuleId::It018,
        LintRuleId::It019,
        LintRuleId::It020,
        LintRuleId::It021,
    ] {
        rules.insert(rule, RuleSeverityOverride::Error);
    }
    let cfg = LintConfig {
        legacy_stage: LegacyStage::Strict,
        scan_paths: vec![".".to_string()],
        allow_svg_files: vec!["*.html".to_string()],
        rules,
        ..LintConfig::default()
    };
    let report = run_lint(&dir, &cfg).expect("run strict HTML lint");
    let _ = fs::remove_dir_all(&dir);

    assert!(
        report.violations.is_empty(),
        "{label}: idle-theme-check reported violations:\n{}",
        report.format_text()
    );
    assert_eq!(report.error_count, 0, "{label}: expected 0 errors");
    assert_eq!(report.warning_count, 0, "{label}: expected 0 warnings");
}

#[test]
fn secret_input_defaults_masked_with_show_toggle_and_no_title() {
    fn app() -> Element {
        rsx! {
            ItSecretInput {
                id: "api-token",
                value: "sk-demo",
                placeholder: "Paste API token",
                aria_label: "API token",
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("class=\"it-secret-input\""));
    assert!(html.contains("data-it-revealed=\"false\""));
    assert!(!html.contains("data-it-configured="));
    assert!(html.contains("class=\"it-secret-input-actions\""));
    assert!(html.contains("type=\"password\""));
    assert!(html.contains("autocomplete=\"off\""));
    assert!(html.contains("spellcheck=\"false\""));
    assert!(html.contains("placeholder=\"Paste API token\""));
    assert!(html.contains("aria-label=\"Show secret\""));
    assert!(html.contains("aria-pressed=\"false\""));
    assert!(html.contains("data-it-icon=\"eye\""));
    assert!(!html.contains("aria-label=\"Clear secret\""));
    assert!(!html.contains(" title="));
    run_strict_html_lint("secret-default", &html);
}

#[test]
fn secret_input_revealed_state_switches_type_icon_and_aria() {
    fn app() -> Element {
        rsx! {
            ItSecretInput {
                id: "webhook-key",
                value: "whsec-demo",
                revealed: true,
                aria_label: "Webhook signing key",
                on_input: move |_| {},
                on_clear: move |_| {},
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("has-clear"));
    assert!(html.contains("data-it-revealed=\"true\""));
    assert!(html.contains("type=\"text\""));
    assert!(html.contains("aria-label=\"Hide secret\""));
    assert!(html.contains("aria-pressed=\"true\""));
    assert!(html.contains("data-it-icon=\"eye-off\""));
    assert!(html.contains("aria-label=\"Clear secret\""));
    assert!(html.contains("data-it-icon=\"close\""));
    run_strict_html_lint("secret-revealed", &html);
}

#[test]
fn secret_input_configured_mask_and_clear_visibility_rules() {
    fn app() -> Element {
        rsx! {
            div {
                ItSecretInput {
                    id: "cfg-clear",
                    value: "",
                    placeholder: "Fallback placeholder",
                    configured_mask: "Configured (****1234)",
                    aria_label: "Configured webhook",
                    on_clear: move |_| {},
                }
                ItSecretInput {
                    id: "cfg-disabled",
                    value: "",
                    configured_mask: "Configured (****5678)",
                    aria_label: "Disabled webhook",
                    disabled: true,
                    on_clear: move |_| {},
                }
                ItSecretInput {
                    id: "cfg-no-handler",
                    value: "entered-secret",
                    configured_mask: "Configured (****9012)",
                    aria_label: "Read-only clear webhook",
                }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("placeholder=\"Configured (****1234)\""));
    assert!(!html.contains("placeholder=\"Fallback placeholder\""));
    assert!(html.contains("is-configured"));
    assert!(html.contains("data-it-configured=\"true\""));
    assert!(html.contains("is-disabled"));
    assert_eq!(html.matches("aria-label=\"Clear secret\"").count(), 1);
    run_strict_html_lint("secret-configured", &html);
}

#[test]
fn secret_input_sm_reset_gen_error_and_field_context() {
    fn app() -> Element {
        rsx! {
            div {
                ItSecretInput {
                    id: "webhook-secret",
                    value: "",
                    size: ItButtonSize::Sm,
                    reset_gen: Some(7),
                    invalid: true,
                    error: "Invalid webhook URL",
                    aria_label: "Webhook secret",
                }
                ItField {
                    label: "Bot token",
                    hint: "Stored in OS keychain",
                    error: "Token is required",
                    required: true,
                    ItSecretInput { value: "" }
                }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("it-secret-input is-sm is-error"));
    assert!(html.contains("class=\"it-input is-sm is-error\""));
    assert!(html.contains("data-it-reset-gen=\"7\""));
    assert!(html.contains("aria-invalid=\"true\""));
    assert!(html.contains("aria-describedby=\"webhook-secret-error\""));
    assert!(html.contains(
        "<p id=\"webhook-secret-error\" class=\"it-input-error\">Invalid webhook URL</p>"
    ));
    assert!(html.contains("aria-required=\"true\""));
    assert!(html.contains("-hint "));
    assert!(html.contains("-error\""));
    run_strict_html_lint("secret-error-field", &html);
}

#[test]
fn secret_input_theme_provider_matrix_passes_strict_lint() {
    #[derive(Props, Clone, PartialEq)]
    struct MatrixProps {
        config: ThemeConfig,
    }

    #[component]
    fn MatrixHarness(props: MatrixProps) -> Element {
        rsx! {
            ItThemeProvider { config: props.config,
                ItSecretInput {
                    id: "matrix-secret",
                    value: "",
                    configured_mask: "Configured (****4321)",
                    aria_label: "Matrix secret",
                    on_clear: move |_| {},
                }
            }
        }
    }

    for (label, appearance, density) in [
        (
            "matrix-dark-comfort",
            AppearanceMode::Dark,
            Density::Comfortable,
        ),
        (
            "matrix-dark-compact",
            AppearanceMode::Dark,
            Density::Compact,
        ),
        (
            "matrix-light-comfort",
            AppearanceMode::Light,
            Density::Comfortable,
        ),
        (
            "matrix-light-compact",
            AppearanceMode::Light,
            Density::Compact,
        ),
    ] {
        let cfg = ThemeConfig {
            appearance,
            density,
            ..ThemeConfig::default()
        };
        let mut dom = VirtualDom::new_with_props(MatrixHarness, MatrixProps { config: cfg });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let body = strip_style_blocks(&html);
        assert!(!body.contains(" title="), "{label}: native title= found");
        run_strict_html_lint(label, &body);
    }
}
