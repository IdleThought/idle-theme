//! Audio/signal level meter, avatar, and entity chip primitives with live signal states.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::icon::ItIcon;
use crate::overlays::ItTooltipPlacement;
use crate::tooltip::wrap_optional_tooltip;
use crate::util::{bool_attr, fmt_pct, join_classes};

/// Semantic visual state for [`ItLevelMeter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItLevelMeterState {
    #[default]
    Idle,
    Active,
    Warn,
    Hot,
}

impl ItLevelMeterState {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Idle => "is-idle",
            Self::Active => "is-active",
            Self::Warn => "is-warn",
            Self::Hot => "is-hot",
        }
    }
}

/// Height preset for [`ItLevelMeter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItLevelMeterSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ItLevelMeterSize {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Sm => "is-sm",
            Self::Md => "is-md",
            Self::Lg => "is-lg",
        }
    }
}

/// Size preset for [`ItAvatar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItAvatarSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ItAvatarSize {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Sm => "is-sm",
            Self::Md => "is-md",
            Self::Lg => "is-lg",
        }
    }

    const fn icon_size(self) -> IconSize {
        match self {
            Self::Sm | Self::Md => IconSize::Xs,
            Self::Lg => IconSize::Sm,
        }
    }
}

/// Clamps a signal level to the normalized `0.0..=1.0` range (non-finite maps to `0.0`).
#[must_use]
pub fn normalize_unit_level(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Resolves the semantic visual state for a normalized level and optional noise-gate threshold.
#[must_use]
pub fn resolve_level_meter_state(level: f64, threshold: Option<f64>) -> ItLevelMeterState {
    let norm = normalize_unit_level(level);
    if norm >= 0.92 {
        return ItLevelMeterState::Hot;
    }
    if norm >= 0.78 {
        return ItLevelMeterState::Warn;
    }
    let gate = threshold.map(normalize_unit_level).unwrap_or(0.0);
    if norm <= 0.001 || norm < gate {
        ItLevelMeterState::Idle
    } else {
        ItLevelMeterState::Active
    }
}

fn fmt_unit_scale(value: f64) -> String {
    let mut buf = format!("{:.4}", normalize_unit_level(value));
    while buf.ends_with('0') && buf.contains('.') {
        buf.pop();
    }
    if buf.ends_with('.') {
        buf.pop();
    }
    if buf == "-0" { "0".to_string() } else { buf }
}

/// GPU-friendly horizontal signal/VU meter driven via `transform: scaleX(var(--it-level-scale))`.
#[component]
pub fn ItLevelMeter(
    #[props(default = 0.0)] level: f64,
    #[props(optional)] threshold: Option<f64>,
    #[props(optional)] state: Option<ItLevelMeterState>,
    #[props(default)] size: ItLevelMeterSize,
    #[props(default = "Signal level".to_string(), into)] aria_label: String,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let norm = normalize_unit_level(level);
    let resolved_state = state.unwrap_or_else(|| resolve_level_meter_state(norm, threshold));
    let scale_s = fmt_unit_scale(norm);
    let pct_s = fmt_pct(norm * 100.0);
    let classes = join_classes(
        &[
            "it-level-meter",
            size.class_name(),
            resolved_state.class_name(),
        ],
        class.as_deref(),
    );
    let style = match threshold {
        Some(t) => format!(
            "--it-level-scale: {scale_s}; --it-level-threshold-pct: {}%;",
            fmt_pct(normalize_unit_level(t) * 100.0)
        ),
        None => format!("--it-level-scale: {scale_s};"),
    };

    let meter = rsx! {
        div {
            class: "{classes}",
            style: "{style}",
            role: "meter",
            aria_label: "{aria_label}",
            aria_valuemin: "0",
            aria_valuemax: "100",
            aria_valuenow: "{pct_s}",
            aria_valuetext: "{pct_s}%",
            div { class: "it-level-meter-fill", aria_hidden: "true" }
            if threshold.is_some() {
                span { class: "it-level-meter-threshold", aria_hidden: "true" }
            }
        }
    };
    wrap_optional_tooltip(tooltip, tooltip_placement, tooltip_multiline, true, meter)
}

/// Compact circular avatar badge with optional live active-signal, muted, or deafened state rings.
#[component]
pub fn ItAvatar(
    #[props(optional, into)] initials: Option<String>,
    #[props(optional)] icon: Option<IconId>,
    #[props(default)] size: ItAvatarSize,
    #[props(default)] signal_active: bool,
    #[props(default)] muted: bool,
    #[props(default)] deafened: bool,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(
        &[
            "it-avatar",
            size.class_name(),
            if signal_active {
                "is-signal-active"
            } else {
                ""
            },
            if muted { "is-muted" } else { "" },
            if deafened { "is-deafened" } else { "" },
        ],
        class.as_deref(),
    );
    let has_label = aria_label.as_deref().is_some_and(|s| !s.trim().is_empty());

    let av = rsx! {
        span {
            class: "{classes}",
            role: has_label.then_some("img"),
            aria_label: has_label.then_some(aria_label.unwrap_or_default()),
            aria_hidden: (!has_label).then_some(bool_attr(true)),
            if let Some(icon_id) = icon {
                ItIcon { id: icon_id, size: size.icon_size() }
            } else if let Some(text) = initials {
                "{text}"
            }
        }
    };
    wrap_optional_tooltip(tooltip, tooltip_placement, tooltip_multiline, false, av)
}

/// Compact entity/participant pill chip supporting avatar, status slot, and audio state rings.
#[component]
pub fn ItChip(
    #[props(into)] label: String,
    #[props(optional)] avatar: Option<Element>,
    #[props(optional)] leading_icon: Option<IconId>,
    #[props(optional)] trailing: Option<Element>,
    #[props(default)] signal_active: bool,
    #[props(default)] muted: bool,
    #[props(default)] deafened: bool,
    #[props(default)] interactive: bool,
    #[props(default)] disabled: bool,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let is_button = interactive || onclick.is_some();
    let classes = join_classes(
        &[
            "it-chip",
            if is_button { "is-interactive" } else { "" },
            if signal_active {
                "is-signal-active"
            } else {
                ""
            },
            if muted { "is-muted" } else { "" },
            if deafened { "is-deafened" } else { "" },
            if disabled { "is-disabled" } else { "" },
        ],
        class.as_deref(),
    );

    let chip = if is_button {
        rsx! {
            button {
                r#type: "button",
                class: "{classes}",
                aria_label: aria_label,
                aria_disabled: disabled.then_some("true"),
                disabled: disabled,
                onclick: move |evt| {
                    if !disabled && let Some(handler) = &onclick {
                        handler.call(evt);
                    }
                },
                if let Some(av) = avatar {
                    {av}
                } else if let Some(icon_id) = leading_icon {
                    ItIcon { id: icon_id, size: IconSize::Xs }
                }
                span { class: "it-chip-label", "{label}" }
                if signal_active || muted || deafened || trailing.is_some() {
                    span { class: "it-chip-status",
                        if signal_active {
                            span { class: "it-signal-bars", aria_hidden: "true",
                                span {}
                                span {}
                                span {}
                            }
                            span { class: "it-sr-only", "Speaking" }
                        }
                        if muted {
                            span { class: "it-sr-only", "Muted" }
                        }
                        if deafened {
                            span { class: "it-sr-only", "Deafened" }
                        }
                        if let Some(trail) = trailing {
                            {trail}
                        }
                    }
                }
            }
        }
    } else {
        rsx! {
            span {
                class: "{classes}",
                if let Some(av) = avatar {
                    {av}
                } else if let Some(icon_id) = leading_icon {
                    ItIcon { id: icon_id, size: IconSize::Xs }
                }
                span { class: "it-chip-label", "{label}" }
                if signal_active || muted || deafened || trailing.is_some() {
                    span { class: "it-chip-status",
                        if signal_active {
                            span { class: "it-signal-bars", aria_hidden: "true",
                                span {}
                                span {}
                                span {}
                            }
                            span { class: "it-sr-only", "Speaking" }
                        }
                        if muted {
                            span { class: "it-sr-only", "Muted" }
                        }
                        if deafened {
                            span { class: "it-sr-only", "Deafened" }
                        }
                        if let Some(trail) = trailing {
                            {trail}
                        }
                    }
                }
            }
        }
    };
    wrap_optional_tooltip(tooltip, tooltip_placement, tooltip_multiline, false, chip)
}
