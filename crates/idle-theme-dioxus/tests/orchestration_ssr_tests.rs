//! Headless `dioxus-ssr` and keyboard-navigation tests for the 8 orchestration components.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use idle_theme_core::{AppearanceMode, Density, ThemeConfig};
use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES};
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn strip_style_blocks(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<style") {
        out.push_str(&rest[..start]);
        if let Some(end_rel) = rest[start..].find("</style>") {
            rest = &rest[start + end_rel + "</style>".len()..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn assert_orchestration_html_contract(label: &str, html: &str) {
    let body = strip_style_blocks(html);
    assert!(!body.contains(" title="), "{label}: native title= found");
    assert!(!body.contains("<title"), "{label}: native <title> found");
    assert!(
        !body.contains("backdrop-filter"),
        "{label}: Plane 1 orchestration component must not emit backdrop-filter"
    );

    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    let mut rest = body.as_str();
    while let Some(pos) = rest.find("class=\"") {
        let after = &rest[pos + "class=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        for tok in after[..end].split_whitespace() {
            if tok.starts_with("it-") {
                assert!(
                    defined.contains(tok),
                    "{label}: unregistered class '.{tok}'"
                );
                let sel = format!(".{tok}");
                assert!(
                    BASE_BUNDLE_CSS.contains(&sel),
                    "{label}: class '.{tok}' missing from BASE_BUNDLE_CSS"
                );
            }
        }
        rest = &after[end + 1..];
    }

    let mut srest = body.as_str();
    while let Some(pos) = srest.find("style=\"") {
        let after = &srest[pos + "style=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        assert!(
            !after[..end].to_ascii_lowercase().contains("px"),
            "{label}: inline px style found: {}",
            &after[..end]
        );
        srest = &after[end + 1..];
    }

    let bytes = body.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'#' {
            let hex_len = bytes[i + 1..]
                .iter()
                .take_while(|c| c.is_ascii_hexdigit())
                .count();
            assert!(
                !matches!(hex_len, 3 | 4 | 6 | 8),
                "{label}: raw #hex color literal found"
            );
        }
    }
}

struct ShowcaseData {
    steps: Vec<ItPhaseStep>,
    msg_attachments: Vec<ItMessageAttachment>,
    composer_attachments: Vec<ItComposerAttachment>,
    details: Vec<ItBlockingDetailItem>,
    repos: Vec<ItPinnedRepoItem>,
}

fn sample_orchestration_data() -> ShowcaseData {
    let steps = vec![
        ItPhaseStep {
            id: "phase-0".to_string(),
            label: "Phase 0".to_string(),
            status: ItPhaseStepStatus::Passed,
            subtitle: Some("Specs signed off".to_string()),
            cycle_count: Some(1),
        },
        ItPhaseStep {
            id: "phase-1".to_string(),
            label: "Phase 1".to_string(),
            status: ItPhaseStepStatus::Active,
            subtitle: Some("idle-theme v0.2.0".to_string()),
            cycle_count: Some(2),
        },
        ItPhaseStep {
            id: "phase-2".to_string(),
            label: "Phase 2".to_string(),
            status: ItPhaseStepStatus::Pending,
            subtitle: None,
            cycle_count: None,
        },
    ];
    let msg_attachments = vec![ItMessageAttachment {
        id: "att-1".to_string(),
        label: "clip.mp4".to_string(),
        kind_label: "MP4".to_string(),
        size_label: Some("3.2 MB".to_string()),
        icon: IconId::Video,
    }];
    let composer_attachments = vec![
        ItComposerAttachment {
            id: "c-1".to_string(),
            label: "diff.patch".to_string(),
            size_label: Some("18 KB".to_string()),
            icon: IconId::Paperclip,
            uploading: false,
        },
        ItComposerAttachment {
            id: "c-2".to_string(),
            label: "qa.mp4".to_string(),
            size_label: None,
            icon: IconId::Video,
            uploading: true,
        },
    ];
    let details = vec![ItBlockingDetailItem {
        key: "PID 4210".to_string(),
        value: "example-app.exe".to_string(),
        secondary: Some("RestartManagerLock".to_string()),
    }];
    let repos = vec![
        ItPinnedRepoItem {
            id: "r1".to_string(),
            name: "idle-theme".to_string(),
            path_hint: "projects/idle-theme".to_string(),
            branch: Some("main".to_string()),
            pinned: true,
            active_phase_label: Some("P1".to_string()),
            health: ItRepoHealthTone::Busy,
        },
        ItPinnedRepoItem {
            id: "r2".to_string(),
            name: "idle-orchestration".to_string(),
            path_hint: "projects/idle-orchestration".to_string(),
            branch: None,
            pinned: false,
            active_phase_label: None,
            health: ItRepoHealthTone::Ready,
        },
    ];
    ShowcaseData {
        steps,
        msg_attachments,
        composer_attachments,
        details,
        repos,
    }
}

fn orchestration_showcase_app() -> Element {
    let ShowcaseData {
        steps,
        msg_attachments,
        composer_attachments,
        details,
        repos,
    } = sample_orchestration_data();

    rsx! {
        ItThemeProvider {
            ItRepoPinSidebar {
                repos: repos,
                active_repo_id: "r1".to_string(),
                on_select_repo: move |_| {},
                on_toggle_pin: move |_| {},
                on_add_repo: move |_| {},
                on_toggle_collapse: move |_| {},
            }
            ItTurnStatusBar {
                active_role: ItAgentRole::Worker,
                role_label: "Builder".to_string(),
                state: ItTurnPhaseState::Building,
                status_label: "Building workspace".to_string(),
                detail: "via local MCP".to_string(),
                elapsed_secs: 75,
                cycle_current: 2,
                cycle_max: 8,
                can_stop: true,
                can_resume: true,
                on_stop: move |_| {},
                on_resume: move |_| {},
            }
            ItPhasePipeline {
                steps: steps,
                active_id: "phase-1".to_string(),
                on_select: move |_| {},
            }
            ItBlockingNotice {
                severity: ItBlockingSeverity::Warn,
                heading: "Target app running".to_string(),
                message: "Close the target executable before deploying.".to_string(),
                details: details,
                polling: true,
                primary_label: "Resume".to_string(),
                secondary_label: "Override".to_string(),
                on_primary: move |_| {},
                on_secondary: move |_| {},
            }
            ItConversationTimeline {
                show_jump_to_latest: true,
                unseen_count: 3,
                on_jump_to_latest: move |_| {},
                ItAgentMessage {
                    role: ItAgentRole::Assistant,
                    author_label: "Planner".to_string(),
                    model_label: "Thinking High".to_string(),
                    timestamp: "12:04".to_string(),
                    status: ItMessageStatus::Streaming,
                    routing: ItRoutingBadge {
                        target: "WORKER".to_string(),
                        summary: "Proceed with Phase 1".to_string(),
                        tone: ItTone::Safe,
                    },
                    attachments: msg_attachments,
                    raw_details: rsx! { span { "raw envelope" } },
                    on_copy: move |_| {},
                    on_open_attachment: move |_| {},
                    p { "Review complete." }
                }
            }
            ItVideoClipPreview {
                heading: "Home View QA".to_string(),
                media_src: "clip.mp4".to_string(),
                duration_label: "00:14".to_string(),
                resolution_label: "1280x720".to_string(),
                file_size_label: "3.2 MB".to_string(),
                upload_state: ItClipUploadState::Uploaded,
                on_upload: move |_| {},
                on_open_external: move |_| {},
                on_expand: move |_| {},
            }
            ItPromptComposer {
                value: "Ship Phase 1".to_string(),
                attachments: composer_attachments,
                can_attach: true,
                hint: "Ctrl+Enter to send".to_string(),
                on_submit: move |_| {},
                on_attach: move |_| {},
                on_remove_attachment: move |_| {},
            }
        }
    }
}

#[test]
fn ssr_all_eight_orchestration_components_render_and_pass_contract() {
    let html = render_ssr(orchestration_showcase_app);
    let body = strip_style_blocks(&html);
    for marker in [
        "it-repo-sidebar",
        "it-repo-sidebar-head",
        "it-repo-row",
        "it-repo-row-main",
        "it-repo-row-copy",
        "it-repo-row-name",
        "it-tooltip-wrap",
        "data-it-icon=\"folder-git\"",
        "data-it-icon=\"git-branch\"",
        "it-turn-bar is-building",
        "role=\"region\" aria-label=\"Turn status\"",
        "Builder",
        "<span role=\"status\">Building workspace</span>",
        "01:15",
        "Cycle 2/8",
        "it-pipeline",
        "it-pipeline-step",
        "it-pipeline-sub",
        "aria-current=\"step\"",
        "it-pipeline-connector",
        "it-blocking-notice is-warn",
        "it-blocking-identity",
        "it-blocking-body",
        "it-blocking-secondary",
        "role=\"region\" aria-label=\"Target app running\"",
        "RestartManagerLock",
        "it-timeline",
        "role=\"log\"",
        "it-timeline-jump-btn",
        "it-msg is-role-assistant is-streaming",
        "WORKER",
        "it-clip-preview",
        "<video",
        "data-it-icon=\"video\"",
        "data-it-icon=\"maximize\"",
        "it-composer",
        "it-composer-hint",
        "data-it-icon=\"paperclip\"",
        "it-composer-attachments",
    ] {
        assert!(body.contains(marker), "missing marker: {marker}");
    }
    let bar_start = body
        .find("class=\"it-turn-bar is-building\"")
        .expect("missing ItTurnStatusBar root");
    let bar_end = body[bar_start..]
        .find("<ol class=\"it-pipeline\"")
        .map(|rel| bar_start + rel)
        .expect("missing ItPhasePipeline after ItTurnStatusBar");
    let bar_slice = &body[bar_start..bar_end];
    assert_eq!(
        bar_slice.matches("role=\"status\"").count(),
        1,
        "ItTurnStatusBar must not nest spinner role=status inside outer live region"
    );
    assert_orchestration_html_contract("orchestration-showcase", &html);
}

#[test]
fn ssr_fallback_states_collapsed_sidebar_busy_composer_and_light_compact() {
    fn fallback_app() -> Element {
        let cfg = ThemeConfig {
            appearance: AppearanceMode::Light,
            density: Density::Compact,
            ..ThemeConfig::default()
        };
        let repos = vec![ItPinnedRepoItem {
            id: "r1".to_string(),
            name: "idle-theme".to_string(),
            path_hint: "projects/idle-theme".to_string(),
            branch: Some("main".to_string()),
            pinned: true,
            active_phase_label: None,
            health: ItRepoHealthTone::Error,
        }];
        rsx! {
            ItThemeProvider { config: cfg,
                ItRepoPinSidebar { repos: repos, collapsed: true }
                ItConversationTimeline {
                    jump_mode: ItTimelineJumpMode::PinnedPosition,
                    empty: rsx! { ItEmptyState { heading: "No messages".to_string() } },
                    span {}
                }
                ItVideoClipPreview {
                    heading: "Storyboard".to_string(),
                    media_src: "step-01.png".to_string(),
                    is_image_fallback: true,
                    upload_state: ItClipUploadState::UploadFailed,
                }
                ItBlockingNotice {
                    severity: ItBlockingSeverity::Danger,
                    heading: "Auth lost".to_string(),
                    message: "Sign in again.".to_string(),
                    polling: true,
                    live: true,
                }
                ItPromptComposer {
                    value: "".to_string(),
                    busy: true,
                    submit_mode: ItComposerSubmitMode::Enter,
                    on_stop: move |_| {},
                }
            }
        }
    }

    let html = render_ssr(fallback_app);
    let body = strip_style_blocks(&html);
    for marker in [
        "data-it-kind=\"light\"",
        "data-it-density=\"compact\"",
        "it-sidebar is-collapsed",
        "it-tooltip",
        "aria-label=\"idle-theme (main) — projects/idle-theme\"",
        "data-it-auto-scroll=\"false\"",
        "No messages",
        "<img",
        "PNG fallback",
        "Upload failed",
        "it-blocking-notice is-danger",
        "role=\"alert\"",
        "data-it-icon=\"stop\"",
    ] {
        assert!(body.contains(marker), "missing fallback marker: {marker}");
    }
    assert!(
        !body.contains("aria-live=\"assertive\""),
        "role=alert must not carry redundant aria-live=assertive"
    );
    assert!(
        !body.contains("role=\"status\""),
        "polling spinner inside live role=alert must be decorative"
    );
    assert_orchestration_html_contract("orchestration-fallback", &html);
}

#[test]
fn pipeline_roving_keyboard_navigation_wraps_horizontal_and_vertical() {
    let steps = vec![
        ItPhaseStep {
            id: "a".to_string(),
            label: "A".to_string(),
            status: ItPhaseStepStatus::Passed,
            subtitle: None,
            cycle_count: None,
        },
        ItPhaseStep {
            id: "b".to_string(),
            label: "B".to_string(),
            status: ItPhaseStepStatus::Active,
            subtitle: None,
            cycle_count: None,
        },
        ItPhaseStep {
            id: "c".to_string(),
            label: "C".to_string(),
            status: ItPhaseStepStatus::Pending,
            subtitle: None,
            cycle_count: None,
        },
    ];
    assert_eq!(
        next_enabled_phase_step_id(&steps, "a", &Key::ArrowRight, false),
        Some("b".to_string())
    );
    assert_eq!(
        next_enabled_phase_step_id(&steps, "c", &Key::ArrowRight, false),
        Some("a".to_string())
    );
    assert_eq!(
        next_enabled_phase_step_id(&steps, "a", &Key::ArrowLeft, false),
        Some("c".to_string())
    );
    assert_eq!(
        next_enabled_phase_step_id(&steps, "a", &Key::ArrowDown, true),
        Some("b".to_string())
    );
    assert_eq!(
        next_enabled_phase_step_id(&steps, "a", &Key::ArrowUp, true),
        Some("c".to_string())
    );
    assert_eq!(
        next_enabled_phase_step_id(&steps, "b", &Key::Home, false),
        Some("a".to_string())
    );
    assert_eq!(
        next_enabled_phase_step_id(&steps, "b", &Key::End, true),
        Some("c".to_string())
    );
    assert_eq!(
        next_enabled_phase_step_id(&steps, "a", &Key::ArrowDown, false),
        None
    );
}

#[test]
fn video_clip_preview_supports_custom_preview_and_empty_src_without_media_requests() {
    fn offline_app() -> Element {
        rsx! {
            ItThemeProvider {
                ItVideoClipPreview {
                    heading: "Offline Storyboard".to_string(),
                    duration_label: "00:12".to_string(),
                    resolution_label: "1280x720".to_string(),
                    preview: rsx! { div { "Offline preview stage" } },
                }
                ItVideoClipPreview {
                    heading: "Empty Clip".to_string(),
                    media_src: "   ".to_string(),
                    is_image_fallback: true,
                }
            }
        }
    }

    let html = render_ssr(offline_app);
    let body = strip_style_blocks(&html);
    for marker in [
        "it-clip-preview",
        "it-clip-stage",
        "it-clip-meta",
        "Offline preview stage",
        "No media attached",
    ] {
        assert!(body.contains(marker), "missing offline marker: {marker}");
    }
    for forbidden in ["<video", "<source", "<img", "PNG fallback"] {
        assert!(
            !body.contains(forbidden),
            "unexpected media tag/label in offline preview: {forbidden}"
        );
    }
    assert_orchestration_html_contract("clip-preview-offline", &html);
}
