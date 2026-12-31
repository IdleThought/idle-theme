//! Headless `dioxus-ssr` tests for `ItProgressBar` indeterminate mode, `ItStatusRow`,
//! and 5-step runtime installer banner + Settings readiness checklist composition.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use idle_theme_core::{AppearanceMode, Density, ThemeConfig};
use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES};
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn strip_style_blocks(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<style") {
        out.push_str(&rest[..start]);
        if let Some(end_rel) = rest[start..].find("</style>") {
            rest = &rest[start + end_rel + "</style>".len()..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn contains_hex_color(input: &str) -> bool {
    let bytes = input.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'#' {
            let hex_len = bytes[i + 1..]
                .iter()
                .take_while(|c| c.is_ascii_hexdigit())
                .count();
            if matches!(hex_len, 3 | 4 | 6 | 8) {
                return true;
            }
        }
    }
    false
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
        if let Some(end) = after.find('"') {
            if valid_boundary {
                out.push(&after[..end]);
            }
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    out
}

fn assert_html_contract(label: &str, html: &str) {
    let body = strip_style_blocks(html);
    assert!(!body.contains(" title="), "{label}: native title= found");
    assert!(!body.contains("<title"), "{label}: native <title> found");
    assert!(
        !contains_hex_color(&body),
        "{label}: raw #hex found outside <style>"
    );
    assert!(
        !body.contains("backdrop-filter"),
        "{label}: Plane 1 primitives must not emit backdrop-filter"
    );
    for style_val in extract_attr_values(&body, "style") {
        assert!(
            !style_val.to_ascii_lowercase().contains("px"),
            "{label}: inline px style found: {style_val}"
        );
    }
    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    for val in extract_attr_values(&body, "class") {
        for tok in val.split_whitespace() {
            if tok.starts_with("it-") {
                assert!(
                    defined.contains(tok),
                    "{label}: unregistered class '.{tok}'"
                );
                let sel = format!(".{tok}");
                assert!(
                    BASE_BUNDLE_CSS.contains(&sel),
                    "{label}: class '.{tok}' missing from BASE_BUNDLE_CSS"
                );
            }
        }
    }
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
        if let Some(end) = rest[idx..].find('>') {
            if is_exact {
                out.push(&rest[idx..=idx + end]);
            }
            rest = &rest[idx + end + 1..];
        } else {
            break;
        }
    }
    out
}

#[test]
fn progress_bar_determinate_clamping_info_tone_and_valuetext() {
    fn app() -> Element {
        rsx! {
            div {
                ItProgressBar { value_pct: -10.0, aria_label: "Under" }
                ItProgressBar { value_pct: 42.5, tone: ItTone::Info, aria_label: "Mid", aria_valuetext: "Step 2 of 5 (42.5%)" }
                ItProgressBar { value_pct: 140.0, size: ItProgressSize::Lg, aria_label: "Over" }
                ItProgressBar { value_pct: f64::NAN, aria_label: "NaN" }
            }
        }
    }
    let html = render_ssr(app);
    let body = strip_style_blocks(&html);
    assert_html_contract("progress-determinate", &html);
    let divs = extract_open_tags(&body, "div");
    let bars: Vec<&str> = divs
        .into_iter()
        .filter(|t| t.contains("role=\"progressbar\""))
        .collect();
    assert_eq!(bars.len(), 4);
    assert!(bars[0].contains("aria-valuenow=\"0\""));
    assert!(bars[0].contains("aria-valuetext=\"0%\""));
    assert!(bars[1].contains("aria-valuenow=\"42.5\""));
    assert!(bars[1].contains("aria-valuetext=\"Step 2 of 5 (42.5%)\""));
    assert!(body.contains("it-progress-fill is-info"));
    assert!(body.contains("style=\"width: 42.5%;\""));
    assert!(bars[2].contains("aria-valuenow=\"100\""));
    assert!(bars[2].contains("aria-valuetext=\"100%\""));
    assert!(bars[3].contains("aria-valuenow=\"0\""));
}

#[test]
fn progress_bar_indeterminate_omits_valuenow_and_inline_width() {
    fn app() -> Element {
        rsx! {
            div {
                ItProgressBar {
                    indeterminate: true,
                    size: ItProgressSize::Sm,
                    tone: ItTone::Info,
                    aria_label: "Checking environment",
                }
                ItProgressBar {
                    indeterminate: true,
                    value_pct: 55.0,
                    aria_label: "Downloading packages",
                    aria_valuetext: "Resolving wheel metadata",
                }
            }
        }
    }
    let html = render_ssr(app);
    let body = strip_style_blocks(&html);
    assert_html_contract("progress-indeterminate", &html);
    let bars: Vec<&str> = extract_open_tags(&body, "div")
        .into_iter()
        .filter(|t| t.contains("role=\"progressbar\""))
        .collect();
    assert_eq!(bars.len(), 2);

    assert!(bars[0].contains("it-progress is-sm is-indeterminate"));
    assert!(bars[0].contains("aria-valuemin=\"0\""));
    assert!(bars[0].contains("aria-valuemax=\"100\""));
    assert!(bars[0].contains("aria-label=\"Checking environment\""));
    assert!(!bars[0].contains("aria-valuenow"));
    assert!(!bars[0].contains("aria-valuetext"));

    assert!(bars[1].contains("it-progress is-md is-indeterminate"));
    assert!(!bars[1].contains("aria-valuenow"));
    assert!(bars[1].contains("aria-valuetext=\"Resolving wheel metadata\""));
    assert!(!body.contains("style=\"width:"));
    assert!(body.contains("it-progress-fill is-info"));
}

#[test]
fn status_row_covers_all_states_markers_progress_actions_and_live_discipline() {
    fn app() -> Element {
        rsx! {
            div {
                ItStatusRow {
                    label: "Step 1: Verify disk space",
                    state: ItStatusRowState::Pending,
                    detail: "Requires 4 GB free",
                    meta: "0 MB",
                }
                ItStatusRow {
                    label: "Step 2: Download runtime",
                    state: ItStatusRowState::Running,
                    status_label: "Installing",
                    detail: "Fetching archive",
                    meta: "142 / 220 MB",
                    progress_pct: 64.5,
                    progress_valuetext: "64.5% downloaded",
                    live: true,
                    compact: true,
                }
                ItStatusRow {
                    label: "Step 3: Checksum & unpack",
                    state: ItStatusRowState::Running,
                    icon: IconId::Download,
                    indeterminate: true,
                    show_badge: false,
                }
                ItStatusRow {
                    label: "Step 4: CUDA probe",
                    state: ItStatusRowState::Ready,
                    meta: "v12.4",
                }
                ItStatusRow {
                    label: "Step 5: Optional cache warm",
                    state: ItStatusRowState::Warn,
                    detail: "Slow mirror detected",
                }
                ItStatusRow {
                    label: "Step 6: Verify manifest",
                    state: ItStatusRowState::Error,
                    error: "SHA-256 mismatch on archive",
                    live: true,
                    actions: rsx! { ItButton { size: ItButtonSize::Sm, "Retry" } },
                }
                ItStatusRow {
                    label: "Step 7: Legacy shim",
                    state: ItStatusRowState::Skipped,
                }
            }
        }
    }

    let html = render_ssr(app);
    let body = strip_style_blocks(&html);
    assert_html_contract("status-row-all-states", &html);

    for marker in [
        "it-status-row is-pending",
        "it-status-row is-running is-compact",
        "it-status-row is-ready",
        "it-status-row is-warn",
        "it-status-row is-error",
        "it-status-row is-skipped",
        "Installing",
        "Ready",
        "Warning",
        "Error",
        "Skipped",
        "it-status-row-meta it-num",
        "142 / 220 MB",
        "aria-valuetext=\"64.5% downloaded\"",
        "data-it-icon=\"download\"",
        "it-spinner is-sm",
        "it-progress is-sm is-indeterminate",
        "it-status-row-error",
        "SHA-256 mismatch on archive",
        "Retry",
    ] {
        assert!(body.contains(marker), "missing marker: {marker}");
    }

    // aria-current="step" only on the two Running rows.
    assert_eq!(body.matches("aria-current=\"step\"").count(), 2);
    // Live error row uses role="alert" on error text and keeps badge non-live (no nested live region).
    assert_eq!(body.matches("role=\"alert\"").count(), 1);
    assert_eq!(body.matches("role=\"status\"").count(), 1);
}

#[test]
fn status_row_defaults_non_live_and_trims_blank_optional_fields() {
    fn app() -> Element {
        rsx! {
            ItStatusRow {
                label: "Runtime check",
                state: ItStatusRowState::Error,
                detail: "   ",
                meta: "",
                error: "Connection refused",
            }
        }
    }
    let html = render_ssr(app);
    let body = strip_style_blocks(&html);
    assert_html_contract("status-row-non-live", &html);
    assert!(!body.contains("role=\"alert\""));
    assert!(!body.contains("role=\"status\""));
    assert!(!body.contains("it-status-row-detail"));
    assert!(!body.contains("it-status-row-meta"));
    assert!(body.contains("it-status-row-error"));
    assert!(body.contains("Connection refused"));
}

#[test]
fn five_step_runtime_installer_composition_dark_and_light() {
    #[derive(Props, Clone, PartialEq)]
    struct InstallerHarnessProps {
        config: ThemeConfig,
    }

    #[component]
    fn InstallerHarness(props: InstallerHarnessProps) -> Element {
        rsx! {
            ItThemeProvider { config: props.config,
                ItBanner {
                    tone: ItAlertTone::Info,
                    heading: "Installing runtime (2/5)",
                    actions: rsx! {
                        ItButton { size: ItButtonSize::Sm, variant: ItButtonVariant::Ghost, "View details" }
                    },
                    on_dismiss: move |_| {},
                    p { "Setting up local inference environment in the background." }
                    ItProgressBar {
                        value_pct: 40.0,
                        size: ItProgressSize::Sm,
                        tone: ItTone::Info,
                        aria_label: "Runtime setup progress",
                        aria_valuetext: "Step 2 of 5 (40%)",
                    }
                }
                ItCard { heading: "Runtime Readiness",
                    ItStatusRow { label: "1. Environment check", state: ItStatusRowState::Ready, meta: "OK" }
                    ItStatusRow { label: "2. Download runtime", state: ItStatusRowState::Running, progress_pct: 40.0, meta: "88 MB" }
                    ItStatusRow { label: "3. Verify checksums", state: ItStatusRowState::Pending }
                    ItStatusRow { label: "4. Unpack dependencies", state: ItStatusRowState::Pending }
                    ItStatusRow { label: "5. Smoke test", state: ItStatusRowState::Pending }
                }
            }
        }
    }

    for (label, appearance, density) in [
        ("installer-dark", AppearanceMode::Dark, Density::Comfortable),
        (
            "installer-light-compact",
            AppearanceMode::Light,
            Density::Compact,
        ),
    ] {
        let cfg = ThemeConfig {
            appearance,
            density,
            ..ThemeConfig::default()
        };
        let mut dom =
            VirtualDom::new_with_props(InstallerHarness, InstallerHarnessProps { config: cfg });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let body = strip_style_blocks(&html);
        assert_html_contract(label, &html);
        assert!(body.contains("it-banner is-info"));
        assert!(body.contains("aria-label=\"Dismiss banner\""));
        assert!(body.contains("View details"));
        assert!(body.contains("it-status-row"));
        assert_eq!(body.matches("role=\"progressbar\"").count(), 2);
        assert!(body.contains("role=\"region\" aria-label=\"Installing runtime (2/5)\""));
    }
}
