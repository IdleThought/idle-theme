//! Unit and headless `dioxus-ssr` tests for `ItContextMenu` and compound row primitives.

use dioxus::prelude::*;
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn compute_context_menu_position_flips_and_clamps_in_percentages() {
    let normal = compute_context_menu_position(25.0, 30.0, (200.0, 180.0), (1000.0, 800.0));
    assert_eq!(normal, Some((25.0, 30.0)));

    // Right edge: 92% = 920px; 920 + 200 > 992, flips left to 720px = 72%.
    let right_flip = compute_context_menu_position(92.0, 20.0, (200.0, 160.0), (1000.0, 800.0));
    assert_eq!(right_flip, Some((72.0, 20.0)));

    // Bottom edge: 90% = 720px; 720 + 200 > 792, flips up to 520px = 65%.
    let bottom_flip = compute_context_menu_position(20.0, 90.0, (200.0, 200.0), (1000.0, 800.0));
    assert_eq!(bottom_flip, Some((20.0, 65.0)));

    // Bottom-right corner flips both axes cleanly.
    let corner = compute_context_menu_position(98.0, 96.0, (220.0, 240.0), (1000.0, 800.0));
    assert_eq!(corner, Some((76.0, 66.0)));

    // Tiny viewport uses adaptive margin (0px when menu exceeds viewport) to minimize clipping.
    let tiny = compute_context_menu_position(50.0, 50.0, (300.0, 300.0), (200.0, 200.0));
    assert_eq!(tiny, Some((0.0, 0.0)));

    // Invalid viewport returns None.
    assert!(compute_context_menu_position(50.0, 50.0, (200.0, 200.0), (0.0, 600.0)).is_none());
    assert!(compute_context_menu_position(50.0, 50.0, (200.0, 200.0), (f64::NAN, 600.0)).is_none());
}

#[test]
fn slider_range_percent_200_computes_unity_detent() {
    let range = ItSliderRange::percent_200();
    assert_eq!(range.min, 0.0);
    assert_eq!(range.max, 200.0);
    assert_eq!(range.step, 5.0);
    assert_eq!(range.detent, Some(100.0));
    assert_eq!(range.detent_pct(), Some(50.0));

    let plain = ItSliderRange::new(10.0, 50.0, 2.0);
    assert_eq!(plain.detent_pct(), None);

    let zero_span = ItSliderRange::new(10.0, 10.0, 1.0).with_detent(10.0);
    assert_eq!(zero_span.detent_pct(), None);
}

#[test]
fn context_menu_closed_renders_nothing() {
    fn closed_app() -> Element {
        rsx! {
            ItContextMenu {
                open: false,
                anchor_x_pct: 40.0,
                anchor_y_pct: 50.0,
                aria_label: "Voice menu",
                on_close: move |_| {},
                ItContextMenuItem { label: "Hidden action" }
            }
        }
    }

    let html = render_ssr(closed_app);
    assert!(!html.contains("it-context-menu"));
    assert!(!html.contains("Hidden action"));
}

#[test]
fn context_menu_open_renders_aria_roles_slider_detent_and_zero_px() {
    fn open_app() -> Element {
        rsx! {
            ItContextMenu {
                open: true,
                anchor_x_pct: 42.5,
                anchor_y_pct: 61.0,
                aria_label: "User voice actions",
                on_close: move |_| {},
                ItContextMenuSection { title: "Speaker One", subtitle: "In voice channel" }
                ItContextMenuSection { title: "Audio", uppercase: true }
                ItContextMenuSliderRow {
                    label: "User Volume",
                    value: 100.0,
                    range: ItSliderRange::percent_200(),
                    readout: "100%",
                }
                ItContextMenuDivider {}
                ItContextMenuItem {
                    label: "Local Mute",
                    icon: IconId::VolumeMute,
                    checked: Some(true),
                }
                ItContextMenuItem {
                    label: "Deafen",
                    icon: IconId::HeadphonesOff,
                    checked: Some(false),
                }
                ItContextMenuItem {
                    label: "Invite",
                    icon: IconId::UserPlus,
                    disabled: true,
                }
                ItContextMenuControlRow {
                    label: "Custom Slot",
                    readout: "OK",
                    span { class: "it-badge is-safe", "Ready" }
                }
                ItContextMenuDivider {}
                ItContextMenuItem {
                    label: "Disconnect Call",
                    icon: IconId::PhoneOff,
                    tone: ItTone::Danger,
                }
            }
        }
    }

    let html = render_ssr(open_app);
    for marker in [
        "class=\"it-tooltip-layer\"",
        "class=\"it-context-menu-backdrop\"",
        "class=\"it-context-menu\"",
        "role=\"menu\"",
        "aria-label=\"User voice actions\"",
        "style=\"left: 42.5%; top: 61%;\"",
        "class=\"it-context-menu-section\"",
        "class=\"it-context-menu-section is-uppercase\"",
        "Speaker One",
        "In voice channel",
        "class=\"it-context-menu-control\"",
        "class=\"it-context-menu-control-label\"",
        "User Volume",
        "class=\"it-num\">100%",
        "min=\"0\" max=\"200\" step=\"5\" value=\"100\"",
        "class=\"it-slider-detent is-at-detent\"",
        "style=\"--it-slider-detent-pct: 50%;\"",
        "class=\"it-context-menu-divider\"",
        "role=\"separator\"",
        "role=\"menuitemcheckbox\"",
        "aria-checked=\"true\"",
        "aria-checked=\"false\"",
        "class=\"it-menu-item-check\"",
        "data-it-icon=\"check\"",
        "data-it-icon=\"volume-mute\"",
        "data-it-icon=\"headphones-off\"",
        "data-it-icon=\"user-plus\"",
        "data-it-icon=\"phone-off\"",
        "class=\"it-menu-item is-danger\"",
        "aria-disabled=\"true\"",
        "Custom Slot",
    ] {
        assert!(html.contains(marker), "missing marker '{marker}': {html}");
    }

    assert!(!html.contains(" title="), "native title= forbidden");
    assert!(!html.contains("<title"), "native <title> forbidden");
    assert!(
        !html.contains("px"),
        "inline px forbidden in context menu markup: {html}"
    );
    assert!(!html.contains('#'), "raw #hex forbidden in context menu");
}
