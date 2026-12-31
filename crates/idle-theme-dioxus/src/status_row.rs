//! Compact status and readiness checklist row (`ItStatusRow`).

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::data::{ItBadge, ItProgressBar, ItProgressSize, ItTone};
use crate::feedback::{ItSpinner, ItSpinnerSize};
use crate::icon::ItIcon;
use crate::util::join_classes;

/// Semantic execution or readiness state for [`ItStatusRow`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItStatusRowState {
    #[default]
    Pending,
    Running,
    Ready,
    Warn,
    Error,
    Skipped,
}

impl ItStatusRowState {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Pending => "is-pending",
            Self::Running => "is-running",
            Self::Ready => "is-ready",
            Self::Warn => "is-warn",
            Self::Error => "is-error",
            Self::Skipped => "is-skipped",
        }
    }

    /// Default concise badge text for this state.
    #[must_use]
    pub const fn default_label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Running => "Running",
            Self::Ready => "Ready",
            Self::Warn => "Warning",
            Self::Error => "Error",
            Self::Skipped => "Skipped",
        }
    }

    /// Canonical [`ItTone`] mapped to badges and inline progress bars for this state.
    #[must_use]
    pub const fn badge_tone(self) -> ItTone {
        match self {
            Self::Pending => ItTone::Neutral,
            Self::Running => ItTone::Accent,
            Self::Ready => ItTone::Safe,
            Self::Warn => ItTone::Warn,
            Self::Error => ItTone::Danger,
            Self::Skipped => ItTone::Muted,
        }
    }

    /// Default semantic [`IconId`] rendered when no custom icon override is supplied.
    #[must_use]
    pub const fn icon(self) -> IconId {
        match self {
            Self::Pending => IconId::Clock,
            Self::Running => IconId::Loader,
            Self::Ready => IconId::Check,
            Self::Warn => IconId::AlertTriangle,
            Self::Error => IconId::XCircle,
            Self::Skipped => IconId::Minus,
        }
    }
}

/// Compact readiness or installer step row with marker, badge, metadata, optional progress, and error text.
#[component]
pub fn ItStatusRow(
    #[props(into)] label: String,
    #[props(default)] state: ItStatusRowState,
    #[props(optional, into)] status_label: Option<String>,
    #[props(default = true)] show_badge: bool,
    #[props(optional)] icon: Option<IconId>,
    #[props(optional, into)] detail: Option<String>,
    #[props(optional, into)] meta: Option<String>,
    #[props(optional)] progress_pct: Option<f64>,
    #[props(default)] indeterminate: bool,
    #[props(optional, into)] progress_valuetext: Option<String>,
    #[props(optional, into)] error: Option<String>,
    #[props(optional)] actions: Option<Element>,
    #[props(default)] live: bool,
    #[props(default)] compact: bool,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(
        &[
            "it-status-row",
            state.class_name(),
            if compact { "is-compact" } else { "" },
        ],
        class.as_deref(),
    );
    let is_running = matches!(state, ItStatusRowState::Running);
    let clean_detail = detail.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let clean_meta = meta.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let clean_error = error.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let badge_text = status_label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| state.default_label());
    let has_trailing = clean_meta.is_some() || show_badge || actions.is_some();
    let show_progress = indeterminate || progress_pct.is_some();

    rsx! {
        div {
            class: "{classes}",
            aria_current: is_running.then_some("step"),
            div { class: "it-status-row-head",
                div { class: "it-status-row-main",
                    span { class: "it-status-row-marker", aria_hidden: "true",
                        if let Some(icon_id) = icon {
                            ItIcon { id: icon_id, size: IconSize::Xs }
                        } else if is_running {
                            ItSpinner { size: ItSpinnerSize::Sm, decorative: true }
                        } else {
                            ItIcon { id: state.icon(), size: IconSize::Xs }
                        }
                    }
                    div { class: "it-status-row-copy",
                        span { class: "it-status-row-label", "{label}" }
                        if let Some(d) = clean_detail {
                            span { class: "it-status-row-detail", "{d}" }
                        }
                    }
                }
                if has_trailing {
                    div { class: "it-status-row-trailing",
                        if let Some(m) = clean_meta {
                            span { class: "it-status-row-meta it-num", "{m}" }
                        }
                        if show_badge {
                            ItBadge {
                                tone: state.badge_tone(),
                                live: live && clean_error.is_none(),
                                "{badge_text}"
                            }
                        }
                        if let Some(action_nodes) = actions {
                            div { class: "it-status-row-actions",
                                {action_nodes}
                            }
                        }
                    }
                }
            }
            if show_progress {
                div { class: "it-status-row-progress",
                    ItProgressBar {
                        value_pct: progress_pct.unwrap_or(0.0),
                        indeterminate: indeterminate,
                        size: ItProgressSize::Sm,
                        tone: state.badge_tone(),
                        aria_label: format!("{label} progress"),
                        aria_valuetext: progress_valuetext,
                    }
                }
            }
            if let Some(err_text) = clean_error {
                p {
                    class: "it-status-row-error",
                    role: live.then_some("alert"),
                    ItIcon { id: IconId::AlertCircle, size: IconSize::Xs }
                    span { "{err_text}" }
                }
            }
        }
    }
}
