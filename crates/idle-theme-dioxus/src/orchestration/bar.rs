//! Orchestration turn telemetry bar (`ItTurnStatusBar`) and shared role/phase enums.

use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::controls_buttons::{ItButton, ItButtonSize, ItButtonVariant};
use crate::data::{ItBadge, ItTone};
use crate::feedback::{ItSpinner, ItSpinnerSize};
use crate::util::join_classes;

/// Participant role driving accent stripe, icon, and label semantics in orchestration views.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItAgentRole {
    #[default]
    User,
    Assistant,
    Worker,
    Orchestrator,
    System,
}

impl ItAgentRole {
    pub(crate) const fn icon(self) -> IconId {
        match self {
            Self::User => IconId::Users,
            Self::Assistant => IconId::Sparkles,
            Self::Worker => IconId::Bot,
            Self::Orchestrator => IconId::Activity,
            Self::System => IconId::Info,
        }
    }

    pub(crate) const fn message_class(self) -> &'static str {
        match self {
            Self::User => "is-role-user",
            Self::Assistant => "is-role-assistant",
            Self::Worker => "is-role-worker",
            Self::Orchestrator => "is-role-orchestrator",
            Self::System => "is-role-system",
        }
    }

    pub(crate) const fn badge_tone(self) -> ItTone {
        match self {
            Self::User => ItTone::Accent,
            Self::Assistant => ItTone::Info,
            Self::Worker => ItTone::Safe,
            Self::Orchestrator => ItTone::Accent,
            Self::System => ItTone::Neutral,
        }
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::User => "User",
            Self::Assistant => "Assistant",
            Self::Worker => "Worker",
            Self::Orchestrator => "Orchestrator",
            Self::System => "System",
        }
    }
}

/// High-level loop phase rendered by [`ItTurnStatusBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItTurnPhaseState {
    #[default]
    Idle,
    Thinking,
    Streaming,
    Building,
    Testing,
    Committing,
    Paused,
    Stopping,
    Complete,
    Faulted,
}

impl ItTurnPhaseState {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Idle => "",
            Self::Thinking => "is-thinking",
            Self::Streaming => "is-streaming",
            Self::Building => "is-building",
            Self::Testing => "is-testing",
            Self::Committing => "is-committing",
            Self::Paused => "is-paused",
            Self::Stopping => "is-stopping",
            Self::Complete => "is-complete",
            Self::Faulted => "is-faulted",
        }
    }

    const fn tone(self) -> ItTone {
        match self {
            Self::Idle => ItTone::Muted,
            Self::Thinking | Self::Streaming => ItTone::Accent,
            Self::Building | Self::Testing | Self::Committing => ItTone::Info,
            Self::Paused => ItTone::Warn,
            Self::Stopping | Self::Faulted => ItTone::Danger,
            Self::Complete => ItTone::Safe,
        }
    }

    const fn is_active_spinner(self) -> bool {
        matches!(
            self,
            Self::Thinking
                | Self::Streaming
                | Self::Building
                | Self::Testing
                | Self::Committing
                | Self::Stopping
        )
    }
}

fn format_elapsed(secs: u64) -> String {
    let mins = secs / 60;
    let rem = secs % 60;
    format!("{mins:02}:{rem:02}")
}

/// Sticky or inline single-row telemetry bar displaying turn owner, phase, elapsed time, and Stop.
#[component]
pub fn ItTurnStatusBar(
    #[props(default)] active_role: ItAgentRole,
    #[props(optional, into)] role_label: Option<String>,
    #[props(optional)] role_icon: Option<IconId>,
    #[props(default)] state: ItTurnPhaseState,
    #[props(into)] status_label: String,
    #[props(optional, into)] detail: Option<String>,
    #[props(optional)] elapsed_secs: Option<u64>,
    #[props(optional)] cycle_current: Option<u32>,
    #[props(optional)] cycle_max: Option<u32>,
    #[props(default)] can_stop: bool,
    #[props(default)] stopping: bool,
    #[props(default)] can_resume: bool,
    #[props(default)] compact: bool,
    #[props(optional)] on_stop: Option<EventHandler<()>>,
    #[props(optional)] on_resume: Option<EventHandler<()>>,
    #[props(optional)] actions: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(
        &[
            "it-turn-bar",
            state.class_name(),
            if compact { "is-compact" } else { "" },
        ],
        class.as_deref(),
    );
    let show_spinner = state.is_active_spinner() || stopping;
    let display_role = role_label
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| active_role.label());
    let display_icon = role_icon.unwrap_or_else(|| active_role.icon());
    let elapsed_text = elapsed_secs.map(format_elapsed);
    let cycle_text = match (cycle_current, cycle_max) {
        (Some(cur), Some(max)) => Some(format!("{cur}/{max}")),
        (Some(cur), None) => Some(cur.to_string()),
        _ => None,
    };

    rsx! {
        div {
            class: "{classes}",
            role: "region",
            aria_label: "Turn status",
            "data-it-density": compact.then_some("compact"),
            div { class: "it-turn-bar-main",
                ItBadge { tone: active_role.badge_tone(), leading_icon: display_icon,
                    "{display_role}"
                }
                if show_spinner {
                    ItSpinner { size: ItSpinnerSize::Sm, decorative: true }
                }
                span { role: "status", "{status_label}" }
                if let Some(ref extra) = detail {
                    span { class: "it-turn-bar-meta", "{extra}" }
                }
            }
            div { class: "it-turn-bar-meta",
                if let Some(ref t) = elapsed_text {
                    ItBadge { tone: ItTone::Neutral, leading_icon: IconId::Clock, numeric: true,
                        "{t}"
                    }
                }
                if let Some(ref c) = cycle_text {
                    ItBadge { tone: state.tone(), numeric: true, "Cycle {c}" }
                }
            }
            if can_resume || can_stop || stopping || actions.is_some() {
                div { class: "it-turn-bar-actions",
                    if let Some(action_nodes) = actions {
                        {action_nodes}
                    }
                    if can_resume {
                        ItButton {
                            variant: ItButtonVariant::Primary,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Play,
                            onclick: move |_| {
                                if let Some(handler) = &on_resume {
                                    handler.call(());
                                }
                            },
                            "Resume"
                        }
                    }
                    if can_stop || stopping {
                        ItButton {
                            variant: ItButtonVariant::Danger,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Stop,
                            loading: stopping,
                            onclick: move |_| {
                                if !stopping && let Some(handler) = &on_stop {
                                    handler.call(());
                                }
                            },
                            if stopping { "Stopping" } else { "Stop" }
                        }
                    }
                }
            }
        }
    }
}
