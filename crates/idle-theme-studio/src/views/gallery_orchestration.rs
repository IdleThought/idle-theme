//! Interactive gallery showcase for all 20 Agent & Workflows manifest primitives.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItAgentMessage, ItAgentRole, ItAutoScrollPane, ItBadge, ItBlockingDetailItem, ItBlockingNotice,
    ItBlockingSeverity, ItCard, ItCardVariant, ItClipUploadState, ItComposerAttachment,
    ItComposerSubmitMode, ItIcon, ItMessageAttachment, ItMessageStatus, ItPhasePipeline,
    ItPhaseStep, ItPhaseStepStatus, ItPromptComposer, ItRoutingBadge, ItSplitLayout, ItSplitPane,
    ItStatusDot, ItTone, ItTurnPhaseState, ItTurnStatusBar, ItVideoClipPreview,
};
use idle_theme_icons::{IconId, IconSize};

use crate::views::gallery::GalleryControls;
use crate::views::gallery_orchestration_rich::OrchestrationRichShowcase;
use crate::views::gallery_orchestration_workspace::OrchestrationWorkspaceShowcase;

/// Interactive specimen section covering all 20 Agent & Workflows components.
#[component]
pub fn AgentWorkflowsSection(controls: GalleryControls) -> Element {
    let mut active_step = use_signal(|| "implement".to_string());
    let mut prompt_text = use_signal(|| "Summarize the verification pass.".to_string());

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
        ItCard {
            variant: ItCardVariant::Plain,
            heading: "Agent & Workflows".to_string(),
            subtitle: "App-agnostic turn status bar, milestone pipeline, blocking notices, repo nav cards, dual-pane workspace, activity stream, clip preview, attachments, and composer.".to_string(),
            actions: rsx! {
                ItBadge { tone: ItTone::Accent, "20 primitives" }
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
                    ItCard { heading: "ItVideoClipPreview".to_string(),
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
                },
                secondary: rsx! {
                    ItCard { heading: "ItAutoScrollPane, ItAgentMessage & ItPromptComposer".to_string(),
                        div { class: "studio-stack-md",
                            div { class: "studio-autoscroll-stage",
                                ItAutoScrollPane {
                                    scroll_key: "agent-overview-2".to_string(),
                                    aria_label: "Conversation transcript".to_string(),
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
