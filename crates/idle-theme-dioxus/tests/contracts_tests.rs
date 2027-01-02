//! Programmatic design-system contract checks over rendered SSR markup and crate sources.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use dioxus::prelude::*;
use idle_theme_core::{Density, HexColor, ThemeKind};
use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES};
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn showcase_primary() -> Element {
    let tabs = vec![
        ItTabItem {
            id: "one".to_string(),
            label: "One".to_string(),
            icon: Some(IconId::Home),
            count: Some(2),
            disabled: false,
        },
        ItTabItem {
            id: "two".to_string(),
            label: "Two".to_string(),
            icon: None,
            count: None,
            disabled: true,
        },
    ];
    let segs = vec![
        ItSegmentedOption {
            value: "a".to_string(),
            label: "A".to_string(),
            icon: Some(IconId::Moon),
            disabled: false,
        },
        ItSegmentedOption {
            value: "b".to_string(),
            label: "B".to_string(),
            icon: None,
            disabled: false,
        },
    ];
    let opts = vec![ItSelectOption {
        value: "v1".to_string(),
        label: "Value 1".to_string(),
        disabled: false,
    }];
    rsx! {
        ItPanel { heading: "Panel", description: "Desc",
            ItCard { heading: "Card", actions: rsx! { span { "A" } }, footer: rsx! { span { "F" } },
                ItKpiTile { label: "KPI", value: "99", delta: "+1", info_tip: "Tip" }
                ItDisclosure { summary: "Open", open: true, "Details" }
                ItTabBar { items: tabs, active_id: "one" }
                ItButtonGroup {
                    ItButton { variant: ItButtonVariant::Primary, loading: true, "Load" }
                    ItButton { variant: ItButtonVariant::Ghost, "Cancel" }
                }
                ItSegmented { options: segs, value: "a", full_width: true }
                ItSwitch { checked: true, label: "Switch", description: "Desc" }
                ItCheckbox { label: "Check", checked: true }
                ItRadioGroup {
                    ItRadioCard { selected: true, heading: "Opt", description: "Desc" }
                }
                ItSearchInput { value: "q", on_clear: move |_| {} }
                ItSecretInput {
                    value: "",
                    configured_mask: "Configured (****1234)",
                    aria_label: "Webhook token",
                    on_clear: move |_| {},
                }
                ItInput { value: "x", error: "Err" }
                ItTextarea { value: "y", error: "Err" }
                ItSelect { options: opts, value: "v1" }
                ItSlider { value: 25.0, detent_pct: 50.0, unit_label: "%" }
                ItLevelMeter { level: 0.6, threshold: 0.25, aria_label: "Signal level" }
                ItAvatar { initials: "IT", signal_active: true, aria_label: "Participant" }
                ItChip { label: "Voice", leading_icon: IconId::Mic, signal_active: true, interactive: true }
                ItHotkeyInput { value: "Ctrl+M", aria_label: "Mute shortcut" }
                ItSlideToConfirm { label: "Confirm", variant: ItSlideConfirmVariant::Danger }
                ItColorPicker { selected_swatch_id: "cyan-pulse", kind: ThemeKind::Dark, surface_bg: HexColor::from_hex_u32(0x141a24) }
            }
        }
    }
}

fn showcase_secondary() -> Element {
    let cols = vec![ItTableColumn {
        key: "k".to_string(),
        label: "Key".to_string(),
        sortable: true,
        numeric: true,
    }];
    let rows = vec![ItTableRow {
        id: "r1".to_string(),
        cells: vec!["42".to_string()],
        is_child: true,
        expandable: true,
        expanded: false,
    }];
    let kv = vec![ItKeyValueItem {
        key: "Mode".to_string(),
        value: "Headless".to_string(),
        numeric: false,
    }];
    let legend = vec![ItChartLegendItem {
        label: "Series".to_string(),
        series_slot: 2,
    }];
    let logs = vec![ItLogEntry {
        timestamp: "00:00:01".to_string(),
        severity: ItTone::Safe,
        source: "ui".to_string(),
        message: "Ready".to_string(),
    }];
    let p_segs = vec![ItProgressSegment {
        pct: 50.0,
        tone: ItTone::Safe,
    }];
    rsx! {
        ItSettingsShell { rail: rsx! { span { "Rail" } },
            ItDataTable { columns: cols, rows: rows, sticky_header: true }
            ItList { ItListRow { primary: "Item", secondary: "Sub", meta: rsx! { ItStatusDot { tone: ItTone::Safe, pulse: true } } } }
            ItProgressBar { value_pct: 40.0 }
            ItProgressBar { indeterminate: true, tone: ItTone::Info, aria_label: "Installing" }
            ItProgressBar { segments: p_segs }
            ItStatusRow {
                label: "Python runtime",
                state: ItStatusRowState::Running,
                detail: "Extracting archive",
                meta: "142 MB",
                progress_pct: 64.0,
            }
            ItStatusRow {
                label: "Model weights",
                state: ItStatusRowState::Error,
                error: "Checksum mismatch",
                actions: rsx! { ItButton { size: ItButtonSize::Sm, "Retry" } },
            }
            ItKeyValueStrip { items: kv }
            ItChartFrame { heading: "Chart", legend: legend, yaxis_label: "100", hover_readout: "50", div { "svg-area" } }
            ItMediaFrame { heading: "Media", status: rsx! { ItBadge { tone: ItTone::Safe, leading_dot: true, "ON" } }, actions: rsx! { span { "Act" } }, div { "vp" } }
            ItLogConsole { entries: logs, toolbar: rsx! { span { "TB" } } }
            ItEmptyState { heading: "Empty", description: "None", action: rsx! { ItButton { "Add" } } }
            ItErrorState { heading: "Err", description: "Bad", on_retry: move |_| {} }
            ItSpinner { size: ItSpinnerSize::Md }
            ItSkeleton { shape: ItSkeletonShape::Line, width_pct: 50.0 }
        }
    }
}

fn full_showcase() -> Element {
    rsx! {
        ItThemeProvider {
            legacy_aliases: false,
            ItDensityZone { density: Density::Compact,
                ItAppShell {
                    topbar: rsx! {
                        ItTopBar {
                            start: rsx! { span { "Start" } },
                            center: rsx! { span { "Center" } },
                            end: rsx! {
                                ItThemeToggle { size: ItButtonSize::Sm }
                                ItIconButton { icon: IconId::Settings, aria_label: "Settings", tooltip: "Prefs", tooltip_open: true }
                            },
                        }
                    },
                    strip: rsx! {
                        ItContextualStrip {
                            variant: ItStripVariant::Accent,
                            leading_icon: IconId::Zap,
                            actions: rsx! { ItButton { size: ItButtonSize::Sm, "Go" } },
                            "Strip"
                        }
                    },
                    sidebar: rsx! {
                        ItSidebar {
                            on_toggle_collapse: move |_| {},
                            footer: rsx! { span { "Foot" } },
                            ItNavGroup { label: "Nav", divider: true,
                                ItNavItem { label: "Home", icon: IconId::Home, active: true, badge: rsx! { ItBadge { "1" } } }
                            }
                        }
                    },
                    footer: rsx! { ItStatusFooter { start: rsx! { span { "OK" } } } },
                    ItSplitPane {
                        primary: showcase_primary(),
                        secondary: showcase_secondary(),
                    }
                    ItModal { open: true, heading: "Modal", on_close: move |_| {}, footer: rsx! { ItButton { "Close" } }, "Body" }
                    ItDrawer { open: true, heading: "Drawer", mode: ItDrawerMode::Overlay, on_close: move |_| {},
                        ItOverlayBounds {
                            ItInfoTip { content: "Help", open: true }
                            ItPopover { open: true, trigger: rsx! { ItButton { "Pop" } }, "Content" }
                        }
                    }
                    ItContextMenu {
                        open: true,
                        anchor_x_pct: 40.0,
                        anchor_y_pct: 40.0,
                        aria_label: "Participant actions",
                        on_close: move |_| {},
                        ItContextMenuSection { title: "Speaker", subtitle: "Connected" }
                        ItContextMenuSliderRow {
                            label: "User Volume",
                            value: 100.0,
                            range: ItSliderRange::percent_200(),
                            readout: "100%",
                        }
                        ItContextMenuDivider {}
                        ItContextMenuItem { label: "Mute", icon: IconId::VolumeMute, checked: Some(true) }
                        ItContextMenuItem { label: "Disabled", disabled: true }
                        ItContextMenuItem { label: "Disconnect", icon: IconId::PhoneOff, tone: ItTone::Danger }
                    }
                    ItBanner { tone: ItAlertTone::Info, heading: "Info", on_dismiss: move |_| {}, "Message" }
                    ItToastStack {
                        ItToast { tone: ItAlertTone::Safe, heading: "Toast", body: "Done", thumb: rsx! { span { "T" } }, actions: rsx! { ItButton { size: ItButtonSize::Sm, "View" } }, progress_pct: 80.0, on_dismiss: move |_| {} }
                    }
                }
            }
        }
    }
}

#[test]
fn single_tooltip_invariant() {
    let html = render_ssr(full_showcase);
    assert!(html.contains("class=\"it-tooltip\""));
    assert!(html.contains("class=\"it-tooltip-wrap\""));
    assert!(
        !has_native_title_attr(&html),
        "rendered HTML must not contain native title="
    );
    assert!(
        !html.contains("<title"),
        "rendered HTML must not contain <title> elements"
    );
}

#[test]
fn every_rendered_it_class_exists_in_idle_theme_css() {
    let html = render_ssr(full_showcase);
    let body = strip_style_blocks(&html);
    let classes = extract_rendered_it_classes(&body);
    assert!(
        classes.len() >= 75,
        "expected >= 75 distinct it-* classes in showcase, got {}",
        classes.len()
    );

    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    for cls in &classes {
        assert!(
            defined.contains(cls.as_str()),
            "rendered class '.{cls}' is missing from DEFINED_IT_CLASSES"
        );
        let selector = format!(".{cls}");
        assert!(
            BASE_BUNDLE_CSS.contains(&selector),
            "rendered class '.{cls}' is missing from BASE_BUNDLE_CSS"
        );
    }
}

#[test]
fn zero_raw_hex_external_urls_and_px_inline_styles() {
    let html = render_ssr(full_showcase);
    let lower = html.to_ascii_lowercase();
    assert!(!lower.contains("http://"), "rendered HTML contains http://");
    assert!(
        !lower.contains("https://"),
        "rendered HTML contains https://"
    );

    let body = strip_style_blocks(&html);
    assert!(
        !contains_hex_color(&body),
        "rendered component markup outside <style> contains raw #hex color literal"
    );

    for style_val in extract_attr_values(&body, "style") {
        assert!(
            !style_val.to_ascii_lowercase().contains("px"),
            "inline style attribute contains forbidden 'px': {style_val}"
        );
    }
}

#[test]
fn button_parity_and_icon_button_aria_contract() {
    let html = render_ssr(full_showcase);
    let body = strip_style_blocks(&html);
    let mut button_count = 0usize;
    let mut icon_btn_count = 0usize;

    for tag in extract_open_tags(&body, "button") {
        button_count += 1;
        let has_valid_type = tag.contains("type=\"button\"")
            || tag.contains("type=\"submit\"")
            || tag.contains("type=\"reset\"");
        assert!(has_valid_type, "button missing explicit type: {tag}");

        if tag.contains("it-icon-btn") {
            icon_btn_count += 1;
            let has_label = extract_attr_values(tag, "aria-label")
                .into_iter()
                .any(|v| !v.trim().is_empty());
            assert!(has_label, "icon button missing non-empty aria-label: {tag}");
        }
    }
    assert!(button_count > 10, "expected buttons in showcase");
    assert!(icon_btn_count >= 5, "expected icon buttons in showcase");
}

#[test]
fn theme_toggle_renders_canonical_icon_and_aria_for_dark_and_light() {
    assert_eq!(theme_toggle_icon(ThemeKind::Dark), IconId::Sun);
    assert_eq!(theme_toggle_icon(ThemeKind::Light), IconId::Moon);
    assert_eq!(theme_toggle_label(ThemeKind::Dark), "Switch to light theme");
    assert_eq!(theme_toggle_label(ThemeKind::Light), "Switch to dark theme");
    assert_eq!(toggled_theme_kind(ThemeKind::Dark), ThemeKind::Light);
    assert_eq!(toggled_theme_kind(ThemeKind::Light), ThemeKind::Dark);

    fn dark_ctx_app() -> Element {
        rsx! {
            ItThemeProvider {
                ItThemeToggle {}
            }
        }
    }
    let dark_html = render_ssr(dark_ctx_app);
    let dark_body = strip_style_blocks(&dark_html);
    assert!(dark_body.contains("class=\"it-icon-btn\""));
    assert!(dark_body.contains("class=\"it-tooltip-wrap\""));
    assert!(dark_body.contains("data-it-icon=\"sun\""));
    assert!(dark_body.contains("aria-label=\"Switch to light theme\""));
    assert!(!has_native_title_attr(&dark_html));
    assert!(!dark_body.contains(">Light<"));
    assert!(!dark_body.contains(">Dark<"));

    fn light_ctx_app() -> Element {
        let cfg = idle_theme_core::ThemeConfig {
            appearance: idle_theme_core::AppearanceMode::Light,
            ..Default::default()
        };
        rsx! {
            ItThemeProvider {
                config: cfg,
                ItThemeToggle { tooltip_open: true }
            }
        }
    }
    let light_html = render_ssr(light_ctx_app);
    let light_body = strip_style_blocks(&light_html);
    assert!(light_body.contains("data-it-icon=\"moon\""));
    assert!(light_body.contains("aria-label=\"Switch to dark theme\""));
    assert!(light_body.contains("class=\"it-tooltip\""));
    assert!(light_body.contains(">Switch to dark theme<"));
    assert!(!light_body.contains(">Light<"));
    assert!(!light_body.contains(">Dark<"));

    fn explicit_variants_app() -> Element {
        rsx! {
            ItThemeToggle {
                kind: ThemeKind::Light,
                variant: ItIconButtonVariant::Ghost,
                size: ItButtonSize::Sm,
                disabled: true,
                show_tooltip: false,
            }
        }
    }
    let var_html = render_ssr(explicit_variants_app);
    let var_body = strip_style_blocks(&var_html);
    assert!(var_body.contains("class=\"it-icon-btn is-ghost is-sm\""));
    assert!(var_body.contains("width=\"14\" height=\"14\""));
    assert!(var_body.contains("aria-disabled=\"true\""));
    assert!(var_body.contains("data-it-icon=\"moon\""));
    assert!(var_body.contains("aria-label=\"Switch to dark theme\""));
    assert!(!var_body.contains("it-tooltip-wrap"));
    assert!(!has_native_title_attr(&var_html));
}

#[test]
fn source_hygiene_checks() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let entries = fs::read_dir(&src_dir).expect("read src dir");
    let mut checked = 0usize;

    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let bytes = fs::read(&path).expect("read rs file");
        assert!(
            !bytes.starts_with(&[0xEF, 0xBB, 0xBF]),
            "{path:?} has UTF-8 BOM"
        );
        let text = std::str::from_utf8(&bytes).expect("valid UTF-8");
        assert!(!text.contains('\r'), "{path:?} contains CRLF");
        let line_count = text.lines().count();
        let cap = if path.file_name().and_then(|s| s.to_str()) == Some("lib.rs") {
            120
        } else {
            400
        };
        assert!(
            line_count <= cap,
            "{path:?} exceeds {cap}-line cap ({line_count} lines)"
        );
        assert!(
            !text.contains("dangerous_inner_html"),
            "{path:?} uses dangerous_inner_html"
        );
        assert!(!text.contains(".unwrap("), "{path:?} contains .unwrap(");
        assert!(!text.contains(".expect("), "{path:?} contains .expect(");
        assert!(!text.contains("panic!("), "{path:?} contains panic!(");
        assert!(
            !contains_hex_color(text),
            "{path:?} contains raw #hex color literal"
        );
        let lower = text.to_ascii_lowercase();
        assert!(!lower.contains("http://"), "{path:?} contains http://");
        assert!(!lower.contains("https://"), "{path:?} contains https://");
        checked += 1;
    }
    assert!(checked >= 14);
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

fn has_native_title_attr(html: &str) -> bool {
    let body = strip_style_blocks(html);
    for needle in [" title=", "\ntitle=", "\ttitle="] {
        if body.contains(needle) {
            return true;
        }
    }
    false
}

fn extract_rendered_it_classes(html: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for val in extract_attr_values(html, "class") {
        for tok in val.split_whitespace() {
            if tok.starts_with("it-") {
                out.insert(tok.to_string());
            }
        }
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
