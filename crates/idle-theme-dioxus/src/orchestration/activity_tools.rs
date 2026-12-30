//! Tool execution activity row (`ItToolActivityRow`) and turn heartbeat strip (`ItLiveHeartbeatStrip`).

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::data::{ItBadge, ItStatusDot, ItTone};
use crate::feedback::{ItSpinner, ItSpinnerSize};
use crate::icon::ItIcon;
use crate::util::join_classes;

/// Tool category determining the default icon rendered on [`ItToolActivityRow`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItToolKind {
    ReadFile,
    EditFile,
    RunCommand,
    McpVerify,
    VisualQa,
    Search,
    #[default]
    Generic,
}

impl ItToolKind {
    /// Returns the canonical [`IconId`] representing this tool category.
    #[must_use]
    pub const fn icon(self) -> IconId {
        match self {
            Self::ReadFile => IconId::ScrollText,
            Self::EditFile => IconId::Save,
            Self::RunCommand => IconId::Terminal,
            Self::McpVerify => IconId::ShieldCheck,
            Self::VisualQa => IconId::Video,
            Self::Search => IconId::Search,
            Self::Generic => IconId::Zap,
        }
    }

    /// Infers a tool category from a tool name (e.g. `"read_file"`, `"mcp_verify"`).
    #[must_use]
    pub fn from_tool_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            "read_file" | "view_file" | "read" => Self::ReadFile,
            "edit_file" | "write_file" | "patch" | "edit" => Self::EditFile,
            "run_command" | "shell" | "exec" | "bash" | "cargo" => Self::RunCommand,
            "mcp_verify" | "verify" | "lint" | "check" => Self::McpVerify,
            "visual_qa" | "screenshot" | "video_qa" | "capture" => Self::VisualQa,
            "search" | "grep" | "find_files" => Self::Search,
            _ => Self::Generic,
        }
    }
}

/// Execution lifecycle status for one [`ItToolActivityRow`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItToolStatus {
    #[default]
    Running,
    Done,
    Denied,
    Failed,
}

impl ItToolStatus {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Running => "is-running",
            Self::Done => "is-done",
            Self::Denied => "is-denied",
            Self::Failed => "is-failed",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Running => "Running",
            Self::Done => "Done",
            Self::Denied => "Denied",
            Self::Failed => "Failed",
        }
    }

    const fn tone(self) -> ItTone {
        match self {
            Self::Running => ItTone::Accent,
            Self::Done => ItTone::Safe,
            Self::Denied => ItTone::Warn,
            Self::Failed => ItTone::Danger,
        }
    }

    const fn icon(self) -> IconId {
        match self {
            Self::Running => IconId::Loader,
            Self::Done => IconId::Check,
            Self::Denied => IconId::Lock,
            Self::Failed => IconId::XCircle,
        }
    }
}

/// Optional added/removed line counts rendered as a compact diff badge on [`ItToolActivityRow`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ItFileDiffStat {
    /// Number of lines added.
    pub added: usize,
    /// Number of lines removed.
    pub removed: usize,
}

impl ItFileDiffStat {
    /// Creates a new line-diff summary.
    #[must_use]
    pub const fn new(added: usize, removed: usize) -> Self {
        Self { added, removed }
    }
}

/// Compact row or expandable disclosure card representing one live tool call.
#[component]
pub fn ItToolActivityRow(
    #[props(optional)] kind: Option<ItToolKind>,
    #[props(into)] tool_name: String,
    #[props(into)] summary: String,
    #[props(default)] status: ItToolStatus,
    #[props(optional)] diff: Option<ItFileDiffStat>,
    #[props(optional, into)] elapsed_label: Option<String>,
    #[props(default)] open: bool,
    #[props(optional)] details: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let resolved_kind = kind.unwrap_or_else(|| ItToolKind::from_tool_name(&tool_name));
    let expandable = details.is_some();
    let classes = join_classes(
        &[
            "it-tool-row",
            status.class_name(),
            if expandable { "is-expandable" } else { "" },
        ],
        class.as_deref(),
    );

    let head_inner = rsx! {
        span { class: "it-tool-row-main",
            ItIcon { id: resolved_kind.icon(), size: IconSize::Xs }
            span { class: "it-tool-row-name", "{tool_name}" }
            span { class: "it-tool-row-summary", "{summary}" }
        }
        span { class: "it-tool-row-meta",
            if let Some(stat) = diff {
                span { class: "it-tool-diff it-num",
                    span { class: "it-tool-diff-add", "+{stat.added}" }
                    span { "/" }
                    span { class: "it-tool-diff-del", "-{stat.removed}" }
                }
            }
            if let Some(ref elapsed) = elapsed_label {
                span { class: "it-agent-pane-readout it-num", "{elapsed}" }
            }
            ItBadge {
                tone: status.tone(),
                leading_icon: if matches!(status, ItToolStatus::Running) {
                    None
                } else {
                    Some(status.icon())
                },
                if matches!(status, ItToolStatus::Running) {
                    ItSpinner { size: ItSpinnerSize::Sm, decorative: true }
                }
                "{status.label()}"
            }
            if expandable {
                ItIcon {
                    id: IconId::ChevronRight,
                    size: IconSize::Xs,
                    class: "it-tool-row-chevron",
                }
            }
        }
    };

    if let Some(detail_el) = details {
        rsx! {
            details { class: "{classes}", open: open,
                summary { class: "it-tool-row-head",
                    {head_inner}
                }
                div { class: "it-tool-row-details",
                    {detail_el}
                }
            }
        }
    } else {
        rsx! {
            div { class: "{classes}",
                div { class: "it-tool-row-head",
                    {head_inner}
                }
            }
        }
    }
}

/// Formats elapsed seconds concisely (e.g. `3s`, `11m 42s`, `1h 05m`).
#[must_use]
pub fn format_duration_compact(secs: u64) -> String {
    if secs < 60 {
        format!("{secs}s")
    } else if secs < 3600 {
        let mins = secs / 60;
        let rem = secs % 60;
        format!("{mins}m {rem:02}s")
    } else {
        let hours = secs / 3600;
        let mins = (secs % 3600) / 60;
        format!("{hours}h {mins:02}m")
    }
}

/// Compact turn heartbeat strip showing live status, elapsed time, and last-activity age.
#[component]
pub fn ItLiveHeartbeatStrip(
    #[props(default = "Working".to_string(), into)] status_label: String,
    #[props(default = true)] active: bool,
    #[props(default = ItTone::Accent)] tone: ItTone,
    #[props(optional)] elapsed_secs: Option<u64>,
    #[props(optional)] last_activity_secs: Option<u64>,
    #[props(optional, into)] detail: Option<String>,
    #[props(default)] live: bool,
    #[props(optional)] actions: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let tone_cls = match tone {
        ItTone::Accent | ItTone::Info => "is-accent",
        ItTone::Safe => "is-safe",
        ItTone::Warn => "is-warn",
        ItTone::Danger => "is-danger",
        ItTone::Neutral | ItTone::Muted => "",
    };
    let classes = join_classes(&["it-heartbeat-strip", tone_cls], class.as_deref());
    let elapsed_txt = elapsed_secs.map(format_duration_compact);
    let last_txt =
        last_activity_secs.map(|s| format!("Last activity {} ago", format_duration_compact(s)));

    rsx! {
        div {
            class: "{classes}",
            role: if live { "status" } else { "region" },
            aria_label: (!live).then_some(status_label.clone()),
            aria_live: live.then_some("polite"),
            div { class: "it-heartbeat-main",
                ItStatusDot { tone: tone, pulse: active }
                span { class: "it-heartbeat-status", "{status_label}" }
                if let Some(ref elapsed) = elapsed_txt {
                    span { class: "it-heartbeat-sep", aria_hidden: "true", "\u{00B7}" }
                    span { class: "it-heartbeat-meta it-num", "{elapsed}" }
                }
                if let Some(ref last) = last_txt {
                    span { class: "it-heartbeat-sep", aria_hidden: "true", "\u{00B7}" }
                    span { class: "it-heartbeat-meta it-num", "{last}" }
                }
                if let Some(ref extra) = detail {
                    span { class: "it-heartbeat-sep", aria_hidden: "true", "\u{00B7}" }
                    span { class: "it-heartbeat-meta", "{extra}" }
                }
            }
            if let Some(action_nodes) = actions {
                div { class: "it-heartbeat-actions",
                    {action_nodes}
                }
            }
        }
    }
}
