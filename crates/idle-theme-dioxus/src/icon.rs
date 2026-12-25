//! Monochrome SVG icon component backed strictly by `idle-theme-icons::IconId`.

use dioxus::prelude::*;
use idle_theme_icons::{
    IconId, IconSize, STROKE_LINECAP, STROKE_LINEJOIN, STROKE_WIDTH, SvgPrimitive, VIEWBOX,
};

use crate::util::{fmt_svg_num, join_classes};

/// Renders a canonical monochrome SVG glyph using typed RSX SVG elements.
///
/// Accepts strictly [`IconId`] and [`IconSize`] — raw SVG path strings and native HTML
/// `title` attributes are disallowed by API design.
#[component]
pub fn ItIcon(
    /// Canonical icon identifier from `idle-theme-icons`.
    id: IconId,
    /// Optical size token (`Xs = 14`, `Sm = 16`, `Md = 20`, `Lg = 24`).
    #[props(default)]
    size: IconSize,
    /// Accessible label when standalone and meaningful; omit for decorative icons.
    #[props(optional, into)]
    aria_label: Option<String>,
    /// Optional extra CSS classes appended to `.it-icon`.
    #[props(optional, into)]
    class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-icon"], class.as_deref());
    let px = size.px().to_string();
    let label = aria_label
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty());

    let (role_attr, label_attr, hidden_attr, focusable_attr) = match label {
        Some(text) => (Some("img"), Some(text), None, None),
        None => (None, None, Some("true"), Some("false")),
    };

    rsx! {
        svg {
            class: "{classes}",
            width: "{px}",
            height: "{px}",
            view_box: VIEWBOX,
            fill: "none",
            stroke: "currentColor",
            stroke_width: STROKE_WIDTH,
            stroke_linecap: STROKE_LINECAP,
            stroke_linejoin: STROKE_LINEJOIN,
            "data-it-icon": id.as_str(),
            role: role_attr,
            "aria-label": label_attr,
            "aria-hidden": hidden_attr,
            "focusable": focusable_attr,
            for prim in id.primitives().iter().copied() {
                {render_primitive(prim)}
            }
        }
    }
}

fn render_primitive(prim: SvgPrimitive) -> Element {
    match prim {
        SvgPrimitive::Path { d, filled } => rsx! {
            path {
                d: d,
                fill: filled.then_some("currentColor"),
            }
        },
        SvgPrimitive::Circle { cx, cy, r, filled } => {
            let cx_s = fmt_svg_num(cx);
            let cy_s = fmt_svg_num(cy);
            let r_s = fmt_svg_num(r);
            rsx! {
                circle {
                    cx: "{cx_s}",
                    cy: "{cy_s}",
                    r: "{r_s}",
                    fill: filled.then_some("currentColor"),
                    stroke: filled.then_some("none"),
                }
            }
        }
        SvgPrimitive::Line { x1, y1, x2, y2 } => {
            let x1_s = fmt_svg_num(x1);
            let y1_s = fmt_svg_num(y1);
            let x2_s = fmt_svg_num(x2);
            let y2_s = fmt_svg_num(y2);
            rsx! {
                line {
                    x1: "{x1_s}",
                    y1: "{y1_s}",
                    x2: "{x2_s}",
                    y2: "{y2_s}",
                }
            }
        }
        SvgPrimitive::Rect {
            x,
            y,
            width,
            height,
            rx,
            filled,
        } => {
            let x_s = fmt_svg_num(x);
            let y_s = fmt_svg_num(y);
            let w_s = fmt_svg_num(width);
            let h_s = fmt_svg_num(height);
            let rx_s = (rx > 0.0).then(|| fmt_svg_num(rx));
            rsx! {
                rect {
                    x: "{x_s}",
                    y: "{y_s}",
                    width: "{w_s}",
                    height: "{h_s}",
                    rx: rx_s,
                    fill: filled.then_some("currentColor"),
                }
            }
        }
        SvgPrimitive::Polyline { points, filled } => rsx! {
            polyline {
                points: points,
                fill: filled.then_some("currentColor"),
            }
        },
        SvgPrimitive::Polygon { points, filled } => rsx! {
            polygon {
                points: points,
                fill: filled.then_some("currentColor"),
            }
        },
    }
}
