//! Unit tests for `ItSlideConfirmState` and headless `dioxus-ssr` tests for Wave 5B-1.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES};
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn slide_confirm_early_release_and_single_click_never_confirm() {
    let mut st = ItSlideConfirmState::new(0);
    assert_eq!(
        st.pointer_down(1, 100.0, 200.0, false),
        SlideConfirmOutcome::InProgress
    );
    assert!(st.is_dragging());
    // Single click (zero travel) snaps back, arms 2-step assist (WCAG 2.5.7), and never confirms.
    assert_eq!(st.pointer_up(1, false), SlideConfirmOutcome::InProgress);
    assert!(st.is_keyboard_armed());
    assert!(!st.is_confirmed());
    assert_eq!(st.progress_int(), 0);

    // 50% drag snaps back.
    let _ = st.pointer_down(2, 50.0, 200.0, false);
    assert_eq!(
        st.pointer_move(2, 150.0, false),
        SlideConfirmOutcome::InProgress
    );
    assert_eq!(st.progress_int(), 50);
    assert!(!st.is_armed());
    assert_eq!(st.pointer_up(2, false), SlideConfirmOutcome::Cancelled);
    assert_eq!(st.progress_int(), 0);
    assert!(!st.is_confirmed());

    // 91% drag still below 92% threshold -> snaps back.
    let _ = st.pointer_down(3, 0.0, 100.0, false);
    let _ = st.pointer_move(3, 91.0, false);
    assert!(!st.is_armed());
    assert_eq!(st.pointer_up(3, false), SlideConfirmOutcome::Cancelled);
    assert_eq!(st.progress_int(), 0);
    assert!(!st.is_confirmed());
}

#[test]
fn slide_confirm_92_pct_confirms_once_and_ignores_extra_pointers() {
    let mut st = ItSlideConfirmState::new(0);
    let _ = st.pointer_down(7, 10.0, 100.0, false);
    // Unrelated pointer IDs and NaN coordinates are ignored.
    assert_eq!(st.pointer_move(99, 120.0, false), SlideConfirmOutcome::Idle);
    assert_eq!(
        st.pointer_move(7, f64::NAN, false),
        SlideConfirmOutcome::Idle
    );
    assert_eq!(st.pointer_cancel(Some(99)), SlideConfirmOutcome::Idle);
    assert_eq!(st.pointer_up(99, false), SlideConfirmOutcome::Idle);

    let _ = st.pointer_move(7, 102.0, false);
    assert!(st.is_armed());
    assert_eq!(st.announcement(), "Release to confirm");
    assert_eq!(st.pointer_up(7, false), SlideConfirmOutcome::Confirmed);
    assert!(st.is_confirmed());
    assert_eq!(st.progress_int(), 100);

    // Locked after confirming once: subsequent gestures return Idle.
    assert_eq!(
        st.pointer_down(8, 0.0, 100.0, false),
        SlideConfirmOutcome::Idle
    );
    assert_eq!(st.pointer_up(8, false), SlideConfirmOutcome::Idle);
    assert_eq!(
        st.key_down(SlideKeyAction::Enter, false, false),
        SlideConfirmOutcome::Idle
    );
}

#[test]
fn slide_confirm_pointer_cancel_and_disabled_guard() {
    let mut st = ItSlideConfirmState::new(0);
    assert_eq!(
        st.pointer_down(1, 0.0, 100.0, true),
        SlideConfirmOutcome::Idle
    );
    assert_eq!(
        st.key_down(SlideKeyAction::Enter, false, true),
        SlideConfirmOutcome::Idle
    );
    assert_eq!(st.confirm_keyboard_assist(true), SlideConfirmOutcome::Idle);

    let _ = st.pointer_down(4, 0.0, 200.0, false);
    let _ = st.pointer_move(4, 150.0, false);
    assert_eq!(st.pointer_cancel(Some(4)), SlideConfirmOutcome::Cancelled);
    assert!(!st.is_dragging());
    assert_eq!(st.progress_int(), 0);
}

#[test]
fn slide_confirm_keyboard_hold_assist_arrows_and_escape() {
    // Idle Escape does not intercept modal Escape handling.
    let mut st = ItSlideConfirmState::new(0);
    assert_eq!(
        st.key_down(SlideKeyAction::Escape, false, false),
        SlideConfirmOutcome::Idle
    );

    // Single Enter press NEVER confirms; arms 2-step accessible confirmation bar.
    assert_eq!(
        st.key_down(SlideKeyAction::Enter, false, false),
        SlideConfirmOutcome::InProgress
    );
    assert!(!st.is_confirmed());
    assert!(st.is_keyboard_armed());
    assert!(!st.announcement().is_empty());

    // Releasing early snaps progress to 0 while keeping 2-step assist armed.
    assert_eq!(
        st.key_up(SlideKeyAction::Enter, false),
        SlideConfirmOutcome::Cancelled
    );
    assert_eq!(st.progress_int(), 0);
    assert!(st.is_keyboard_armed());
    assert_eq!(
        st.confirm_keyboard_assist(false),
        SlideConfirmOutcome::Confirmed
    );
    assert_eq!(st.confirm_keyboard_assist(false), SlideConfirmOutcome::Idle);

    // Sustained Space hold confirms after KEYBOARD_HOLD_STEPS.
    let mut hold = ItSlideConfirmState::new(0);
    assert_eq!(
        hold.key_down(SlideKeyAction::Space, false, false),
        SlideConfirmOutcome::InProgress
    );
    for step in 2..KEYBOARD_HOLD_STEPS {
        assert_eq!(
            hold.key_down(SlideKeyAction::Space, true, false),
            SlideConfirmOutcome::InProgress,
            "step {step} should remain in progress"
        );
        assert!(!hold.is_confirmed());
    }
    assert_eq!(
        hold.key_down(SlideKeyAction::Space, true, false),
        SlideConfirmOutcome::Confirmed
    );
    assert!(hold.is_confirmed());

    // Arrow stepping and Escape cancel while active.
    let mut arrow = ItSlideConfirmState::new(0);
    let _ = arrow.key_down(SlideKeyAction::ArrowRight, false, false);
    let _ = arrow.key_down(SlideKeyAction::ArrowRight, false, false);
    assert_eq!(arrow.progress_int(), 40);
    let _ = arrow.key_down(SlideKeyAction::ArrowLeft, false, false);
    assert_eq!(arrow.progress_int(), 20);
    assert_eq!(
        arrow.key_down(SlideKeyAction::Escape, false, false),
        SlideConfirmOutcome::Cancelled
    );
    assert!(!arrow.is_keyboard_armed());
    assert_eq!(arrow.progress_int(), 0);
}

#[test]
fn slide_confirm_reset_gen_and_external_confirmed_sync() {
    let mut st = ItSlideConfirmState::new(1);
    let _ = st.pointer_down(1, 0.0, 100.0, false);
    let _ = st.pointer_move(1, 95.0, false);
    assert_eq!(st.pointer_up(1, false), SlideConfirmOutcome::Confirmed);
    assert!(st.is_confirmed());

    // Same reset_gen is a no-op; incremented reset_gen resets cleanly.
    assert!(!st.sync_reset_gen(1));
    assert!(st.is_confirmed());
    assert!(st.sync_reset_gen(2));
    assert!(!st.is_confirmed());
    assert_eq!(st.progress_int(), 0);
    assert!(!st.is_dragging());
    assert!(!st.is_keyboard_armed());

    // Legacy confirmed: true -> false sync resets cleanly.
    st.sync_external_confirmed(false, true);
    assert!(st.is_confirmed());
    st.sync_external_confirmed(true, false);
    assert!(!st.is_confirmed());
    assert_eq!(st.progress_int(), 0);
}

#[test]
fn ssr_slide_confirm_renders_safety_layers_and_variants() {
    fn app() -> Element {
        rsx! {
            div {
                ItSlideToConfirm {
                    label: "Slide to execute".to_string(),
                    variant: ItSlideConfirmVariant::Danger,
                    reset_gen: 1,
                }
                ItSlideToConfirm {
                    label: "Unlock live".to_string(),
                    confirmed_label: "Live unlocked".to_string(),
                    confirmed: true,
                    floating_glass: true,
                }
                ItSlideToConfirm {
                    label: "Disabled slider".to_string(),
                    disabled: true,
                }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("it-slide-confirm is-danger"));
    assert!(html.contains("it-slide-fill"));
    assert!(html.contains("role=\"slider\""));
    assert!(html.contains("aria-valuemin=\"0\""));
    assert!(html.contains("aria-valuemax=\"100\""));
    assert!(html.contains("aria-valuenow=\"0\""));
    assert!(html.contains("role=\"status\""));
    assert!(html.contains("aria-live=\"polite\""));
    assert!(html.contains("it-slide-confirm is-confirmed is-floating-glass"));
    assert!(html.contains("Live unlocked"));
    assert!(html.contains("aria-valuenow=\"100\""));
    assert!(html.contains("it-slide-confirm is-disabled"));
    assert!(html.contains("aria-disabled=\"true\""));
    assert!(!html.contains("backdrop-filter"));
    assert_no_px_inline_style(&html);
}

#[test]
fn ssr_infotip_v2_and_tooltip_multiline() {
    fn app() -> Element {
        rsx! {
            ItThemeProvider {
                ItInfoTip {
                    content: "Plain backward-compatible tip".to_string(),
                    aria_label: "Plain info".to_string(),
                    open: true,
                    placement: ItTooltipPlacement::Bottom,
                }
                ItInfoTip {
                    heading: "Sharpe Ratio".to_string(),
                    trigger: rsx! { span { "Sharpe" } },
                    body: rsx! {
                        span { "Excess return per unit of volatility." }
                        span { class: "it-num", "Target >= 1.50" }
                    },
                    aria_label: "Definition: Sharpe Ratio".to_string(),
                    open: true,
                }
                ItTooltip {
                    content: "Line one\nLine two".to_string(),
                    open: true,
                    multiline: true,
                    span { "Hover target" }
                }
            }
        }
    }

    let html = render_ssr(app);
    let body = strip_style_blocks(&html);
    assert!(body.contains("Plain backward-compatible tip"));
    assert!(body.contains("class=\"it-infotip-btn\""));
    assert!(body.contains("class=\"it-infotip-trigger\""));
    assert!(body.contains("class=\"it-infotip-heading\""));
    assert!(body.contains("Sharpe Ratio"));
    assert!(body.contains("class=\"it-infotip-body\""));
    assert!(body.contains("Excess return per unit of volatility."));
    assert!(body.contains("class=\"it-tooltip is-multiline\""));
    assert!(!body.contains(" title="));
}

#[test]
fn ssr_tiles_cards_v2_and_kpi_v2() {
    fn app() -> Element {
        rsx! {
            div {
                ItTile {
                    tone: ItTileTone::Accent,
                    interactive: true,
                    selected: true,
                    onclick: move |_| {},
                    header: rsx! {
                        ItTileHeader {
                            eyebrow: "Node".to_string(),
                            title: "Primary Peer".to_string(),
                            icon: IconId::Activity,
                            actions: rsx! { ItBadge { tone: ItTone::Safe, "Live" } },
                        }
                    },
                    footer: rsx! { span { class: "it-num", "12ms" } },
                    span { "Body content" }
                }
                ItTile { tone: ItTileTone::Safe, "Safe" }
                ItTile { tone: ItTileTone::Warn, "Warn" }
                ItTile { tone: ItTileTone::Danger, "Danger" }
                ItTile { tone: ItTileTone::Info, "Info" }
                ItCard {
                    heading: "Engine Card".to_string(),
                    subtitle: "Dual-profile execution status".to_string(),
                    header: rsx! { ItBadge { tone: ItTone::Accent, "v2" } },
                    actions: rsx! { ItButton { size: ItButtonSize::Sm, "Inspect" } },
                    footer: rsx! { span { "Updated now" } },
                    span { "Card content" }
                }
                ItKpiTile {
                    label: "Win Rate".to_string(),
                    value: "64.2%".to_string(),
                    delta: "+2.4%".to_string(),
                    variant: ItKpiVariant::Safe,
                    icon: IconId::Activity,
                    trend_tone: ItTone::Safe,
                    tooltip: "Rolling 30d window".to_string(),
                    footer: rsx! { span { "128 trades" } },
                }
            }
        }
    }

    let html = render_ssr(app);
    for marker in [
        "class=\"it-tile is-accent is-interactive is-selected\"",
        "role=\"button\"",
        "aria-pressed=\"true\"",
        "class=\"it-tile-head\"",
        "class=\"it-tile-icon\"",
        "class=\"it-tile-eyebrow\"",
        "class=\"it-tile-title\"",
        "class=\"it-tile-actions\"",
        "class=\"it-tile-body\"",
        "class=\"it-tile-foot\"",
        "class=\"it-tile is-safe\"",
        "class=\"it-tile is-warn\"",
        "class=\"it-tile is-danger\"",
        "class=\"it-tile is-info\"",
        "class=\"it-card-title-group\"",
        "class=\"it-card-subtitle\"",
        "class=\"it-kpi is-safe\"",
        "class=\"it-badge is-safe it-num\"",
        "class=\"it-kpi-foot\"",
        "128 trades",
    ] {
        assert!(html.contains(marker), "missing expected marker: {marker}");
    }
}

#[test]
fn ssr_forms_and_control_ergonomics_contract() {
    fn app() -> Element {
        let select_opts = vec![
            ItSelectOption::new("fast", "Fast"),
            ItSelectOption::new("locked", "Locked").disabled(true),
        ];
        let seg_opts = vec![
            ItSegmentedOption::new("a", "Alpha").icon(IconId::Sun),
            ItSegmentedOption::new("b", "Beta").disabled(true),
        ];
        let tabs = vec![
            ItTabItem::new("overview", "Overview")
                .icon(IconId::Home)
                .badge(4),
            ItTabItem::new("locked", "Locked").disabled(true),
        ];
        rsx! {
            div {
                ItFormGrid { columns: 3, compact: true,
                    ItField {
                        label: "Risk Limit".to_string(),
                        for_id: "risk-limit".to_string(),
                        hint: "Percent per trade".to_string(),
                        error: "Too high".to_string(),
                        info: "Max daily risk allocation".to_string(),
                        required: true,
                        ItInput { id: "risk-limit".to_string(), value: "10".to_string() }
                    }
                    ItSettingRow {
                        label: "Auto-sync".to_string(),
                        description: "Sync across peers".to_string(),
                        info: "Uses encrypted relay".to_string(),
                        disabled: true,
                        ItSwitch { label: "Enabled".to_string(), checked: true }
                    }
                }
                ItSelect {
                    options: select_opts,
                    value: "fast".to_string(),
                    size: ItButtonSize::Sm,
                    inline: true,
                    aria_label: "Speed".to_string(),
                }
                ItSegmented {
                    options: seg_opts,
                    value: "a".to_string(),
                    size: ItButtonSize::Sm,
                }
                ItTabBar {
                    items: tabs,
                    active_id: "overview".to_string(),
                    size: ItButtonSize::Sm,
                }
                ItBadge { tone: ItTone::Info, numeric: true, wrap: true, "42.5%" }
                ItDisclosure {
                    summary: "Advanced".to_string(),
                    trailing: rsx! { ItBadge { tone: ItTone::Neutral, numeric: true, "3" } },
                    span { "Hidden" }
                }
            }
        }
    }

    let html = render_ssr(app);
    for marker in [
        "class=\"it-form-grid is-compact\" data-it-cols=\"3\"",
        "class=\"it-field is-error\"",
        "class=\"it-field-label-row\"",
        "class=\"it-field-required\"",
        "class=\"it-field-hint\"",
        "class=\"it-field-error\" role=\"alert\"",
        "class=\"it-setting-row is-disabled\"",
        "class=\"it-setting-row-copy\"",
        "class=\"it-setting-row-control\"",
        "class=\"it-select-wrap is-inline\"",
        "class=\"it-select is-sm\"",
        "data-it-icon=\"chevron-down\"",
        "class=\"it-segmented is-sm\"",
        "class=\"it-tabs is-underline is-sm\"",
        "class=\"it-badge is-info it-num is-wrap\"",
        "class=\"it-disclosure-trailing\"",
    ] {
        assert!(html.contains(marker), "missing expected marker: {marker}");
    }
    // Inline ItSelect without error skips outer wrapper <div>.
    assert!(
        !html.contains("<div><div class=\"it-select-wrap is-inline\""),
        "inline ItSelect without error must not wrap in an extra div"
    );

    assert_rendered_classes_registered(&html);
    assert_no_px_inline_style(&html);
    assert!(!html.contains(" title="));
}

#[test]
fn ssr_wave2a_form_grid_clamps_columns() {
    fn app() -> Element {
        rsx! {
            div {
                ItFormGrid { columns: 0, span { "min" } }
                ItFormGrid { columns: 9, span { "max" } }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("data-it-cols=\"1\""));
    assert!(html.contains("data-it-cols=\"4\""));
}

#[test]
fn ssr_inputs_without_error_omit_outer_wrapper_div() {
    fn app() -> Element {
        let opts = vec![ItSelectOption::new("a", "Alpha")];
        rsx! {
            section { class: "it-panel",
                ItInput { value: "hi" }
                ItTextarea { value: "body" }
                ItSelect { options: opts, value: "a" }
            }
        }
    }

    let html = render_ssr(app);
    assert!(
        !html.contains("<div><div class=\"it-input-wrap\""),
        "ItInput without error must not wrap in an extra div: {html}"
    );
    assert!(
        !html.contains("<div><textarea"),
        "ItTextarea without error must not wrap in an extra div: {html}"
    );
    assert!(
        !html.contains("<div><div class=\"it-select-wrap\""),
        "non-inline ItSelect without error must not wrap in an extra div: {html}"
    );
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

fn assert_rendered_classes_registered(html: &str) {
    let body = strip_style_blocks(html);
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
                    "unregistered class '.{tok}' missing from DEFINED_IT_CLASSES"
                );
                let sel = format!(".{tok}");
                assert!(
                    BASE_BUNDLE_CSS.contains(&sel),
                    "class '.{tok}' missing from BASE_BUNDLE_CSS"
                );
            }
        }
        rest = &after[end + 1..];
    }
}

fn assert_no_px_inline_style(html: &str) {
    let body = strip_style_blocks(html);
    let mut rest = body.as_str();
    while let Some(pos) = rest.find("style=\"") {
        let after = &rest[pos + "style=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        let style_val = &after[..end];
        assert!(
            !style_val.to_ascii_lowercase().contains("px"),
            "inline style contains forbidden 'px': {style_val}"
        );
        rest = &after[end + 1..];
    }
}
