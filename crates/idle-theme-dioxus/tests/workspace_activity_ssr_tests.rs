//! Headless `dioxus-ssr` and logic tests for dual-pane workspace, live activity, auto-scroll,
//! and readable two-row repo navigation primitives.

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

fn assert_workspace_html_contract(label: &str, html: &str) {
    let body = strip_style_blocks(html);
    assert!(!body.contains(" title="), "{label}: native title= found");
    assert!(!body.contains("<title"), "{label}: native <title> found");
    assert!(
        !body.contains("backdrop-filter"),
        "{label}: Plane 1 workspace primitives must not emit backdrop-filter"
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
}

fn sample_target_options() -> Vec<ItComposerTargetOption> {
    vec![
        ItComposerTargetOption {
            id: "planner".to_string(),
            label: "Planner Chat".to_string(),
            detail: Some("Direct message".to_string()),
            icon: Some(IconId::Sparkles),
            accent: ItPaneAccent::Primary,
            disabled: false,
        },
        ItComposerTargetOption {
            id: "worker".to_string(),
            label: "Worker Stream".to_string(),
            detail: None,
            icon: Some(IconId::Bot),
            accent: ItPaneAccent::Secondary,
            disabled: false,
        },
        ItComposerTargetOption {
            id: "loop".to_string(),
            label: "Autonomous Loop".to_string(),
            detail: Some("-> Planner".to_string()),
            icon: Some(IconId::Repeat),
            accent: ItPaneAccent::Safe,
            disabled: false,
        },
    ]
}

fn right_activity_pane() -> Element {
    let plan_steps = vec![
        ItPlanStep::new("p1", "Inspect crate structure", ItPlanStepStatus::Completed),
        ItPlanStep {
            id: "p2".to_string(),
            title: "Build workspace primitives".to_string(),
            status: ItPlanStepStatus::InProgress,
            detail: Some("Adding CSS and Dioxus modules".to_string()),
        },
        ItPlanStep::new("p3", "Run acceptance gate", ItPlanStepStatus::Pending),
        ItPlanStep::new("p4", "Flagged optional check", ItPlanStepStatus::Failed),
    ];
    rsx! {
        ItAutoScrollPane {
            scroll_key: "right-8".to_string(),
            aria_label: "Worker activity".to_string(),
            ItAgentActivityStream {
                ItThinkingBlock {
                    streaming: true,
                    open: true,
                    elapsed_label: "8s".to_string(),
                    token_label: "420 tok".to_string(),
                    p { "Checking token contrast and logical CSS rules." }
                }
                ItPlanChecklist { heading: "Execution Plan".to_string(), steps: plan_steps }
                ItToolActivityRow {
                    tool_name: "read_file".to_string(),
                    summary: "styles/workspace.css".to_string(),
                    status: ItToolStatus::Done,
                }
                ItToolActivityRow {
                    tool_name: "edit_file".to_string(),
                    summary: "src/orchestration/repo_nav.rs".to_string(),
                    status: ItToolStatus::Running,
                    diff: ItFileDiffStat::new(12, 4),
                    open: true,
                    details: rsx! { pre { "+ added lines" } },
                }
                ItToolActivityRow {
                    tool_name: "run_command".to_string(),
                    summary: "cargo xtask check".to_string(),
                    status: ItToolStatus::Denied,
                }
                ItToolActivityRow {
                    tool_name: "mcp_verify".to_string(),
                    summary: "contrast audit".to_string(),
                    status: ItToolStatus::Failed,
                }
                ItLiveHeartbeatStrip {
                    elapsed_secs: 702,
                    last_activity_secs: 3,
                }
            }
        }
    }
}

fn workspace_showcase_app() -> Element {
    let target_options = sample_target_options();
    rsx! {
        ItThemeProvider {
            ItSidebar { wide: true, aria_label: "Workspace repos".to_string(),
                ItRepoNavItem {
                    name: "autonomous-orchestrator".to_string(),
                    health: ItRepoHealthTone::Busy,
                    active: true,
                    branch: "feat/dual-pane".to_string(),
                    dirty_count: 3,
                    run_count: 5,
                    extra_pills: vec![ItRepoMetaPill::new("P2")],
                    trailing: rsx! {
                        ItIconButton {
                            icon: IconId::Pin,
                            aria_label: "Unpin autonomous-orchestrator".to_string(),
                            size: ItButtonSize::Sm,
                            variant: ItIconButtonVariant::Ghost,
                        }
                    },
                }
                ItRepoNavItem {
                    name: "very-long-repository-name-exceeding-threshold".to_string(),
                    health: ItRepoHealthTone::Ready,
                    branch: "main".to_string(),
                }
            }
            ItDualAgentWorkspace {
                active_pane: ItWorkspaceActivePane::Right,
                left_label: "Planner Chat".to_string(),
                right_label: "Worker Live Stream".to_string(),
                left_header: rsx! {
                    ItAgentPaneHeader {
                        icon: IconId::Sparkles,
                        title: "Planner Chat".to_string(),
                        model_label: "Reasoning High".to_string(),
                        status: ItAgentPaneStatus::Waiting,
                        accent: ItPaneAccent::Primary,
                        activity_readout: "2m 10s ago".to_string(),
                    }
                },
                left_pane: rsx! {
                    ItAutoScrollPane {
                        scroll_key: "left-2".to_string(),
                        initial_paused: true,
                        unseen_count: 4,
                        aria_label: "Planner messages".to_string(),
                        ItAgentMessage {
                            role: ItAgentRole::Assistant,
                            author_label: "Planner".to_string(),
                            p { "Reviewing live execution stream." }
                        }
                    }
                },
                right_header: rsx! {
                    ItAgentPaneHeader {
                        icon: IconId::Bot,
                        title: "Worker Live Stream".to_string(),
                        model_label: "Execution Core".to_string(),
                        status: ItAgentPaneStatus::Working,
                        active: true,
                        accent: ItPaneAccent::Secondary,
                        activity_readout: "11m 42s".to_string(),
                    }
                },
                right_pane: right_activity_pane(),
                target_bar: rsx! {
                    ItComposerTargetBar {
                        options: target_options,
                        active_id: "loop".to_string(),
                        on_select: move |_| {},
                    }
                },
                composer: rsx! {
                    ItPromptComposer { value: "Continue verification.".to_string() }
                },
            }
        }
    }
}

#[test]
fn ssr_dual_workspace_activity_repo_nav_and_autoscroll_contract() {
    let html = render_ssr(workspace_showcase_app);
    let body = strip_style_blocks(&html);
    for marker in [
        "it-sidebar is-wide",
        "it-repo-nav-item is-active",
        "it-repo-nav-trigger",
        "it-repo-nav-top",
        "it-repo-nav-name",
        "it-repo-nav-meta",
        "it-repo-nav-trailing",
        "3 dirty",
        "5 .run",
        "P2",
        "it-dual-workspace",
        "it-dual-pane is-accent-primary is-calm",
        "it-dual-pane is-accent-secondary is-spotlight",
        "data-it-spotlight=\"true\"",
        "it-agent-pane-head is-accent-secondary is-active",
        "Reasoning High",
        "Execution Core",
        "it-composer-target-bar is-accent-safe",
        "it-target-pill is-accent-safe",
        "it-target-switcher",
        "it-auto-scroll",
        "data-it-auto-scroll-viewport=\"true\"",
        "data-it-scroll-paused=\"true\"",
        "data-it-scroll-jump-visible=\"true\"",
        "data-it-scroll-detach-px=\"64\"",
        "data-it-scroll-reattach-px=\"48\"",
        "data-it-auto-scroll-runtime=\"true\"",
        "it-auto-scroll-jump-btn",
        "Jump to latest",
        "it-activity-stream",
        "it-thinking is-streaming",
        "420 tok",
        "it-plan-checklist",
        "1/4",
        "it-plan-item is-completed",
        "it-plan-item is-in-progress",
        "it-plan-item is-failed",
        "it-tool-row is-running is-expandable",
        "+12",
        "-4",
        "it-tool-row-details",
        "it-tool-row is-denied",
        "it-tool-row is-failed",
        "it-heartbeat-strip",
        "11m 42s",
        "Last activity 3s ago",
    ] {
        assert!(body.contains(marker), "missing marker: {marker}");
    }
    assert_workspace_html_contract("workspace-showcase", &html);
}

#[test]
fn ssr_collapsed_repo_nav_and_light_compact_mode() {
    fn collapsed_app() -> Element {
        let cfg = ThemeConfig {
            appearance: AppearanceMode::Light,
            density: Density::Compact,
            ..ThemeConfig::default()
        };
        rsx! {
            ItThemeProvider { config: cfg,
                ItSidebar { collapsed: true, wide: true,
                    ItRepoNavItem {
                        name: "autonomous-orchestrator".to_string(),
                        branch: "main".to_string(),
                        dirty_count: 2,
                        active: true,
                        collapsed: true,
                    }
                }
            }
        }
    }

    let html = render_ssr(collapsed_app);
    let body = strip_style_blocks(&html);
    assert!(body.contains("data-it-kind=\"light\""));
    assert!(body.contains("data-it-density=\"compact\""));
    assert!(body.contains("it-sidebar is-collapsed"));
    assert!(!body.contains("it-sidebar is-collapsed is-wide"));
    assert!(body.contains("aria-label=\"autonomous-orchestrator\""));
    assert!(body.contains("it-tooltip-wrap"));
    assert!(!body.contains("it-repo-nav-meta"));
    assert_workspace_html_contract("workspace-collapsed-light", &html);
}

#[test]
fn autoscroll_and_duration_and_tool_kind_helpers() {
    assert!(is_near_scroll_bottom(940.0, 400.0, 1400.0, 64.0));
    assert!(is_near_scroll_bottom(936.0, 400.0, 1400.0, 64.0));
    assert!(!is_near_scroll_bottom(900.0, 400.0, 1400.0, 64.0));
    assert!(is_near_scroll_bottom(0.0, 500.0, 300.0, 64.0));
    assert!(is_near_scroll_bottom(f64::NAN, 400.0, 1000.0, 64.0));

    assert_eq!(
        next_scroll_paused_state(800.0, 950.0, 400.0, 1400.0, 64.0, false),
        Some(true)
    );
    assert_eq!(
        next_scroll_paused_state(800.0, 950.0, 400.0, 1400.0, 64.0, true),
        None
    );
    assert_eq!(
        next_scroll_paused_state(960.0, 700.0, 400.0, 1400.0, 64.0, false),
        Some(false)
    );
    assert_eq!(
        next_scroll_paused_state(820.0, 800.0, 400.0, 1400.0, 64.0, false),
        None
    );

    assert_eq!(format_duration_compact(3), "3s");
    assert_eq!(format_duration_compact(702), "11m 42s");
    assert_eq!(format_duration_compact(65), "1m 05s");
    assert_eq!(format_duration_compact(3900), "1h 05m");

    assert_eq!(
        ItToolKind::from_tool_name("read_file"),
        ItToolKind::ReadFile
    );
    assert_eq!(
        ItToolKind::from_tool_name("edit_file"),
        ItToolKind::EditFile
    );
    assert_eq!(
        ItToolKind::from_tool_name("run_command"),
        ItToolKind::RunCommand
    );
    assert_eq!(
        ItToolKind::from_tool_name("mcp_verify"),
        ItToolKind::McpVerify
    );
    assert_eq!(
        ItToolKind::from_tool_name("visual_qa"),
        ItToolKind::VisualQa
    );
    assert_eq!(
        ItToolKind::from_tool_name("custom_tool"),
        ItToolKind::Generic
    );
}

#[test]
fn target_bar_roving_keyboard_navigation_skips_disabled() {
    let options = vec![
        ItComposerTargetOption::new("a", "A"),
        ItComposerTargetOption {
            id: "b".to_string(),
            label: "B".to_string(),
            detail: None,
            icon: None,
            accent: ItPaneAccent::Secondary,
            disabled: true,
        },
        ItComposerTargetOption::new("c", "C"),
    ];
    assert_eq!(
        next_enabled_target_id(&options, "a", &Key::ArrowRight),
        Some("c".to_string())
    );
    assert_eq!(
        next_enabled_target_id(&options, "c", &Key::ArrowRight),
        Some("a".to_string())
    );
    assert_eq!(
        next_enabled_target_id(&options, "a", &Key::ArrowLeft),
        Some("c".to_string())
    );
    assert_eq!(
        next_enabled_target_id(&options, "c", &Key::Home),
        Some("a".to_string())
    );
    assert_eq!(
        next_enabled_target_id(&options, "a", &Key::End),
        Some("c".to_string())
    );
}

#[test]
fn autoscroll_tall_card_growth_hysteresis_and_jump_visibility() {
    // Tall card (+400px) appended while scroll_top stays unchanged must never detach.
    assert_eq!(
        next_scroll_paused_state(1000.0, 1000.0, 400.0, 1800.0, 64.0, false),
        None
    );
    // Detach threshold (> 64px) only fires when scroll_top actually decreased.
    assert_eq!(
        next_scroll_paused_state(945.0, 1000.0, 400.0, 1400.0, 64.0, false),
        None
    );
    assert_eq!(
        next_scroll_paused_state(935.0, 1000.0, 400.0, 1400.0, 64.0, false),
        Some(true)
    );
    // Re-attach threshold (<= 48px) requires non-decreasing scroll_top.
    assert_eq!(
        next_scroll_paused_state(945.0, 900.0, 400.0, 1400.0, 64.0, false),
        None
    );
    assert_eq!(
        next_scroll_paused_state(952.0, 900.0, 400.0, 1400.0, 64.0, false),
        Some(false)
    );
    assert_eq!(
        next_scroll_paused_state(980.0, 1000.0, 400.0, 1400.0, 64.0, false),
        None
    );
    // Non-finite inputs are ignored; non-overflowing panes stay attached.
    assert_eq!(
        next_scroll_paused_state(f64::NAN, 0.0, 400.0, 1000.0, 64.0, false),
        None
    );
    assert_eq!(
        next_scroll_paused_state(0.0, 50.0, 400.0, 400.0, 64.0, false),
        Some(false)
    );
    assert_eq!(effective_reattach_threshold_px(64.0), 48.0);
    assert_eq!(effective_reattach_threshold_px(32.0), 32.0);
    assert_eq!(effective_reattach_threshold_px(f64::NAN), 48.0);

    // Overflow & Jump-to-latest pill visibility contract.
    assert!(!scroll_pane_overflows(400.0, 400.0));
    assert!(!scroll_pane_overflows(400.0, 401.0));
    assert!(scroll_pane_overflows(400.0, 401.5));
    assert!(!should_show_jump_to_latest(true, false, 400.0, 400.0));
    assert!(!should_show_jump_to_latest(true, true, 400.0, 900.0));
    assert!(!should_show_jump_to_latest(false, false, 400.0, 900.0));
    assert!(should_show_jump_to_latest(true, false, 400.0, 900.0));
}

#[test]
fn autoscroll_ssr_dom_and_runtime_script_contract() {
    fn panes_app() -> Element {
        rsx! {
            ItThemeProvider {
                ItAutoScrollPane {
                    scroll_key: "default-1".to_string(),
                    aria_label: "Default stream".to_string(),
                    p { "Entry" }
                }
                ItAutoScrollPane {
                    scroll_key: "disabled-1".to_string(),
                    enabled: false,
                    initial_paused: true,
                    aria_label: "Disabled stream".to_string(),
                    p { "Frozen" }
                }
            }
        }
    }

    let html = render_ssr(panes_app);
    let body = strip_style_blocks(&html);
    assert_workspace_html_contract("autoscroll-runtime", &html);
    assert!(body.contains("data-it-auto-scroll=\"true\""));
    assert!(body.contains("data-it-scroll-paused=\"false\""));
    assert!(body.contains("data-it-scroll-jump-visible=\"false\""));
    assert!(body.contains("id=\"it-auto-scroll-vp-"));
    assert!(
        body.contains("class=\"it-auto-scroll-jump-wrap\" hidden"),
        "hidden jump pill wrapper expected in default and disabled panes"
    );

    let marker = "<script data-it-auto-scroll-runtime=\"true\">";
    let start = body.find(marker).expect("runtime script tag") + marker.len();
    let end = body[start..].find("</script>").expect("script close") + start;
    assert_eq!(&body[start..end], AUTO_SCROLL_RUNTIME_JS);

    let js = AUTO_SCROLL_RUNTIME_JS;
    for forbidden in ['<', '>', '&', '#'] {
        assert!(
            !js.contains(forbidden),
            "forbidden char '{forbidden}' in JS"
        );
    }
    for forbidden in [
        "title=",
        "backdrop-filter",
        "style=",
        "class=\"",
        "http://",
        "https://",
    ] {
        assert!(
            !js.contains(forbidden),
            "forbidden token '{forbidden}' in JS"
        );
    }
    let (mut parens, mut braces, mut brackets) = (0i32, 0i32, 0i32);
    for ch in js.chars() {
        match ch {
            '(' => parens += 1,
            ')' => parens -= 1,
            '{' => braces += 1,
            '}' => braces -= 1,
            '[' => brackets += 1,
            ']' => brackets -= 1,
            _ => {}
        }
        assert!(parens >= 0 && braces >= 0 && brackets >= 0, "unbalanced JS");
    }
    assert_eq!(
        (parens, braces, brackets),
        (0, 0, 0),
        "unclosed JS delimiter"
    );
    for required in [
        "__itStickToBottom",
        "__itAutoScrollCtl",
        "MutationObserver",
        "ResizeObserver",
        "requestAnimationFrame",
        "cancelAnimationFrame",
        "disconnect",
        "scrollTop",
        "scrollHeight",
        "wheel",
        "pointerdown",
        "it-auto-scroll-jump-btn",
        "data-it-scroll-jump-visible",
        "data-it-scroll-key",
    ] {
        assert!(js.contains(required), "missing JS token '{required}'");
    }
}
