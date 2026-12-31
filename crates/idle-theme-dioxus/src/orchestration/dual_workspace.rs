//! Dual-pane orchestration workspace (`ItDualAgentWorkspace`) and pane header (`ItAgentPaneHeader`).

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::data::{ItBadge, ItStatusDot, ItTone};
use crate::icon::ItIcon;
use crate::util::join_classes;

/// Which collaborating agent pane currently holds spotlight focus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItWorkspaceActivePane {
    #[default]
    None,
    Left,
    Right,
    Both,
}

impl ItWorkspaceActivePane {
    /// Returns `true` when the left pane is spotlighted.
    #[must_use]
    pub const fn is_left_active(self) -> bool {
        matches!(self, Self::Left | Self::Both)
    }

    /// Returns `true` when the right pane is spotlighted.
    #[must_use]
    pub const fn is_right_active(self) -> bool {
        matches!(self, Self::Right | Self::Both)
    }
}

/// Live execution status pill rendered inside [`ItAgentPaneHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItAgentPaneStatus {
    #[default]
    Idle,
    Working,
    Waiting,
    Error,
}

impl ItAgentPaneStatus {
    /// Canonical human-readable status label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Working => "Working",
            Self::Waiting => "Waiting",
            Self::Error => "Error",
        }
    }

    pub(crate) const fn tone(self) -> ItTone {
        match self {
            Self::Idle => ItTone::Muted,
            Self::Working => ItTone::Accent,
            Self::Waiting => ItTone::Warn,
            Self::Error => ItTone::Danger,
        }
    }

    /// Returns `true` when the status represents active work in progress.
    #[must_use]
    pub const fn is_working(self) -> bool {
        matches!(self, Self::Working)
    }
}

/// Color-keyed accent channel linking a workspace pane to its composer target indicator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItPaneAccent {
    #[default]
    Primary,
    Secondary,
    Safe,
}

impl ItPaneAccent {
    pub(crate) const fn class_name(self) -> &'static str {
        match self {
            Self::Primary => "is-accent-primary",
            Self::Secondary => "is-accent-secondary",
            Self::Safe => "is-accent-safe",
        }
    }

    pub(crate) const fn tone(self) -> ItTone {
        match self {
            Self::Primary => ItTone::Accent,
            Self::Secondary => ItTone::Info,
            Self::Safe => ItTone::Safe,
        }
    }
}

/// Sticky header for one collaborating agent pane displaying icon, model, status, and readout.
#[component]
pub fn ItAgentPaneHeader(
    icon: IconId,
    #[props(into)] title: String,
    #[props(optional, into)] model_label: Option<String>,
    #[props(default)] status: ItAgentPaneStatus,
    #[props(default)] active: bool,
    #[props(default)] compact: bool,
    #[props(default)] accent: ItPaneAccent,
    #[props(optional, into)] activity_readout: Option<String>,
    #[props(optional)] actions: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(
        &[
            "it-agent-pane-head",
            accent.class_name(),
            if active { "is-active" } else { "" },
            if compact { "is-compact" } else { "" },
        ],
        class.as_deref(),
    );
    let dot_tone = if matches!(status, ItAgentPaneStatus::Error) {
        ItTone::Danger
    } else if active || status.is_working() {
        accent.tone()
    } else {
        status.tone()
    };
    let dot_pulse = (active && !matches!(status, ItAgentPaneStatus::Error)) || status.is_working();
    let status_tone = if status.is_working() {
        accent.tone()
    } else {
        status.tone()
    };

    rsx! {
        header {
            class: "{classes}",
            "data-it-density": compact.then_some("compact"),
            div { class: "it-agent-pane-identity",
                ItStatusDot { tone: dot_tone, pulse: dot_pulse }
                ItIcon { id: icon, size: IconSize::Sm }
                h3 { class: "it-agent-pane-title", "{title}" }
                if let Some(ref model) = model_label {
                    ItBadge { tone: accent.tone(), "{model}" }
                }
            }
            div { class: "it-agent-pane-meta",
                ItBadge {
                    tone: status_tone,
                    leading_dot: true,
                    pulse: status.is_working(),
                    "{status.label()}"
                }
                if let Some(ref readout) = activity_readout {
                    span { class: "it-agent-pane-readout it-num", "{readout}" }
                }
                if let Some(action_nodes) = actions {
                    {action_nodes}
                }
            }
        }
    }
}

/// Side-by-side dual-pane workspace with active spotlight ring and unified bottom composer dock.
#[component]
pub fn ItDualAgentWorkspace(
    #[props(default)] active_pane: ItWorkspaceActivePane,
    #[props(default = ItPaneAccent::Primary)] left_accent: ItPaneAccent,
    #[props(default = ItPaneAccent::Secondary)] right_accent: ItPaneAccent,
    #[props(default = "Left agent pane".to_string(), into)] left_label: String,
    #[props(default = "Right agent pane".to_string(), into)] right_label: String,
    #[props(optional)] status_bar: Option<Element>,
    #[props(optional)] left_header: Option<Element>,
    left_pane: Element,
    #[props(optional)] right_header: Option<Element>,
    right_pane: Element,
    #[props(optional)] target_bar: Option<Element>,
    #[props(optional)] composer: Option<Element>,
    #[props(default = "Dual-agent workspace".to_string(), into)] aria_label: String,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-dual-workspace"], class.as_deref());
    let left_active = active_pane.is_left_active();
    let right_active = active_pane.is_right_active();
    let any_active = left_active || right_active;
    let left_cls = join_classes(
        &[
            "it-dual-pane",
            left_accent.class_name(),
            if left_active {
                "is-spotlight"
            } else if any_active {
                "is-calm"
            } else {
                ""
            },
        ],
        None,
    );
    let right_cls = join_classes(
        &[
            "it-dual-pane",
            right_accent.class_name(),
            if right_active {
                "is-spotlight"
            } else if any_active {
                "is-calm"
            } else {
                ""
            },
        ],
        None,
    );
    let has_dock = target_bar.is_some() || composer.is_some();

    rsx! {
        div { class: "{classes}", role: "region", aria_label: "{aria_label}",
            if let Some(bar) = status_bar {
                div { class: "it-workspace-status-bar", "data-it-density": "compact",
                    {bar}
                }
            }
            div { class: "it-dual-workspace-panes",
                section {
                    class: "{left_cls}",
                    aria_label: "{left_label}",
                    "data-it-spotlight": left_active.then_some("true"),
                    if let Some(hdr) = left_header {
                        {hdr}
                    }
                    div { class: "it-dual-pane-body",
                        {left_pane}
                    }
                }
                section {
                    class: "{right_cls}",
                    aria_label: "{right_label}",
                    "data-it-spotlight": right_active.then_some("true"),
                    if let Some(hdr) = right_header {
                        {hdr}
                    }
                    div { class: "it-dual-pane-body",
                        {right_pane}
                    }
                }
            }
            if has_dock {
                div { class: "it-dual-workspace-dock",
                    if let Some(bar) = target_bar {
                        {bar}
                    }
                    if let Some(comp) = composer {
                        {comp}
                    }
                }
            }
        }
    }
}
