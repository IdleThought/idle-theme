//! Pure-Rust deterministic SVG serializer with XML escaping and ARIA rules.

use core::fmt::Write as _;

use crate::id::{IconId, IconSize};
use crate::spec::SvgPrimitive;

macro_rules! svg_open_tag {
    ($px:literal) => {
        concat!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"it-icon\" width=\"",
            $px,
            "\" height=\"",
            $px,
            "\" viewBox=\"",
            "0 0 24 24",
            "\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"",
            "1.75",
            "\" stroke-linecap=\"",
            "round",
            "\" stroke-linejoin=\"",
            "round",
            "\""
        )
    };
}

/// Renders a complete standalone monochrome `<svg>` element for `id`.
///
/// - When `aria_label` is `None` or whitespace-only, emits `aria-hidden="true" focusable="false"`.
/// - When `aria_label` contains non-whitespace text, emits `role="img" aria-label="..."`.
/// - Never emits `<title>` or HTML `title` attributes (Single-Tooltip compliance).
#[must_use]
pub fn render_svg(id: IconId, size: IconSize, aria_label: Option<&str>) -> String {
    let mut out = String::with_capacity(280);
    let open = match size {
        IconSize::Xs => svg_open_tag!("14"),
        IconSize::Sm => svg_open_tag!("16"),
        IconSize::Md => svg_open_tag!("20"),
        IconSize::Lg => svg_open_tag!("24"),
    };
    out.push_str(open);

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
    let mut last = 0usize;
    for (idx, b) in input.bytes().enumerate() {
        let escaped = match b {
            b'&' => "&amp;",
            b'"' => "&quot;",
            b'\'' => "&#39;",
            b'<' => "&lt;",
            b'>' => "&gt;",
            _ => continue,
        };
        if idx > last {
            out.push_str(&input[last..idx]);
        }
        out.push_str(escaped);
        last = idx + 1;
    }
    if last < input.len() {
        out.push_str(&input[last..]);
    }
}

struct StackFmt {
    buf: [u8; 32],
    len: usize,
}

impl core::fmt::Write for StackFmt {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let rem = self.buf.len().saturating_sub(self.len);
        if bytes.len() > rem {
            return Err(core::fmt::Error);
        }
        self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
        Ok(())
    }
}

fn write_num(out: &mut String, value: f32) {
    let mut stack = StackFmt {
        buf: [0u8; 32],
        len: 0,
    };
    let _ = write!(stack, "{value:.2}");
    let Ok(mut s) = core::str::from_utf8(&stack.buf[..stack.len]) else {
        out.push('0');
        return;
    };
    if s.contains('.') {
        s = s.trim_end_matches('0');
        s = s.trim_end_matches('.');
    }
    if s == "-0" {
        out.push('0');
    } else {
        out.push_str(s);
    }
}
