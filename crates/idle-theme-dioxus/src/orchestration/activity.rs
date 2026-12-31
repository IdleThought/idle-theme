//! Live agent activity stream, collapsible thinking block, and plan checklist primitives.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::data::{ItBadge, ItStatusDot, ItTone};
use crate::feedback::{ItSpinner, ItSpinnerSize};
use crate::icon::ItIcon;
use crate::util::join_classes;

/// Structured vertical feed container composing thinking blocks, plans, tool rows, and heartbeat.
#[component]
pub fn ItAgentActivityStream(
    #[props(default = "Agent activity stream".to_string(), into)] aria_label: String,
    #[props(optional)] header: Option<Element>,
    #[props(optional)] footer: Option<Element>,
    #[props(optional)] empty: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-activity-stream"], class.as_deref());
    rsx! {
        section { class: "{classes}", aria_label: "{aria_label}",
            if let Some(head_el) = header {
                {head_el}
            }
            if let Some(empty_el) = empty {
                {empty_el}
            } else {
                div { class: "it-activity-stream-list",
                    {children}
                }
            }
            if let Some(foot_el) = footer {
                {foot_el}
            }
        }
    }
}

/// Compact collapsible reasoning/thought disclosure with live streaming indicator and metadata.
#[component]
pub fn ItThinkingBlock(
    #[props(optional, into)] heading: Option<String>,
    #[props(default = IconId::Sparkles)] icon: IconId,
    #[props(default)] streaming: bool,
    #[props(default)] open: bool,
    #[props(optional, into)] elapsed_label: Option<String>,
    #[props(optional, into)] token_label: Option<String>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(
        &["it-thinking", if streaming { "is-streaming" } else { "" }],
        class.as_deref(),
    );
    let title = heading
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(if streaming {
            "Thinking..."
        } else {
            "Thought process"
        });

    rsx! {
        details { class: "{classes}", open: open,
            summary { class: "it-thinking-summary",
                span { class: "it-thinking-lead",
                    if streaming {
                        ItStatusDot { tone: ItTone::Accent, pulse: true }
                    }
                    ItIcon { id: icon, size: IconSize::Xs }
                    span { class: "it-thinking-title", "{title}" }
                }
                span { class: "it-thinking-meta",
                    if let Some(ref elapsed) = elapsed_label {
                        ItBadge { tone: ItTone::Neutral, leading_icon: IconId::Clock, numeric: true,
                            "{elapsed}"
                        }
                    }
                    if let Some(ref tokens) = token_label {
                        ItBadge { tone: ItTone::Muted, numeric: true,
                            "{tokens}"
                        }
                    }
                    ItIcon {
                        id: IconId::ChevronRight,
                        size: IconSize::Xs,
                        class: "it-thinking-chevron",
                    }
                }
            }
            div { class: "it-thinking-body",
                {children}
            }
        }
    }
}

/// Execution state for one step inside [`ItPlanChecklist`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItPlanStepStatus {
    #[default]
    Pending,
    InProgress,
    Completed,
    Failed,
}

impl ItPlanStepStatus {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Pending => "is-pending",
            Self::InProgress => "is-in-progress",
            Self::Completed => "is-completed",
            Self::Failed => "is-failed",
        }
    }

    const fn icon(self) -> IconId {
        match self {
            Self::Pending => IconId::Clock,
            Self::InProgress => IconId::Loader,
            Self::Completed => IconId::Check,
            Self::Failed => IconId::XCircle,
        }
    }
}

/// One checklist entry rendered by [`ItPlanChecklist`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItPlanStep {
    /// Stable step identifier.
    pub id: String,
    /// Concise imperative step label.
    pub title: String,
    /// Current step status.
    pub status: ItPlanStepStatus,
    /// Optional concise secondary detail.
    pub detail: Option<String>,
}

impl ItPlanStep {
    /// Creates a plan step with no detail line.
    #[must_use]
    pub fn new(id: impl Into<String>, title: impl Into<String>, status: ItPlanStepStatus) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            status,
            detail: None,
        }
    }
}

/// Compact ordered plan/task checklist with live pending, in-progress, completed, and failed icons.
#[component]
pub fn ItPlanChecklist(
    #[props(default = "Plan".to_string(), into)] heading: String,
    steps: Vec<ItPlanStep>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-plan-checklist"], class.as_deref());
    let total = steps.len();
    let done = steps
        .iter()
        .filter(|s| matches!(s.status, ItPlanStepStatus::Completed))
        .count();
    let has_failed = steps
        .iter()
        .any(|s| matches!(s.status, ItPlanStepStatus::Failed));
    let has_active = steps
        .iter()
        .any(|s| matches!(s.status, ItPlanStepStatus::InProgress));
    let badge_tone = if has_failed {
        ItTone::Danger
    } else if total > 0 && done == total {
        ItTone::Safe
    } else if has_active {
        ItTone::Accent
    } else {
        ItTone::Neutral
    };

    rsx! {
        div { class: "{classes}", role: "region", aria_label: "{heading}",
            div { class: "it-plan-head",
                span { "{heading}" }
                ItBadge { tone: badge_tone, numeric: true, "{done}/{total}" }
            }
            ol { class: "it-plan-list",
                for step in steps {
                    {
                        let item_cls = join_classes(&["it-plan-item", step.status.class_name()], None);
                        let is_current = matches!(step.status, ItPlanStepStatus::InProgress);
                        rsx! {
                            li {
                                key: "{step.id}",
                                class: "{item_cls}",
                                aria_current: is_current.then_some("step"),
                                span { class: "it-plan-marker", aria_hidden: "true",
                                    if is_current {
                                        ItSpinner { size: ItSpinnerSize::Sm, decorative: true }
                                    } else {
                                        ItIcon { id: step.status.icon(), size: IconSize::Xs }
                                    }
                                }
                                span { class: "it-plan-copy",
                                    span { class: "it-plan-title", "{step.title}" }
                                    if let Some(ref detail) = step.detail {
                                        span { class: "it-plan-detail", "{detail}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
