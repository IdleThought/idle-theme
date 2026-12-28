//! Regression tests for tab wrapping, roving keyboard navigation, slider fill, checkbox, and drawer focus.

use dioxus::prelude::*;
use idle_theme_dioxus::containers::next_enabled_tab_id;
use idle_theme_dioxus::controls_buttons::next_enabled_segment_value;
use idle_theme_dioxus::controls_inputs::slider_fill_pct;
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn tab_bar_wrap_applies_to_pill_and_not_rail() {
    fn app() -> Element {
        let items = vec![
            ItTabItem::new("general", "General"),
            ItTabItem::new("system", "System Tray"),
        ];
        rsx! {
            div {
                ItTabBar {
                    items: items.clone(),
                    active_id: "general",
                    variant: ItTabVariant::Pill,
                    wrap: true,
                }
                ItTabBar {
                    items: items,
                    active_id: "general",
                    variant: ItTabVariant::Rail,
                    wrap: true,
                }
            }
        }
    }

    let html = render_ssr(app);
    assert!(
        html.contains("class=\"it-tabs is-pill is-wrap\""),
        "pill tab bar must emit is-wrap: {html}"
    );
    assert!(
        html.contains("class=\"it-tabs is-rail\""),
        "rail tab bar must not emit is-wrap: {html}"
    );
    assert!(!html.contains("class=\"it-tabs is-rail is-wrap\""));
}

#[test]
fn next_enabled_tab_id_skips_disabled_wraps_and_respects_axis() {
    let items = vec![
        ItTabItem::new("a", "A"),
        ItTabItem::new("b", "B").disabled(true),
        ItTabItem::new("c", "C"),
        ItTabItem::new("d", "D").disabled(true),
    ];

    assert_eq!(
        next_enabled_tab_id(&items, "a", &Key::ArrowRight, false),
        Some("c".to_string())
    );
    assert_eq!(
        next_enabled_tab_id(&items, "c", &Key::ArrowRight, false),
        Some("a".to_string())
    );
    assert_eq!(
        next_enabled_tab_id(&items, "a", &Key::ArrowLeft, false),
        Some("c".to_string())
    );
    assert_eq!(
        next_enabled_tab_id(&items, "a", &Key::End, false),
        Some("c".to_string())
    );
    assert_eq!(
        next_enabled_tab_id(&items, "c", &Key::Home, false),
        Some("a".to_string())
    );
    assert_eq!(
        next_enabled_tab_id(&items, "a", &Key::ArrowDown, false),
        None
    );
    assert_eq!(
        next_enabled_tab_id(&items, "a", &Key::ArrowRight, true),
        None
    );
    assert_eq!(
        next_enabled_tab_id(&items, "a", &Key::ArrowDown, true),
        Some("c".to_string())
    );
    assert_eq!(
        next_enabled_tab_id(&items, "c", &Key::ArrowUp, true),
        Some("a".to_string())
    );
}

#[test]
fn segmented_roving_tabindex_and_keyboard_navigation() {
    let opts = vec![
        ItSegmentedOption::new("one", "One").disabled(true),
        ItSegmentedOption::new("two", "Two"),
        ItSegmentedOption::new("three", "Three"),
    ];

    assert_eq!(
        next_enabled_segment_value(&opts, "two", &Key::ArrowRight),
        Some("three".to_string())
    );
    assert_eq!(
        next_enabled_segment_value(&opts, "two", &Key::ArrowDown),
        Some("three".to_string())
    );
    assert_eq!(
        next_enabled_segment_value(&opts, "two", &Key::ArrowLeft),
        Some("three".to_string())
    );
    assert_eq!(
        next_enabled_segment_value(&opts, "three", &Key::ArrowUp),
        Some("two".to_string())
    );
    assert_eq!(
        next_enabled_segment_value(&opts, "three", &Key::Home),
        Some("two".to_string())
    );
    assert_eq!(
        next_enabled_segment_value(&opts, "two", &Key::End),
        Some("three".to_string())
    );

    fn app() -> Element {
        let opts = vec![
            ItSegmentedOption::new("one", "One").disabled(true),
            ItSegmentedOption::new("two", "Two"),
            ItSegmentedOption::new("three", "Three"),
        ];
        rsx! { ItSegmented { options: opts, value: "missing" } }
    }
    let html = render_ssr(app);
    assert_eq!(html.matches("tabindex=\"0\"").count(), 1);
    assert_eq!(html.matches("tabindex=\"-1\"").count(), 2);
}

#[test]
fn slider_emits_clamped_fill_percentage_variable() {
    assert_eq!(slider_fill_pct(100.0, 85.0, 135.0), "30");
    assert_eq!(slider_fill_pct(50.0, 85.0, 135.0), "0");
    assert_eq!(slider_fill_pct(200.0, 85.0, 135.0), "100");
    assert_eq!(slider_fill_pct(10.0, 10.0, 10.0), "0");
    assert_eq!(slider_fill_pct(f64::NAN, 0.0, 100.0), "0");

    fn app() -> Element {
        rsx! { ItSlider { min: 85.0, max: 135.0, value: 100.0, unit_label: "%" } }
    }
    let html = render_ssr(app);
    assert!(
        html.contains("style=\"--it-slider-pct: 30%;\""),
        "expected slider fill pct style: {html}"
    );
}

#[test]
fn checkbox_disabled_class_and_indeterminate_state() {
    fn app() -> Element {
        rsx! {
            div {
                ItCheckbox { label: "Disabled", disabled: true }
                ItCheckbox { label: "Mixed", indeterminate: true }
            }
        }
    }

    let html = render_ssr(app);
    assert!(
        html.contains("class=\"it-checkbox is-disabled\""),
        "disabled checkbox label missing is-disabled: {html}"
    );
    assert!(
        html.contains("aria-checked=\"mixed\""),
        "indeterminate checkbox missing aria-checked=mixed: {html}"
    );
}

#[test]
fn overlay_drawer_is_focusable_and_push_drawer_is_not() {
    fn app() -> Element {
        rsx! {
            div {
                ItDrawer { open: true, heading: "Overlay", mode: ItDrawerMode::Overlay, "Body" }
                ItDrawer { open: true, heading: "Push", mode: ItDrawerMode::Push, "Body" }
            }
        }
    }

    let html = render_ssr(app);
    assert!(
        html.contains(
            "class=\"it-drawer is-overlay\" role=\"dialog\" aria-label=\"Overlay\" aria-labelledby="
        ),
        "overlay drawer missing aria-labelledby: {html}"
    );
    assert!(
        html.contains("aria-modal=\"true\" tabindex=\"-1\""),
        "overlay drawer missing aria-modal and tabindex=-1: {html}"
    );
    assert!(
        html.matches("class=\"it-drawer is-overlay\"").count() == 1,
        "expected single overlay drawer: {html}"
    );
}
