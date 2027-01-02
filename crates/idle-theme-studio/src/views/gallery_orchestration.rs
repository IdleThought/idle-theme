//! Interactive gallery showcase for agent and workflow primitives.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItAgentMessage, ItAgentRole, ItBadge, ItBlockingDetailItem, ItBlockingNotice,
    ItBlockingSeverity, ItCard, ItClipUploadState, ItComposerAttachment, ItComposerSubmitMode,
    ItConversationTimeline, ItIcon, ItMessageAttachment, ItMessageStatus, ItPanel, ItPhasePipeline,
    ItPhaseStep, ItPhaseStepStatus, ItPinnedRepoItem, ItPromptComposer, ItRepoHealthTone,
    ItRepoPinSidebar, ItRoutingBadge, ItSplitLayout, ItSplitPane, ItStatusDot, ItTone,
    ItTurnPhaseState, ItTurnStatusBar, ItVideoClipPreview,
};
use idle_theme_icons::{IconId, IconSize};

use crate::views::gallery::GalleryControls;
use crate::views::gallery_orchestration_rich::OrchestrationRichShowcase;
use crate::views::gallery_orchestration_workspace::OrchestrationWorkspaceShowcase;

/// Interactive specimen section covering all agent and workflow components.
#[component]
pub fn AgentWorkflowsSection(controls: GalleryControls) -> Element {
    let mut active_step = use_signal(|| "implement".to_string());
    let mut active_repo = use_signal(|| "repo-a".to_string());
    let mut prompt_text = use_signal(|| "Summarize the verification pass.".to_string());
    let mut sidebar_collapsed = use_signal(|| false);

    let steps = vec![
        ItPhaseStep {
            id: "plan".to_string(),
            label: "Plan".to_string(),
            status: ItPhaseStepStatus::Passed,
            subtitle: Some("Scope locked".to_string()),
            cycle_count: Some(1),
        },
        ItPhaseStep {
            id: "implement".to_string(),
            label: "Implement".to_string(),
            status: ItPhaseStepStatus::Active,
            subtitle: Some("Applying edits".to_string()),
            cycle_count: Some(2),
        },
        ItPhaseStep {
            id: "verify".to_string(),
            label: "Verify".to_string(),
            status: ItPhaseStepStatus::Pending,
            subtitle: Some("Tests & lint".to_string()),
            cycle_count: None,
        },
    ];
    let details = vec![ItBlockingDetailItem {
        key: "PID 4210".to_string(),
        value: "example-app.exe".to_string(),
        secondary: Some("Lock active".to_string()),
    }];
    let repos = vec![
        ItPinnedRepoItem {
            id: "repo-a".to_string(),
            name: "design-system".to_string(),
            path_hint: "workspace/design-system".to_string(),
            branch: Some("main".to_string()),
            pinned: true,
            active_phase_label: Some("P2".to_string()),
            health: ItRepoHealthTone::Busy,
        },
        ItPinnedRepoItem {
            id: "repo-b".to_string(),
            name: "desktop-app".to_string(),
            path_hint: "workspace/desktop-app".to_string(),
            branch: Some("feat/polish".to_string()),
            pinned: false,
            active_phase_label: None,
            health: ItRepoHealthTone::Ready,
        },
    ];
    let msg_attachments = vec![ItMessageAttachment {
        id: "clip-1".to_string(),
        label: "preview.mp4".to_string(),
        kind_label: "MP4".to_string(),
        size_label: Some("2.4 MiB".to_string()),
        icon: IconId::Video,
    }];
    let composer_attachments = vec![ItComposerAttachment {
        id: "att-1".to_string(),
        label: "diff.patch".to_string(),
        size_label: Some("14 KiB".to_string()),
        icon: IconId::Paperclip,
        uploading: false,
    }];

    rsx! {
        ItPanel {
            heading: "Agent & Workflows".to_string(),
            description: "App-agnostic turn status bar, milestone pipeline, blocking notices, repo sidebar, transcript cards, clip preview, and composer.".to_string(),
            actions: rsx! {
                ItBadge { tone: ItTone::Accent, "24 primitives" }
            },
            ItCard { heading: "ItTurnStatusBar, ItPhasePipeline & ItBlockingNotice".to_string(),
                div { class: "studio-stack-md",
                    ItTurnStatusBar {
                        active_role: ItAgentRole::Worker,
                        role_label: "Builder".to_string(),
                        state: if controls.loading {
                            ItTurnPhaseState::Streaming
                        } else if controls.error {
                            ItTurnPhaseState::Faulted
                        } else {
                            ItTurnPhaseState::Building
                        },
                        status_label: "Verifying workspace changes".to_string(),
                        detail: "Local runner".to_string(),
                        elapsed_secs: 42,
                        cycle_current: 2,
                        cycle_max: 6,
                        can_stop: true,
                        can_resume: true,
                    }
                    ItPhasePipeline {
                        steps,
                        active_id: active_step.read().clone(),
                        on_select: move |id: String| active_step.set(id),
                    }
                    ItBlockingNotice {
                        severity: if controls.error {
                            ItBlockingSeverity::Danger
                        } else {
                            ItBlockingSeverity::Warn
                        },
                        heading: "Target executable running".to_string(),
                        message: "Close the running process before staging a new build.".to_string(),
                        details,
                        polling: controls.loading,
                        primary_label: "Re-check".to_string(),
                        primary_disabled: controls.disabled,
                        secondary_label: "Configure".to_string(),
                    }
                }
            }
            ItSplitPane {
                layout: ItSplitLayout::Equal,
                primary: rsx! {
                    ItCard { heading: "ItRepoPinSidebar & ItVideoClipPreview".to_string(),
                        div { class: "studio-stack-md",
                            div { class: "studio-shell-preview",
                                div { class: "studio-shell-preview-body",
                                    ItRepoPinSidebar {
                                        repos,
                                        active_repo_id: active_repo.read().clone(),
                                        collapsed: *sidebar_collapsed.read(),
                                        on_select_repo: move |id: String| active_repo.set(id),
                                        on_toggle_pin: move |_| {},
                                        on_add_repo: move |_| {},
                                        on_toggle_collapse: move |_| {
                                            let next = !*sidebar_collapsed.read();
                                            sidebar_collapsed.set(next);
                                        },
                                    }
                                    div { class: "studio-shell-preview-main",
                                        ItBadge { tone: ItTone::Accent, "Selected: {active_repo}" }
                                        p { class: "it-settings-meta",
                                            "Two-row layout with full readable names and top-end pin action."
                                        }
                                    }
                                }
                            }
                            ItVideoClipPreview {
                                heading: "Capture Storyboard".to_string(),
                                duration_label: "00:12".to_string(),
                                resolution_label: "1280x720".to_string(),
                                file_size_label: "480 KiB".to_string(),
                                upload_state: if controls.error {
                                    ItClipUploadState::UploadFailed
                                } else {
                                    ItClipUploadState::LocalOnly
                                },
                                preview: rsx! {
                                    div { class: "studio-media-viewport",
                                        div { class: "studio-meta-row",
                                            ItIcon { id: IconId::Video, size: IconSize::Lg }
                                            ItStatusDot {
                                                tone: if controls.error {
                                                    ItTone::Danger
                                                } else {
                                                    ItTone::Safe
                                                },
                                                pulse: !controls.error,
                                            }
                                        }
                                        div { class: "studio-meta-row",
                                            ItBadge { tone: ItTone::Neutral, "data-it-glass=\"crisp\"" }
                                            ItBadge {
                                                tone: if controls.error {
                                                    ItTone::Danger
                                                } else {
                                                    ItTone::Accent
                                                },
                                                "Offline preview"
                                            }
                                        }
                                        span { class: "it-settings-meta",
                                            "Zero-network storyboard viewport inside ItVideoClipPreview (0px blur)."
                                        }
                                    }
                                },
                            }
                        }
                    }
                },
                secondary: rsx! {
                    ItCard { heading: "ItConversationTimeline, ItAgentMessage & ItPromptComposer".to_string(),
                        div { class: "studio-stack-md",
                            ItConversationTimeline {
                                show_jump_to_latest: true,
                                unseen_count: 1,
                                ItAgentMessage {
                                    role: ItAgentRole::Assistant,
                                    author_label: "Planner".to_string(),
                                    model_label: "Review".to_string(),
                                    timestamp: "09:12".to_string(),
                                    status: if controls.error {
                                        ItMessageStatus::Error
                                    } else {
                                        ItMessageStatus::Complete
                                    },
                                    routing: ItRoutingBadge {
                                        target: "NEXT: WORKER".to_string(),
                                        summary: "Apply the visual polish stylesheet.".to_string(),
                                        tone: ItTone::Accent,
                                    },
                                    attachments: msg_attachments,
                                    raw_details: rsx! { span { "raw payload preview" } },
                                    on_copy: move |_| {},
                                    p { "Curved borders, optical cap trimming, and generalized role tokens are ready." }
                                }
                                ItAgentMessage {
                                    role: ItAgentRole::Worker,
                                    author_label: "Builder".to_string(),
                                    model_label: "Execution".to_string(),
                                    timestamp: "09:14".to_string(),
                                    status: if controls.loading {
                                        ItMessageStatus::Streaming
                                    } else {
                                        ItMessageStatus::Complete
                                    },
                                    p { "Running formatting, clippy, and determinism verification." }
                                }
                            }
                            ItPromptComposer {
                                value: prompt_text.read().clone(),
                                attachments: composer_attachments,
                                submit_mode: ItComposerSubmitMode::CtrlEnter,
                                busy: controls.loading,
                                disabled: controls.disabled,
                                can_attach: true,
                                hint: "Ctrl+Enter to send".to_string(),
                                oninput: move |evt: FormEvent| prompt_text.set(evt.value()),
                            }
                        }
                    }
                },
            }
            OrchestrationWorkspaceShowcase { controls }
            OrchestrationRichShowcase { controls }
        }
    }
}
