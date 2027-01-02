//! View 3 specimens for Category E (`Feedback & Overlays` — all 20 canonical manifest components).

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItAlertTone, ItBadge, ItBanner, ItButton, ItButtonGroup, ItButtonSize, ItButtonVariant, ItCard,
    ItCardVariant, ItConfirmModal, ItDrawer, ItDrawerMode, ItDrawerSide, ItEmptyState,
    ItEmptyStateVariant, ItInfoTip, ItInlineConfirm, ItModal, ItModalSize, ItOverlayBounds,
    ItPopover, ItSegmented, ItSegmentedOption, ItSkeleton, ItSkeletonShape, ItSpinner,
    ItSpinnerSize, ItToast, ItToastStack, ItTone, ItTooltip,
};
use idle_theme_icons::IconId;

use crate::state::StudioState;
use crate::views::gallery::{GalleryControls, GalleryInit};
use crate::views::gallery_feedback_overlays::ContextMenuShowcaseCard;

/// Category E — Interactive modal, drawer, overlay bounds, tooltip, InfoTip, popover, context menu,
/// confirm dialogs, toasts, banners, empty/error states, spinners, and skeletons.
#[component]
pub fn FeedbackOverlaysSection(
    state: Signal<StudioState>,
    controls: GalleryControls,
    init: GalleryInit,
) -> Element {
    rsx! {
        div { class: "studio-stack-md",
            ItCard {
                variant: ItCardVariant::Plain,
                heading: "Feedback & Overlays".to_string(),
                subtitle: "Real interactive triggers for ItModal, ItDrawer, ItOverlayBounds, ItTooltip, ItInfoTip, ItPopover, ItContextMenu, ItConfirmModal, ItInlineConfirm, ItToastStack, banners, states, spinners, and skeletons.".to_string(),
                OverlayTriggersCard { state, controls, init: init.clone() }
                ConfirmAndRichInfoTipCard {
                    controls,
                    init_confirm_modal_open: init.confirm_modal_open,
                }
                ContextMenuShowcaseCard { controls, init_context_menu_open: init.context_menu_open }
                BannersAndStatesCard { state, controls }
                LoadingIndicatorsCard {}
            }
        }
    }
}

#[component]
fn OverlayTriggersCard(
    mut state: Signal<StudioState>,
    controls: GalleryControls,
    init: GalleryInit,
) -> Element {
    let mut modal_open = use_signal(|| init.modal_open);
    let mut modal_size = use_signal(|| init.modal_size);
    let mut drawer_open = use_signal(|| init.drawer_open);
    let mut drawer_mode = use_signal(|| init.drawer_mode);
    let mut drawer_side = use_signal(|| init.drawer_side);
    let mut popover_open = use_signal(|| init.popover_open);

    let m_size = *modal_size.read();
    let d_open = *drawer_open.read();
    let d_mode = *drawer_mode.read();
    let d_side = *drawer_side.read();
    let d_mode_val = if matches!(d_mode, ItDrawerMode::Push) {
        "push"
    } else {
        "overlay"
    };
    let d_side_val = if matches!(d_side, ItDrawerSide::Left) {
        "left"
    } else {
        "right"
    };

    rsx! {
        ItCard { heading: "Live Overlay Triggers & ItToastStack".to_string(),
            div { class: "studio-stack-md",
                div { class: "studio-gallery-row",
                    ItSegmented {
                        options: vec![
                            ItSegmentedOption::new("sm", "Sm"),
                            ItSegmentedOption::new("md", "Md"),
                            ItSegmentedOption::new("lg", "Lg"),
                            ItSegmentedOption::new("xl", "Xl"),
                        ],
                        value: modal_size_str(m_size).to_string(),
                        aria_label: "Modal size".to_string(),
                        on_change: move |v: String| modal_size.set(parse_modal_size(&v)),
                    }
                    ItButton {
                        variant: ItButtonVariant::Primary,
                        size: controls.btn_size,
                        disabled: controls.disabled,
                        onclick: move |_| modal_open.set(true),
                        "Open Modal"
                    }
                    ItSegmented {
                        options: vec![
                            ItSegmentedOption::new("overlay", "Overlay"),
                            ItSegmentedOption::new("push", "Push"),
                        ],
                        value: d_mode_val.to_string(),
                        aria_label: "Drawer mode".to_string(),
                        on_change: move |v: String| {
                            drawer_mode.set(if v == "push" { ItDrawerMode::Push } else { ItDrawerMode::Overlay });
                        },
                    }
                    ItSegmented {
                        options: vec![
                            ItSegmentedOption::new("right", "Right"),
                            ItSegmentedOption::new("left", "Left"),
                        ],
                        value: d_side_val.to_string(),
                        aria_label: "Drawer side".to_string(),
                        on_change: move |v: String| {
                            drawer_side.set(if v == "left" { ItDrawerSide::Left } else { ItDrawerSide::Right });
                        },
                    }
                    ItButton {
                        variant: ItButtonVariant::Default,
                        size: controls.btn_size,
                        disabled: controls.disabled,
                        onclick: move |_| drawer_open.set(!d_open),
                        if d_open { "Close Drawer" } else { "Open Drawer" }
                    }
                }
                ItOverlayBounds {
                    div { class: "studio-gallery-row",
                        ItTooltip {
                            content: "Styled Single-Tooltip (no native tooltip attr)".to_string(),
                            open: init.tooltip_open,
                            ItButton {
                                variant: ItButtonVariant::Default,
                                size: controls.btn_size,
                                disabled: controls.disabled,
                                "Hover Tooltip"
                            }
                        }
                        ItInfoTip {
                            content: "Plane 2 floating InfoTip popover triggered by click or keyboard.".to_string(),
                            aria_label: "InfoTip specimen".to_string(),
                            open: init.infotip_open,
                        }
                        ItPopover {
                            open: *popover_open.read(),
                            aria_label: "Gallery popover specimen".to_string(),
                            trigger: rsx! {
                                ItButton {
                                    variant: ItButtonVariant::Ghost,
                                    size: controls.btn_size,
                                    disabled: controls.disabled,
                                    onclick: move |_| {
                                        let next = !*popover_open.read();
                                        popover_open.set(next);
                                    },
                                    "Toggle Popover"
                                }
                            },
                            div { class: "studio-popover-stack",
                                span { class: "studio-popover-title", "Popover Actions" }
                                span { class: "it-settings-meta", "Leaf Plane 2 surface anchored to trigger." }
                                ItButton {
                                    variant: ItButtonVariant::Primary,
                                    size: ItButtonSize::Sm,
                                    onclick: move |_| popover_open.set(false),
                                    "Done"
                                }
                            }
                        }
                    }
                }
                ItButtonGroup { aria_label: "Push toast notifications".to_string(),
                    for (tone, label, btn_var) in [
                        (ItAlertTone::Info, "Info Toast", ItButtonVariant::Default),
                        (ItAlertTone::Safe, "Success Toast", ItButtonVariant::Safe),
                        (ItAlertTone::Warn, "Warn Toast", ItButtonVariant::Warn),
                        (ItAlertTone::Danger, "Danger Toast", ItButtonVariant::Danger),
                    ] {
                        ItButton {
                            key: "{label}",
                            variant: btn_var,
                            size: ItButtonSize::Sm,
                            disabled: controls.disabled,
                            onclick: move |_| {
                                state.write().push_toast(
                                    tone,
                                    label,
                                    Some("Pushed into global ItToastStack from Component Gallery.".to_string()),
                                );
                            },
                            "{label}"
                        }
                    }
                }
                ItToastStack { class: "studio-inline-toast-stack".to_string(),
                    ItToast {
                        tone: ItAlertTone::Safe,
                        heading: "Static Toast Preview".to_string(),
                        body: "Inline specimen rendered inside ItToastStack.".to_string(),
                        progress_pct: 72.0,
                    }
                }
                if d_open && matches!(d_mode, ItDrawerMode::Push) {
                    div { class: "studio-drawer-stage",
                        if matches!(d_side, ItDrawerSide::Left) {
                            ItDrawer { open: true, heading: "Push Drawer (Left)".to_string(), mode: ItDrawerMode::Push, side: ItDrawerSide::Left, on_close: move |_| drawer_open.set(false),
                                span { class: "it-settings-meta", "Inline push drawer reserving layout space beside content." }
                            }
                        }
                        div { class: "studio-drawer-stage-main",
                            ItBadge { tone: ItTone::Accent, "Push Drawer Stage" }
                            span { class: "it-settings-meta", "Content flexes cleanly alongside the docked drawer." }
                        }
                        if matches!(d_side, ItDrawerSide::Right) {
                            ItDrawer { open: true, heading: "Push Drawer (Right)".to_string(), mode: ItDrawerMode::Push, side: ItDrawerSide::Right, on_close: move |_| drawer_open.set(false),
                                span { class: "it-settings-meta", "Inline push drawer reserving layout space beside content." }
                            }
                        }
                    }
                }
            }
        }
        ItModal {
            open: *modal_open.read(),
            heading: format!("Gallery Modal ({})", modal_size_str(m_size).to_uppercase()),
            size: m_size,
            heading_id: "gallery-modal-heading".to_string(),
            dismiss_on_scrim: true,
            on_close: move |_| modal_open.set(false),
            footer: rsx! {
                ItButton { variant: ItButtonVariant::Ghost, onclick: move |_| modal_open.set(false), "Cancel" }
                ItButton { variant: ItButtonVariant::Primary, onclick: move |_| modal_open.set(false), "Confirm" }
            },
            span { class: "it-settings-meta", "Plane 1 opaque dialog (zero backdrop-filter). Press Escape or click the scrim to dismiss." }
        }
        if matches!(d_mode, ItDrawerMode::Overlay) {
            ItDrawer {
                open: d_open,
                heading: format!("Overlay Drawer ({d_side:?})"),
                mode: ItDrawerMode::Overlay,
                side: d_side,
                on_close: move |_| drawer_open.set(false),
                span { class: "it-settings-meta", "Slide-over overlay drawer with scrim and Escape dismissal." }
            }
        }
    }
}

#[component]
fn ConfirmAndRichInfoTipCard(
    controls: GalleryControls,
    #[props(default)] init_confirm_modal_open: bool,
) -> Element {
    let mut modal_open = use_signal(|| init_confirm_modal_open);

    rsx! {
        ItCard { heading: "Rich ItInfoTip, ItConfirmModal & ItInlineConfirm".to_string(),
            div { class: "studio-gallery-row",
                ItInfoTip {
                    heading: "Glossary Definition".to_string(),
                    aria_label: "About 3-Plane glass".to_string(),
                    trigger: rsx! { ItBadge { tone: ItTone::Info, "Rich InfoTip" } },
                    body: rsx! {
                        div { class: "studio-stack-sm",
                            span { "Hover, focus, or click to pin this rich multi-section popover." }
                            ItBadge { tone: ItTone::Safe, "Zero blur in Plane 1" }
                        }
                    },
                }
                ItButton {
                    variant: ItButtonVariant::Danger,
                    size: ItButtonSize::Sm,
                    disabled: controls.disabled,
                    onclick: move |_| modal_open.set(true),
                    "Open Confirm Modal"
                }
                ItInlineConfirm {
                    label: "Clear Cache".to_string(),
                    confirm_label: "Confirm".to_string(),
                    cancel_label: "Cancel".to_string(),
                    disabled: controls.disabled,
                }
            }
        }
        ItConfirmModal {
            open: *modal_open.read(),
            title: "Confirm Destructive Action".to_string(),
            confirm_label: "Proceed".to_string(),
            cancel_label: "Keep".to_string(),
            variant: ItButtonVariant::Danger,
            on_confirm: move |_| modal_open.set(false),
            on_cancel: move |_| modal_open.set(false),
            span { class: "it-settings-meta", "Composes ItModal with Escape and Cancel safety." }
        }
    }
}

#[component]
fn BannersAndStatesCard(mut state: Signal<StudioState>, controls: GalleryControls) -> Element {
    let mut show_dismissible = use_signal(|| true);
    let mut retry_count = use_signal(|| 0usize);

    rsx! {
        div { class: "studio-stack-md",
            ItCard { heading: "ItBanner (All 4 Tones)".to_string(),
                div { class: "studio-stack-sm",
                    ItBanner { tone: ItAlertTone::Info, heading: "Info Banner".to_string(), "Informational status message." }
                    ItBanner { tone: ItAlertTone::Safe, heading: "Success Banner".to_string(), "All verification gates passed." }
                    ItBanner { tone: ItAlertTone::Warn, heading: "Warning Banner".to_string(), "Optional configuration needs review." }
                    if *show_dismissible.read() {
                        ItBanner { tone: ItAlertTone::Danger, heading: "Danger Banner".to_string(), on_dismiss: move |_| show_dismissible.set(false), "Dismissible critical alert banner." }
                    } else {
                        ItButton { variant: ItButtonVariant::Ghost, size: ItButtonSize::Sm, onclick: move |_| show_dismissible.set(true), "Restore Danger Banner" }
                    }
                }
            }
            div { class: "studio-gallery-grid-wide",
                ItEmptyState {
                    icon: IconId::FolderOpen,
                    heading: "No items queued".to_string(),
                    description: "Add a workspace preset or clear active filters to inspect results.".to_string(),
                    action: rsx! {
                        ItButton { variant: ItButtonVariant::Primary, size: controls.btn_size, disabled: controls.disabled, "Add Specimen" }
                    },
                }
                ItEmptyState {
                    variant: ItEmptyStateVariant::Error,
                    heading: "Sync request failed".to_string(),
                    description: format!("Simulated failure state (retries triggered: {}).", *retry_count.read()),
                    retry_label: "Retry Sync".to_string(),
                    on_retry: move |_| {
                        let next = *retry_count.read() + 1;
                        retry_count.set(next);
                        state.write().push_toast(ItAlertTone::Info, "Retry triggered", Some(format!("Attempt {next} dispatched.")));
                    },
                }
            }
        }
    }
}

#[component]
fn LoadingIndicatorsCard() -> Element {
    rsx! {
        div { class: "studio-gallery-grid-wide",
            ItCard { heading: "ItSpinner (Sm, Md & Lg)".to_string(),
                div { class: "studio-gallery-row",
                    ItSpinner { size: ItSpinnerSize::Sm, aria_label: "Small spinner".to_string() }
                    ItSpinner { size: ItSpinnerSize::Md, aria_label: "Medium spinner".to_string() }
                    ItSpinner { size: ItSpinnerSize::Lg, aria_label: "Large spinner".to_string() }
                }
            }
            ItCard { heading: "ItSkeleton (Circle, Title, Line & Block)".to_string(),
                div { class: "studio-stack-sm",
                    div { class: "studio-skeleton-row",
                        ItSkeleton { shape: ItSkeletonShape::Circle }
                        div { class: "studio-skeleton-col",
                            ItSkeleton { shape: ItSkeletonShape::Title, width_pct: 60.0 }
                            ItSkeleton { shape: ItSkeletonShape::Line, width_pct: 85.0 }
                        }
                    }
                    ItSkeleton { shape: ItSkeletonShape::Block, width_pct: 100.0 }
                }
            }
        }
    }
}

const fn modal_size_str(size: ItModalSize) -> &'static str {
    match size {
        ItModalSize::Sm => "sm",
        ItModalSize::Md => "md",
        ItModalSize::Lg => "lg",
        ItModalSize::Xl => "xl",
    }
}

fn parse_modal_size(raw: &str) -> ItModalSize {
    match raw {
        "sm" => ItModalSize::Sm,
        "lg" => ItModalSize::Lg,
        "xl" => ItModalSize::Xl,
        _ => ItModalSize::Md,
    }
}
