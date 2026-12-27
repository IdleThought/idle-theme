//! Shared internal formatting, roving focus, and class-joining helpers for Dioxus primitives.

use std::rc::Rc;

use dioxus::prelude::{MountedData, spawn};

/// Movement command for WAI-ARIA roving tabindex navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RovingMove {
    Next,
    Prev,
    First,
    Last,
}

/// Resolves the next enabled index for roving keyboard navigation with wraparound.
pub(crate) fn roving_next_index<T>(
    items: &[T],
    current_idx: Option<usize>,
    mv: RovingMove,
    is_disabled: impl Fn(&T) -> bool,
) -> Option<usize> {
    let len = items.len();
    if len == 0 {
        return None;
    }
    let target = match mv {
        RovingMove::First => items.iter().position(|item| !is_disabled(item))?,
        RovingMove::Last => items.iter().rposition(|item| !is_disabled(item))?,
        RovingMove::Next => {
            let start = current_idx.unwrap_or(len - 1);
            (1..=len)
                .map(|step| (start + step) % len)
                .find(|&idx| !is_disabled(&items[idx]))?
        }
        RovingMove::Prev => {
            let start = current_idx.unwrap_or(0);
            (1..=len)
                .map(|step| (start + len - step) % len)
                .find(|&idx| !is_disabled(&items[idx]))?
        }
    };
    (Some(target) != current_idx).then_some(target)
}

/// Asynchronously focuses a mounted DOM element, ignoring detached/non-interactive errors.
pub(crate) fn focus_mounted(el: Rc<MountedData>) {
    spawn(async move {
        let _ = el.set_focus(true).await;
    });
}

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
