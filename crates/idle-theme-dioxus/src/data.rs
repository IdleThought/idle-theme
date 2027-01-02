//! Category D (Part 1) — Data table, list/rows, badge/status dot, progress bar, key-value strip.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::icon::ItIcon;
use crate::overlays::ItTooltipPlacement;
use crate::tooltip::wrap_optional_tooltip;
use crate::util::{bool_attr, fmt_pct, is_activate_key, join_classes};

pub use crate::data_table::{ItDataTable, ItSortDirection, ItTableColumn, ItTableRow};
pub use crate::status_row::{ItStatusRow, ItStatusRowState};

/// Semantic tones shared across badges, status dots, progress bars, and logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItTone {
    #[default]
    Neutral,
    Accent,
    Safe,
    Warn,
    Danger,
    Info,
    Muted,
}

impl ItTone {
    pub(crate) const fn badge_class(self) -> &'static str {
        match self {
            Self::Neutral => "is-neutral",
            Self::Accent => "is-accent",
            Self::Safe => "is-safe",
            Self::Warn => "is-warn",
            Self::Danger => "is-danger",
            Self::Info => "is-info",
            Self::Muted => "is-muted",
        }
    }

    const fn dot_class(self) -> &'static str {
        match self {
            Self::Neutral | Self::Muted => "is-muted",
            Self::Accent | Self::Info => "is-info",
            Self::Safe => "is-safe",
            Self::Warn => "is-warn",
            Self::Danger => "is-danger",
        }
    }

    const fn progress_class(self) -> &'static str {
        match self {
            Self::Safe => "is-safe",
            Self::Warn => "is-warn",
            Self::Danger => "is-danger",
            Self::Info => "is-info",
            Self::Neutral | Self::Accent | Self::Muted => "is-accent",
        }
    }
}

/// Height variants for [`ItProgressBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItProgressSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ItProgressSize {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Sm => "is-sm",
            Self::Md => "is-md",
            Self::Lg => "is-lg",
        }
    }
}

/// One segment inside a multi-segment [`ItProgressBar`].
#[derive(Debug, Clone, PartialEq)]
pub struct ItProgressSegment {
    /// Percentage width clamped to `0.0..=100.0`.
    pub pct: f64,
    /// Segment semantic tone.
    pub tone: ItTone,
}

/// One entry in [`ItKeyValueStrip`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItKeyValueItem {
    /// Label / key text.
    pub key: String,
    /// Value text.
    pub value: String,
    /// Applies `.it-num` tabular numerals on value.
    pub numeric: bool,
}

/// Bordered vertical list container for [`ItListRow`] items.
#[component]
pub fn ItList(#[props(optional, into)] class: Option<String>, children: Element) -> Element {
    let classes = join_classes(&["it-list"], class.as_deref());
    rsx! {
        ul { class: "{classes}", role: "list",
            {children}
        }
    }
}

/// Single row inside [`ItList`] with main text, optional subtitle, and trailing metadata slot.
#[component]
pub fn ItListRow(
    #[props(into)] primary: String,
    #[props(optional, into)] secondary: Option<String>,
    #[props(optional)] meta: Option<Element>,
    #[props(default)] interactive: bool,
    #[props(default)] active: bool,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional)] on_activate: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let clickable = onclick.is_some() || on_activate.is_some();
    let is_interactive = interactive || clickable;
    let interactive_cls = if is_interactive { "is-interactive" } else { "" };
    let active_cls = if active { "is-active" } else { "" };
    let classes = join_classes(
        &["it-list-row", interactive_cls, active_cls],
        class.as_deref(),
    );
    rsx! {
        li {
            class: "{classes}",
            role: is_interactive.then_some("button"),
            tabindex: is_interactive.then_some("0"),
            aria_current: (is_interactive && active).then_some("true"),
            onclick: move |evt| {
                if is_interactive {
                    if let Some(handler) = &onclick {
                        handler.call(evt);
                    }
                    if let Some(handler) = &on_activate {
                        handler.call(());
                    }
                }
            },
            onkeydown: move |evt| {
                if is_interactive && is_activate_key(&evt.key()) {
                    evt.prevent_default();
                    if let Some(handler) = &on_activate {
                        handler.call(());
                    }
                }
            },
            div { class: "it-list-row-main",
                span { "{primary}" }
                if let Some(sub) = secondary {
                    span { class: "it-list-row-sub", "{sub}" }
                }
            }
            if let Some(meta_el) = meta {
                div { class: "it-list-row-meta",
                    {meta_el}
                }
            }
        }
    }
}

/// Pure-CSS semantic status dot (`.it-dot`).
#[component]
pub fn ItStatusDot(
    #[props(default)] tone: ItTone,
    #[props(default)] pulse: bool,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let pulse_cls = if pulse { "is-pulse" } else { "" };
    let classes = join_classes(&["it-dot", tone.dot_class(), pulse_cls], class.as_deref());
    let has_label = aria_label.as_deref().is_some_and(|s| !s.trim().is_empty());
    let dot = rsx! {
        span {
            class: "{classes}",
            role: has_label.then_some("status"),
            aria_label: has_label.then_some(aria_label.unwrap_or_default()),
            aria_hidden: (!has_label).then_some(bool_attr(true)),
        }
    };
    wrap_optional_tooltip(tooltip, tooltip_placement, tooltip_multiline, false, dot)
}

/// Size variants for [`ItBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItBadgeSize {
    #[default]
    Default,
    Sm,
}

impl ItBadgeSize {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Sm => "is-sm",
        }
    }
}

/// Semantic pill badge with optional dot, icon, uppercase, numeric, wrap, and pulse states.
#[component]
pub fn ItBadge(
    #[props(default)] tone: ItTone,
    #[props(default)] size: ItBadgeSize,
    #[props(default)] leading_dot: bool,
    #[props(optional)] leading_icon: Option<IconId>,
    #[props(default)] uppercase: bool,
    #[props(default)] numeric: bool,
    #[props(default)] pill: bool,
    #[props(default)] wrap: bool,
    #[props(default)] pulse: bool,
    #[props(default)] live: bool,
    #[props(default)] signal_active: bool,
    #[props(default)] deafened: bool,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(
        &[
            "it-badge",
            tone.badge_class(),
            size.class_name(),
            if uppercase { "is-uppercase" } else { "" },
            if numeric { "it-num" } else { "" },
            if pill { "is-pill" } else { "" },
            if wrap { "is-wrap" } else { "" },
            if pulse { "is-pulse" } else { "" },
            if signal_active {
                "is-signal-active"
            } else {
                ""
            },
            if deafened { "is-deafened" } else { "" },
        ],
        class.as_deref(),
    );
    let badge = rsx! {
        span {
            class: "{classes}",
            role: live.then_some("status"),
            aria_live: live.then_some("polite"),
            if leading_dot {
                ItStatusDot { tone: tone, pulse: pulse }
            } else if let Some(icon_id) = leading_icon {
                ItIcon { id: icon_id, size: IconSize::Xs }
            } else if signal_active {
                span { class: "it-signal-bars", aria_hidden: "true",
                    span {}
                    span {}
                    span {}
                }
                span { class: "it-sr-only", "Speaking" }
            }
            span { class: "it-badge-text",
                {children}
            }
        }
    };
    wrap_optional_tooltip(tooltip, tooltip_placement, tooltip_multiline, false, badge)
}

/// Single-value, multi-segment, or indeterminate progress bar using bounded percentage widths.
#[component]
pub fn ItProgressBar(
    #[props(default = 0.0)] value_pct: f64,
    #[props(default)] indeterminate: bool,
    #[props(default)] segments: Vec<ItProgressSegment>,
    #[props(default)] size: ItProgressSize,
    #[props(default)] tone: ItTone,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional, into)] aria_valuetext: Option<String>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(
        &[
            "it-progress",
            size.class_name(),
            if indeterminate {
                "is-indeterminate"
            } else {
                ""
            },
        ],
        class.as_deref(),
    );
    let label = aria_label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Progress")
        .to_string();
    let custom_valuetext = aria_valuetext
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let computed_now = if segments.is_empty() {
        value_pct
    } else {
        segments.iter().map(|s| s.pct.max(0.0)).sum()
    };
    let now_str = (!indeterminate).then(|| fmt_pct(computed_now));
    let valuetext = if indeterminate {
        custom_valuetext
    } else {
        Some(custom_valuetext.unwrap_or_else(|| format!("{}%", now_str.as_deref().unwrap_or("0"))))
    };

    rsx! {
        div {
            class: "{classes}",
            role: "progressbar",
            aria_label: "{label}",
            aria_valuemin: "0",
            aria_valuemax: "100",
            aria_valuenow: now_str.clone(),
            aria_valuetext: valuetext,
            if indeterminate {
                div { class: "it-progress-fill {tone.progress_class()}" }
            } else if segments.is_empty() {
                {
                    let width_style = format!("width: {}%;", now_str.as_deref().unwrap_or("0"));
                    rsx! {
                        div {
                            class: "it-progress-fill {tone.progress_class()}",
                            style: "{width_style}",
                        }
                    }
                }
            } else {
                for (idx, seg) in segments.into_iter().enumerate() {
                    {
                        let seg_pct = fmt_pct(seg.pct);
                        let seg_cls = seg.tone.progress_class();
                        rsx! {
                            div {
                                key: "{idx}",
                                class: "it-progress-seg {seg_cls}",
                                style: "width: {seg_pct}%;",
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Horizontal metadata strip rendered as a semantic `<dl>` definition list.
#[component]
pub fn ItKeyValueStrip(
    items: Vec<ItKeyValueItem>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-kv-strip"], class.as_deref());
    rsx! {
        dl { class: "{classes}",
            for (idx, item) in items.into_iter().enumerate() {
                div { key: "{idx}", class: "it-kv-item",
                    dt { class: "it-kv-key", "{item.key}" }
                    dd {
                        class: if item.numeric { "it-kv-value it-num" } else { "it-kv-value" },
                        "{item.value}"
                    }
                }
            }
        }
    }
}
