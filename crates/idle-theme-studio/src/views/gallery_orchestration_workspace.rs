//! Interactive Studio showcase for two-row repo nav, dual-pane workspace, live activity feed,
//! composer target bar, and smart sticky auto-scroll primitives.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItAgentActivityStream, ItAgentMessage, ItAgentPaneHeader, ItAgentPaneStatus, ItAgentRole,
    ItAutoScrollPane, ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItCard,
    ItComposerTargetBar, ItComposerTargetOption, ItDeliveryReceipt, ItDualAgentWorkspace,
    ItFileDiffStat, ItIconButton, ItIconButtonVariant, ItLiveHeartbeatStrip, ItNavGroup,
    ItPaneAccent, ItPlanChecklist, ItPlanStep, ItPlanStepStatus, ItPromptComposer,
    ItRepoHealthTone, ItRepoNavItem, ItSegmented, ItSegmentedOption, ItSidebar, ItSwitch,
    ItThinkingBlock, ItTone, ItToolActivityRow, ItToolStatus, ItWorkspaceActivePane,
};
use idle_theme_icons::IconId;

use crate::views::gallery::GalleryControls;

/// Renders the two-row repo card and dual-pane live workspace showcases inside Gallery.
#[component]
pub fn OrchestrationWorkspaceShowcase(controls: GalleryControls) -> Element {
    rsx! {
        div { class: "studio-stack-md",
            RepoNavShowcaseCard { controls }
            DualWorkspaceShowcaseCard { controls }
        }
    }
}

#[component]
fn RepoNavShowcaseCard(controls: GalleryControls) -> Element {
    let mut wide = use_signal(|| false);
    let mut collapsed = use_signal(|| false);
    let mut active_repo = use_signal(|| "autonomous-orchestrator".to_string());
    let repos = [
        (
            "autonomous-orchestrator",
            "feat/dual-pane",
            Some(3),
            Some(5),
            ItRepoHealthTone::Busy,
            true,
        ),
        (
            "design-system-primitives-workspace",
            "main",
            Some(0),
            Some(8),
            ItRepoHealthTone::Ready,
            false,
        ),
        (
            "desktop-telemetry-client",
            "chore/polish",
            Some(1),
            Some(2),
            ItRepoHealthTone::Warn,
            false,
        ),
    ];

    rsx! {
        ItCard {
            heading: "ItRepoNavItem & Comfortable Sidebar Geometry (256px / 280px)".to_string(),
            actions: rsx! {
                ItSwitch {
                    checked: *wide.read(),
                    label: "Wide (280px)".to_string(),
                    on_toggle: move |val| wide.set(val),
                }
            },
            div { class: "studio-shell-preview",
                div { class: "studio-shell-preview-body",
                    ItSidebar {
                        wide: *wide.read(),
                        collapsed: *collapsed.read(),
                        aria_label: "Workspace repositories".to_string(),
                        on_toggle_collapse: move |_| {
                            let next = !*collapsed.read();
                            collapsed.set(next);
                        },
                        ItNavGroup { label: "Pinned".to_string(),
                            for (name, branch, dirty, runs, health, pinned) in repos {
                                {
                                    let is_active = *active_repo.read() == name;
                                    let pick_name = name.to_string();
                                    rsx! {
                                        ItRepoNavItem {
                                            key: "{name}",
                                            name: name.to_string(),
                                            health,
                                            active: is_active,
                                            disabled: controls.disabled,
                                            collapsed: *collapsed.read(),
                                            branch: branch.to_string(),
                                            dirty_count: dirty,
                                            run_count: runs,
                                            onclick: move |_| active_repo.set(pick_name.clone()),
                                            trailing: rsx! {
                                                ItIconButton {
                                                    icon: IconId::Pin,
                                                    aria_label: format!("Pin {name}"),
                                                    size: ItButtonSize::Sm,
                                                    variant: ItIconButtonVariant::Ghost,
                                                    active: pinned,
                                                    pressed: Some(pinned),
                                                    disabled: controls.disabled,
                                                }
                                            },
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div { class: "studio-shell-preview-main",
                        ItBadge { tone: ItTone::Accent, "Selected: {active_repo}" }
                        p { class: "it-settings-meta",
                            "Row 1 gives full horizontal width to the repository name. Row 2 wraps branch, dirty count, and .run pills cleanly beneath the title."
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DualWorkspaceShowcaseCard(controls: GalleryControls) -> Element {
    let mut active_pane_key = use_signal(|| "right".to_string());
    let mut target_id = use_signal(|| "worker".to_string());
    let mut prompt_text = use_signal(|| "Inspect the latest diff and verify contrast.".to_string());
    let mut prompt_reset_gen = use_signal(|| 0u64);
    let mut event_count = use_signal(|| 2usize);
    let mut preview_paused = use_signal(|| false);

    let spotlight = match active_pane_key.read().as_str() {
        "left" => ItWorkspaceActivePane::Left,
        "both" => ItWorkspaceActivePane::Both,
        "none" => ItWorkspaceActivePane::None,
        _ => ItWorkspaceActivePane::Right,
    };
    let events_now = *event_count.read();
    let paused_now = *preview_paused.read();

    let target_options = vec![
        ItComposerTargetOption {
            id: "planner".to_string(),
            label: "Planner Chat".to_string(),
            detail: Some("Direct message".to_string()),
            icon: Some(IconId::Sparkles),
            accent: ItPaneAccent::Primary,
            disabled: controls.disabled,
        },
        ItComposerTargetOption {
            id: "worker".to_string(),
            label: "Worker Stream".to_string(),
            detail: Some("Live execution".to_string()),
            icon: Some(IconId::Bot),
            accent: ItPaneAccent::Secondary,
            disabled: controls.disabled,
        },
        ItComposerTargetOption {
            id: "loop".to_string(),
            label: "Autonomous Loop".to_string(),
            detail: Some("-> Planner".to_string()),
            icon: Some(IconId::Repeat),
            accent: ItPaneAccent::Safe,
            disabled: controls.disabled,
        },
    ];
    let plan_steps = vec![
        ItPlanStep::new("s1", "Audit token contrast", ItPlanStepStatus::Completed),
        ItPlanStep {
            id: "s2".to_string(),
            title: "Build live workspace primitives".to_string(),
            status: ItPlanStepStatus::InProgress,
            detail: Some("Wiring smart auto-scroll pane".to_string()),
        },
        ItPlanStep::new("s3", "Export contract & verify", ItPlanStepStatus::Pending),
        ItPlanStep::new("s4", "Optional baseline diff", ItPlanStepStatus::Failed),
    ];

    rsx! {
        ItCard {
            heading: "ItDualAgentWorkspace, Activity Feed, Target Bar & ItAutoScrollPane".to_string(),
            div { class: "studio-stack-md",
                div { class: "studio-gallery-row",
                    ItSegmented {
                        options: vec![
                            seg("left", "Spotlight Left"),
                            seg("right", "Spotlight Right"),
                            seg("both", "Both"),
                            seg("none", "Calm"),
                        ],
                        value: active_pane_key.read().clone(),
                        size: ItButtonSize::Sm,
                        aria_label: "Spotlight pane".to_string(),
                        on_change: move |v: String| active_pane_key.set(v),
                    }
                    ItButton {
                        variant: ItButtonVariant::Default,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::Plus,
                        disabled: controls.disabled,
                        onclick: move |_| {
                            let next = *event_count.read() + 1;
                            event_count.set(next);
                        },
                        "Append live event"
                    }
                    ItSwitch {
                        checked: paused_now,
                        label: "Preview Jump Pill".to_string(),
                        on_toggle: move |val| preview_paused.set(val),
                    }
                }
                ItDualAgentWorkspace {
                    active_pane: spotlight,
                    left_label: "Planner Chat".to_string(),
                    right_label: "Worker Live Stream".to_string(),
                    status_bar: rsx! {
                        div { class: "it-workspace-status-group",
                            ItDeliveryReceipt {
                                label: "Sent to Reasoning Model".to_string(),
                                detail: "5/10 media".to_string(),
                                icon: IconId::Send,
                                tone: ItTone::Safe,
                            }
                            ItDeliveryReceipt {
                                label: "Fast Mode".to_string(),
                                icon: IconId::Zap,
                                tone: ItTone::Accent,
                            }
                        }
                        span { class: "it-workspace-status-text it-num", "Active session" }
                    },
                    left_header: rsx! {
                        ItAgentPaneHeader {
                            icon: IconId::Sparkles,
                            title: "Planner Chat".to_string(),
                            model_label: "Reasoning High".to_string(),
                            status: ItAgentPaneStatus::Waiting,
                            active: spotlight.is_left_active(),
                            accent: ItPaneAccent::Primary,
                            activity_readout: "2m 10s ago".to_string(),
                        }
                    },
                    left_pane: rsx! {
                        div { class: "studio-autoscroll-stage",
                            ItAutoScrollPane {
                                key: "planner-{paused_now}",
                                scroll_key: format!("planner-{events_now}"),
                                initial_paused: paused_now,
                                unseen_count: if paused_now { 2 } else { 0 },
                                aria_label: "Planner conversation".to_string(),
                                ItAgentMessage {
                                    role: ItAgentRole::Assistant,
                                    author_label: "Planner".to_string(),
                                    timestamp: "09:40".to_string(),
                                    p { "Please keep all new primitives on canonical tokens with logical CSS." }
                                }
                                ItAgentMessage {
                                    role: ItAgentRole::User,
                                    author_label: "Operator".to_string(),
                                    timestamp: "09:41".to_string(),
                                    p { "Proceed with the dual-pane workspace and sticky auto-scroll." }
                                }
                                for idx in 2..events_now {
                                    ItAgentMessage {
                                        key: "msg-{idx}",
                                        role: ItAgentRole::System,
                                        author_label: "Stream".to_string(),
                                        p { "Live update #{idx} appended to sticky scroll pane." }
                                    }
                                }
                            }
                        }
                    },
                    right_header: rsx! {
                        ItAgentPaneHeader {
                            icon: IconId::Bot,
                            title: "Worker Live Stream".to_string(),
                            model_label: "Execution Core".to_string(),
                            status: if controls.error {
                                ItAgentPaneStatus::Error
                            } else {
                                ItAgentPaneStatus::Working
                            },
                            active: spotlight.is_right_active(),
                            accent: ItPaneAccent::Secondary,
                            activity_readout: "11m 42s".to_string(),
                        }
                    },
                    right_pane: rsx! {
                        div { class: "studio-autoscroll-stage",
                            ItAutoScrollPane {
                                key: "worker-{paused_now}",
                                scroll_key: format!("worker-{events_now}"),
                                initial_paused: paused_now,
                                unseen_count: if paused_now { 3 } else { 0 },
                                aria_label: "Worker live activity".to_string(),
                                ItAgentActivityStream {
                                    ItThinkingBlock {
                                        streaming: !controls.error,
                                        open: true,
                                        elapsed_label: "8s".to_string(),
                                        token_label: "420 tok".to_string(),
                                        p { "Validating WCAG contrast ratios and keeping Plane 1 blur-free." }
                                    }
                                    ItPlanChecklist { heading: "Plan".to_string(), steps: plan_steps }
                                    ItToolActivityRow {
                                        tool_name: "read_file".to_string(),
                                        summary: "styles/workspace.css".to_string(),
                                        status: ItToolStatus::Done,
                                        elapsed_label: "14ms".to_string(),
                                    }
                                    ItToolActivityRow {
                                        tool_name: "edit_file".to_string(),
                                        summary: "src/orchestration/repo_nav.rs".to_string(),
                                        status: ItToolStatus::Done,
                                        diff: ItFileDiffStat::new(12, 4),
                                        open: false,
                                        details: rsx! { pre { "+ added two-row repo card layout" } },
                                    }
                                    ItToolActivityRow {
                                        tool_name: "run_command".to_string(),
                                        summary: "cargo xtask check".to_string(),
                                        status: if controls.error {
                                            ItToolStatus::Failed
                                        } else {
                                            ItToolStatus::Running
                                        },
                                    }
                                    ItToolActivityRow {
                                        tool_name: "mcp_verify".to_string(),
                                        summary: "guardrail audit".to_string(),
                                        status: ItToolStatus::Denied,
                                    }
                                    ItToolActivityRow {
                                        tool_name: "visual_qa".to_string(),
                                        summary: "dark and light capture".to_string(),
                                        status: ItToolStatus::Done,
                                    }
                                    ItLiveHeartbeatStrip {
                                        elapsed_secs: 702,
                                        last_activity_secs: 3,
                                        active: !controls.error,
                                        tone: if controls.error { ItTone::Danger } else { ItTone::Accent },
                                        status_label: if controls.error {
                                            "Attention needed".to_string()
                                        } else {
                                            "Working".to_string()
                                        },
                                    }
                                }
                            }
                        }
                    },
                    target_bar: rsx! {
                        ItComposerTargetBar {
                            options: target_options,
                            active_id: target_id.read().clone(),
                            on_select: move |id: String| target_id.set(id),
                        }
                    },
                    composer: rsx! {
                        ItPromptComposer {
                            value: prompt_text.read().clone(),
                            reset_gen: *prompt_reset_gen.read(),
                            busy: controls.loading,
                            disabled: controls.disabled,
                            hint: "Ctrl+Enter to send".to_string(),
                            oninput: move |evt: FormEvent| prompt_text.set(evt.value()),
                            on_submit: move |_| {
                                prompt_text.set(String::new());
                                let next_gen = prompt_reset_gen.read().wrapping_add(1);
                                prompt_reset_gen.set(next_gen);
                            },
                        }
                    },
                }
            }
        }
    }
}

fn seg(value: &str, label: &str) -> ItSegmentedOption {
    ItSegmentedOption {
        value: value.to_string(),
        label: label.to_string(),
        icon: None,
        disabled: false,
    }
}
