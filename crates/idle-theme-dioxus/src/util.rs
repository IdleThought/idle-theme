//! Shared internal formatting and class-joining helpers for Dioxus primitives.

/// Joins base `.it-*` classes with an optional caller-provided extra class string.
pub(crate) fn join_classes(base: &[&str], extra: Option<&str>) -> String {
    let mut out = String::new();
    for cls in base {
        let trimmed = cls.trim();
        if !trimmed.is_empty() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(trimmed);
        }
    }
    if let Some(extra_cls) = extra {
        for part in extra_cls.split_whitespace() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(part);
        }
    }
    out
}

/// Clamps a percentage into `0.0..=100.0` and formats it compactly without trailing zeros.
pub(crate) fn fmt_pct(pct: f64) -> String {
    let clamped = if pct.is_finite() {
        pct.clamp(0.0, 100.0)
    } else {
        0.0
    };
    trim_num(format!("{clamped:.2}"))
}

/// Formats an SVG coordinate float compactly without trailing zeros or `-0`.
pub(crate) fn fmt_svg_num(value: f32) -> String {
    trim_num(format!("{value:.2}"))
}

/// Formats a boolean as an ARIA `"true"` / `"false"` attribute value.
pub(crate) const fn bool_attr(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

fn trim_num(mut buf: String) -> String {
    while buf.ends_with('0') && buf.contains('.') {
        buf.pop();
    }
    if buf.ends_with('.') {
        buf.pop();
    }
    if buf == "-0" { "0".to_string() } else { buf }
}
