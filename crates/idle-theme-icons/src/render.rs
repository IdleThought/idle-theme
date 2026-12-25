//! Pure-Rust deterministic SVG serializer with XML escaping and ARIA rules.

use core::fmt::Write as _;

use crate::id::{IconId, IconSize};
use crate::spec::{STROKE_LINECAP, STROKE_LINEJOIN, STROKE_WIDTH, SvgPrimitive, VIEWBOX};

/// Renders a complete standalone monochrome `<svg>` element for `id`.
///
/// - When `aria_label` is `None` or whitespace-only, emits `aria-hidden="true" focusable="false"`.
/// - When `aria_label` contains non-whitespace text, emits `role="img" aria-label="..."`.
/// - Never emits `<title>` or HTML `title` attributes (Single-Tooltip compliance).
#[must_use]
pub fn render_svg(id: IconId, size: IconSize, aria_label: Option<&str>) -> String {
    let mut out = String::with_capacity(280);
    let px = size.px();
    let _ = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"it-icon\" width=\"{px}\" height=\"{px}\" \
         viewBox=\"{VIEWBOX}\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"{STROKE_WIDTH}\" \
         stroke-linecap=\"{STROKE_LINECAP}\" stroke-linejoin=\"{STROKE_LINEJOIN}\""
    );

    match aria_label.map(str::trim).filter(|label| !label.is_empty()) {
        Some(label) => {
            out.push_str(" role=\"img\" aria-label=\"");
            write_escaped_attr(&mut out, label);
            out.push('"');
        }
        None => {
            out.push_str(" aria-hidden=\"true\" focusable=\"false\"");
        }
    }

    out.push('>');
    write_primitives(&mut out, id.primitives());
    out.push_str("</svg>");
    out
}

/// Renders only the inner self-closing SVG primitive elements for `id`.
#[must_use]
pub fn render_inner_svg(id: IconId) -> String {
    let mut out = String::with_capacity(180);
    write_primitives(&mut out, id.primitives());
    out
}

fn write_primitives(out: &mut String, primitives: &[SvgPrimitive]) {
    for prim in primitives {
        match *prim {
            SvgPrimitive::Path { d, filled } => {
                out.push_str("<path d=\"");
                write_escaped_attr(out, d);
                out.push('"');
                if filled {
                    out.push_str(" fill=\"currentColor\"");
                }
                out.push_str("/>");
            }
            SvgPrimitive::Circle { cx, cy, r, filled } => {
                out.push_str("<circle cx=\"");
                write_num(out, cx);
                out.push_str("\" cy=\"");
                write_num(out, cy);
                out.push_str("\" r=\"");
                write_num(out, r);
                out.push('"');
                if filled {
                    out.push_str(" fill=\"currentColor\" stroke=\"none\"");
                }
                out.push_str("/>");
            }
            SvgPrimitive::Line { x1, y1, x2, y2 } => {
                out.push_str("<line x1=\"");
                write_num(out, x1);
                out.push_str("\" y1=\"");
                write_num(out, y1);
                out.push_str("\" x2=\"");
                write_num(out, x2);
                out.push_str("\" y2=\"");
                write_num(out, y2);
                out.push_str("\"/>");
            }
            SvgPrimitive::Rect {
                x,
                y,
                width,
                height,
                rx,
                filled,
            } => {
                out.push_str("<rect x=\"");
                write_num(out, x);
                out.push_str("\" y=\"");
                write_num(out, y);
                out.push_str("\" width=\"");
                write_num(out, width);
                out.push_str("\" height=\"");
                write_num(out, height);
                out.push('"');
                if rx > 0.0 {
                    out.push_str(" rx=\"");
                    write_num(out, rx);
                    out.push('"');
                }
                if filled {
                    out.push_str(" fill=\"currentColor\"");
                }
                out.push_str("/>");
            }
            SvgPrimitive::Polyline { points, filled } => {
                out.push_str("<polyline points=\"");
                write_escaped_attr(out, points);
                out.push('"');
                if filled {
                    out.push_str(" fill=\"currentColor\"");
                }
                out.push_str("/>");
            }
            SvgPrimitive::Polygon { points, filled } => {
                out.push_str("<polygon points=\"");
                write_escaped_attr(out, points);
                out.push('"');
                if filled {
                    out.push_str(" fill=\"currentColor\"");
                }
                out.push_str("/>");
            }
        }
    }
}

fn write_escaped_attr(out: &mut String, input: &str) {
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
}

fn write_num(out: &mut String, value: f32) {
    let mut buf = format!("{value:.2}");
    while buf.ends_with('0') && buf.contains('.') {
        buf.pop();
    }
    if buf.ends_with('.') {
        buf.pop();
    }
    if buf == "-0" {
        out.push('0');
    } else {
        out.push_str(&buf);
    }
}
