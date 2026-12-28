//! Unit and headless SSR tests for universal overlay bounds clamping and fallback positioning.

use dioxus::prelude::*;
use idle_theme_dioxus::*;

#[allow(dead_code)]
#[path = "../src/overlay_geom.rs"]
mod overlay_geom_unit;

use overlay_geom_unit::{
    ItTooltipPlacement as UnitPlacement, OverlayPosition as UnitPos, ViewportRect as UnitRect,
    compute_overlay_position_in_bounds, format_initial_portal_style, format_position_style,
};

fn compute_overlay_position(
    trigger: UnitRect,
    overlay_size: (f64, f64),
    viewport: (f64, f64),
    placement: UnitPlacement,
    prefer_below_when_auto: bool,
) -> Option<UnitPos> {
    compute_overlay_position_in_bounds(
        trigger,
        overlay_size,
        viewport,
        None,
        placement,
        prefer_below_when_auto,
    )
}

fn rect(x: f64, y: f64, width: f64, height: f64) -> UnitRect {
    UnitRect {
        x,
        y,
        width,
        height,
    }
}

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn centers_above_trigger_when_space_available() {
    let pos = compute_overlay_position(
        rect(400.0, 300.0, 100.0, 34.0),
        (120.0, 28.0),
        (1000.0, 800.0),
        UnitPlacement::Auto,
        false,
    );
    assert!(pos.is_some());
    if let Some(pos) = pos {
        assert!((pos.left_pct - 39.0).abs() < 0.01);
        assert!((pos.top_pct - 33.25).abs() < 0.01);
        assert!(pos.max_width_pct.is_none());
        assert!(pos.max_height_pct.is_none());
        assert!(!format_position_style(pos).contains("px"));
    }
}

#[test]
fn flips_below_when_near_top_edge() {
    let pos = compute_overlay_position(
        rect(500.0, 12.0, 34.0, 34.0),
        (160.0, 28.0),
        (1000.0, 800.0),
        UnitPlacement::Auto,
        false,
    );
    assert!(pos.is_some());
    if let Some(pos) = pos {
        assert!((pos.top_pct - 6.5).abs() < 0.01);
    }
}

#[test]
fn clamps_right_and_left_viewport_edges() {
    let rp = compute_overlay_position(
        rect(960.0, 10.0, 30.0, 34.0),
        (180.0, 28.0),
        (1000.0, 800.0),
        UnitPlacement::Auto,
        false,
    );
    assert!(rp.is_some());
    if let Some(rp) = rp {
        assert!((rp.left_pct - 81.2).abs() < 0.01);
    }

    let lp = compute_overlay_position(
        rect(4.0, 200.0, 28.0, 28.0),
        (140.0, 28.0),
        (1000.0, 800.0),
        UnitPlacement::Auto,
        false,
    );
    assert!(lp.is_some());
    if let Some(lp) = lp {
        assert!((lp.left_pct - 0.8).abs() < 0.01);
    }
}

#[test]
fn infotip_prefers_below_and_flips_above_at_bottom_edge() {
    let mid = compute_overlay_position(
        rect(200.0, 200.0, 28.0, 28.0),
        (220.0, 80.0),
        (1000.0, 800.0),
        UnitPlacement::Auto,
        true,
    );
    assert!(mid.is_some());
    if let Some(mid) = mid {
        assert!((mid.top_pct - 29.25).abs() < 0.01);
    }

    let bot = compute_overlay_position(
        rect(200.0, 750.0, 28.0, 28.0),
        (220.0, 80.0),
        (1000.0, 800.0),
        UnitPlacement::Auto,
        true,
    );
    assert!(bot.is_some());
    if let Some(bot) = bot {
        assert!((bot.top_pct - 83.0).abs() < 0.01);
    }
}

#[test]
fn left_and_right_placements_flip_when_clipped() {
    let flipped_right = compute_overlay_position(
        rect(10.0, 300.0, 30.0, 30.0),
        (120.0, 30.0),
        (1000.0, 800.0),
        UnitPlacement::Left,
        false,
    );
    assert!(flipped_right.is_some());
    if let Some(p) = flipped_right {
        assert!((p.left_pct - 4.6).abs() < 0.01);
    }

    let flipped_left = compute_overlay_position(
        rect(960.0, 300.0, 30.0, 30.0),
        (120.0, 30.0),
        (1000.0, 800.0),
        UnitPlacement::Right,
        false,
    );
    assert!(flipped_left.is_some());
    if let Some(p) = flipped_left {
        assert!((p.left_pct - 83.4).abs() < 0.01);
    }
}

#[test]
fn returns_none_for_invalid_viewport() {
    let trigger = rect(10.0, 10.0, 20.0, 20.0);
    assert!(
        compute_overlay_position(
            trigger,
            (100.0, 20.0),
            (0.0, 600.0),
            UnitPlacement::Auto,
            false
        )
        .is_none()
    );
    assert!(
        compute_overlay_position(
            trigger,
            (100.0, 20.0),
            (f64::NAN, 600.0),
            UnitPlacement::Auto,
            false
        )
        .is_none()
    );
}

#[test]
fn clamps_tooltip_and_popover_inside_340px_right_drawer() {
    let drawer = rect(940.0, 0.0, 340.0, 800.0);
    let pos = compute_overlay_position_in_bounds(
        rect(952.0, 160.0, 32.0, 28.0),
        (240.0, 120.0),
        (1280.0, 800.0),
        Some(drawer),
        UnitPlacement::Bottom,
        true,
    );
    let pos = pos.expect("bounded position");
    let left_px = pos.left_pct / 100.0 * 1280.0;
    assert!(left_px >= 948.0 - 0.1, "left escaped drawer: {left_px}");
    assert!(
        left_px + 240.0 <= 1272.0 + 0.1,
        "right escaped drawer: {left_px}"
    );
    assert!(pos.max_width_pct.is_some());
    let style = format_position_style(pos);
    assert!(style.contains("--it-overlay-max-w:"));
    assert!(!style.contains("px"));
}

#[test]
fn tight_vertical_bar_falls_back_horizontally() {
    let topbar = rect(0.0, 0.0, 1280.0, 44.0);
    let pos = compute_overlay_position_in_bounds(
        rect(500.0, 8.0, 40.0, 28.0),
        (120.0, 28.0),
        (1280.0, 800.0),
        Some(topbar),
        UnitPlacement::Bottom,
        true,
    )
    .expect("horizontal fallback");
    let left_px = pos.left_pct / 100.0 * 1280.0;
    assert!(
        left_px >= 546.0 - 0.1,
        "expected placement right of trigger inside 44px bar, got {left_px}"
    );
}

#[test]
fn context_menu_in_drawer_bounds_stays_inside_right_lane() {
    // 1100 / 1280 = 85.9375%; width 220 would overflow right edge (1280-8=1272),
    // flips left to 880 without bounds, MUST stay >= 948 inside [940, 1280].
    let (left_pct, _top_pct) = compute_context_menu_position_in_bounds(
        85.9375,
        25.0,
        (220.0, 200.0),
        (1280.0, 800.0),
        Some((940.0, 0.0, 340.0, 800.0)),
    )
    .expect("bounded menu pos");
    let left_px = left_pct / 100.0 * 1280.0;
    assert!(left_px >= 948.0 - 0.1, "menu escaped left edge: {left_px}");
    assert!(
        left_px + 220.0 <= 1272.0 + 0.1,
        "menu escaped right edge: {left_px}"
    );
}

#[test]
fn narrow_bounds_emits_percentage_max_width_without_px() {
    let narrow = rect(100.0, 100.0, 180.0, 120.0);
    let pos = compute_overlay_position_in_bounds(
        rect(120.0, 110.0, 40.0, 24.0),
        (260.0, 100.0),
        (1000.0, 600.0),
        Some(narrow),
        UnitPlacement::Auto,
        true,
    )
    .expect("narrow bounds");
    let style = format_position_style(pos);
    assert!(style.contains("--it-overlay-max-w: 16.4%;"), "got: {style}");
    assert!(
        style.contains("--it-overlay-max-h: 17.333%;"),
        "got: {style}"
    );
    assert!(!style.contains("px"), "inline px forbidden: {style}");
}

#[test]
fn initial_portal_style_emits_bounds_max_vars_before_measurement() {
    let unbounded = format_initial_portal_style((1000.0, 600.0), None);
    assert_eq!(unbounded, "left: 0%; top: 0%;");

    let narrow = rect(100.0, 100.0, 180.0, 120.0);
    let bounded = format_initial_portal_style((1000.0, 600.0), Some(narrow));
    assert!(bounded.starts_with("left: 0%; top: 0%;"), "got: {bounded}");
    assert!(
        bounded.contains("--it-overlay-max-w: 16.4%;"),
        "got: {bounded}"
    );
    assert!(
        bounded.contains("--it-overlay-max-h: 17.333%;"),
        "got: {bounded}"
    );
    assert!(!bounded.contains("px"), "inline px forbidden: {bounded}");
}

#[test]
fn overlay_bounds_component_renders_wrapper_and_data_attr() {
    fn app() -> Element {
        rsx! {
            ItOverlayBounds { class: "drawer-zone",
                span { "Inside bounds" }
            }
        }
    }
    let html = render_ssr(app);
    assert!(html.contains("class=\"it-overlay-bounds drawer-zone\""));
    assert!(html.contains("data-it-overlay-bounds=\"true\""));
    assert!(html.contains("Inside bounds"));
}
