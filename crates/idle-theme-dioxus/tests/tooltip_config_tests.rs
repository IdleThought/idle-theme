//! SSR and config tests for centralized `ItTooltipConfig` and universal component tooltips.

use std::collections::BTreeMap;

use dioxus::prelude::*;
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

#[test]
fn theme_provider_emits_tooltip_config_vars_in_style_tag() {
    fn app() -> Element {
        let cfg = ItTooltipConfig {
            enabled: true,
            show_delay_ms: 150,
            hide_delay_ms: 50,
            auto_hide_ms: Some(4000),
            max_width_px: 380,
            multiline_max_width_px: 520,
        };
        rsx! {
            ItThemeProvider { tooltip_config: cfg,
                ItButton { tooltip: "Save changes", "Save" }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("id=\"it-tooltip-vars\""));
    assert!(html.contains("--it-tooltip-max-w: 380px;"));
    assert!(html.contains("--it-tooltip-multiline-max-w: 520px;"));

    let body = strip_style_blocks(&html);
    assert!(!body.contains("px;"), "no inline px styles in body: {body}");
    assert!(body.contains("class=\"it-tooltip-wrap\""));
}

#[test]
fn disabled_tooltip_config_suppresses_inline_tooltip_render() {
    fn app() -> Element {
        let cfg = ItTooltipConfig {
            enabled: false,
            ..Default::default()
        };
        rsx! {
            ItThemeProvider { tooltip_config: cfg,
                ItTooltip { content: "Hidden", open: true,
                    ItButton { "Action" }
                }
            }
        }
    }

    let body = strip_style_blocks(&render_ssr(app));
    assert!(!body.contains("role=\"tooltip\""));
}

#[test]
fn icon_button_defaults_tooltip_to_aria_label_unless_disabled() {
    fn with_default() -> Element {
        rsx! {
            ItIconButton { icon: IconId::Settings, aria_label: "Open settings" }
        }
    }
    let html = render_ssr(with_default);
    assert!(html.contains("class=\"it-tooltip-wrap\""));

    fn suppressed() -> Element {
        rsx! {
            ItIconButton { icon: IconId::Settings, aria_label: "Open settings", show_tooltip: false }
        }
    }
    let html_off = render_ssr(suppressed);
    assert!(!html_off.contains("it-tooltip-wrap"));
}

#[test]
fn all_controls_wrap_in_tooltip_when_provided_and_skip_when_absent() {
    fn without_tips() -> Element {
        rsx! {
            div {
                ItButton { "Btn" }
                ItBadge { "Tag" }
                ItStatusDot { tone: ItTone::Safe }
                ItChip { label: "Chip" }
                ItAvatar { initials: "AB" }
                ItTile { "Tile" }
                ItSwitch { label: "Switch" }
                ItCheckbox { label: "Check" }
                ItSlider { value: 50.0 }
                ItLevelMeter { level: 0.4 }
                ItInlineConfirm { label: "Delete" }
                ItHotkeyInput { value: "Ctrl+K" }
                ItSegmented { options: vec![ItSegmentedOption::new("a", "A")], value: "a" }
                ItTabBar { items: vec![ItTabItem::new("t1", "Tab 1")], active_id: "t1" }
            }
        }
    }
    let plain = render_ssr(without_tips);
    let plain_count = plain.matches("it-tooltip-wrap").count();
    assert_eq!(
        plain_count, 1,
        "only ItHotkeyInput's internal clear ItIconButton should auto-wrap: {plain}"
    );

    fn with_tips() -> Element {
        let mut tips = BTreeMap::new();
        tips.insert("a".to_string(), "Option A tip".to_string());
        let mut tab_tips = BTreeMap::new();
        tab_tips.insert("t1".to_string(), "Tab 1 tip".to_string());
        rsx! {
            div {
                ItButton { tooltip: "Button tip", "Btn" }
                ItBadge { tooltip: "Badge tip", "Tag" }
                ItStatusDot { tone: ItTone::Safe, tooltip: "Online" }
                ItChip { label: "Chip", tooltip: "Chip tip" }
                ItAvatar { initials: "AB", tooltip: "Avatar tip" }
                ItTile { tooltip: "Tile tip", "Tile" }
                ItKpiTile { label: "CPU", value: "12%", tooltip: "CPU tip" }
                ItSwitch { label: "Switch", tooltip: "Switch tip" }
                ItCheckbox { label: "Check", tooltip: "Check tip" }
                ItSlider { value: 50.0, tooltip: "Slider tip" }
                ItLevelMeter { level: 0.4, tooltip: "Meter tip" }
                ItInlineConfirm { label: "Delete", tooltip: "Delete tip" }
                ItHotkeyInput { value: "Ctrl+K", tooltip: "Hotkey tip" }
                ItSegmented { options: vec![ItSegmentedOption::new("a", "A")], value: "a", tooltips: tips }
                ItTabBar { items: vec![ItTabItem::new("t1", "Tab 1")], active_id: "t1", tooltips: tab_tips }
            }
        }
    }
    let wrapped = render_ssr(with_tips);
    let count = wrapped.matches("it-tooltip-wrap").count();
    assert_eq!(
        count, 16,
        "expected 15 control wrappers + 1 ItHotkeyInput clear icon wrapper, got {count}"
    );
    assert!(wrapped.contains("it-tooltip-wrap is-block"));
}
