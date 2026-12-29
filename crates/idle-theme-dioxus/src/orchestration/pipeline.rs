//! Ordered milestone step visualizer with roving keyboard navigation (`ItPhasePipeline`).

use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::data::{ItBadge, ItTone};
use crate::icon::ItIcon;
use crate::util::{RovingMove, focus_mounted, join_classes, roving_next_index};

/// Execution status of one milestone phase step inside [`ItPhasePipeline`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItPhaseStepStatus {
    #[default]
    Pending,
    Active,
    Passed,
    Paused,
    Failed,
    Skipped,
}

impl ItPhaseStepStatus {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Pending => "is-pending",
            Self::Active => "is-active",
            Self::Passed => "is-passed",
            Self::Paused => "is-paused",
            Self::Failed => "is-failed",
            Self::Skipped => "is-skipped",
        }
    }

    const fn icon(self) -> IconId {
        match self {
            Self::Pending => IconId::Clock,
            Self::Active => IconId::Loader,
            Self::Passed => IconId::Check,
            Self::Paused => IconId::Pause,
            Self::Failed => IconId::XCircle,
            Self::Skipped => IconId::Minus,
        }
    }
}

/// Orientation mode for [`ItPhasePipeline`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItPipelineOrientation {
    #[default]
    Horizontal,
    Vertical,
}

/// One ordered phase entry inside [`ItPhasePipeline`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItPhaseStep {
    /// Stable phase identifier passed to `on_select`.
    pub id: String,
    /// Short visible phase label.
    pub label: String,
    /// Execution status controlling icon and semantic tint.
    pub status: ItPhaseStepStatus,
    /// Optional secondary subtitle or short status summary.
    pub subtitle: Option<String>,
    /// Optional loop cycle count rendered with tabular numerals.
    pub cycle_count: Option<u32>,
}

/// Computes the next phase step ID for Arrow/Home/End roving keyboard navigation.
#[must_use]
pub fn next_enabled_phase_step_id(
    steps: &[ItPhaseStep],
    current_id: &str,
    key: &Key,
    vertical: bool,
) -> Option<String> {
    let mv = match (vertical, key) {
        (false, Key::ArrowRight) | (true, Key::ArrowDown) => RovingMove::Next,
        (false, Key::ArrowLeft) | (true, Key::ArrowUp) => RovingMove::Prev,
        (_, Key::Home) => RovingMove::First,
        (_, Key::End) => RovingMove::Last,
        _ => return None,
    };
    let current_idx = steps.iter().position(|s| s.id == current_id);
    let next_idx = roving_next_index(steps, current_idx, mv, |_| false)?;
    steps.get(next_idx).map(|s| s.id.clone())
}

/// Ordered milestone pipeline supporting horizontal/vertical layout and roving selection.
#[component]
pub fn ItPhasePipeline(
    steps: Vec<ItPhaseStep>,
    #[props(optional, into)] active_id: Option<String>,
    #[props(default)] orientation: ItPipelineOrientation,
    #[props(default = "Milestone pipeline".to_string(), into)] aria_label: String,
    #[props(optional)] on_select: Option<EventHandler<String>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let vertical = matches!(orientation, ItPipelineOrientation::Vertical);
    let list_cls = join_classes(
        &["it-pipeline", if vertical { "is-vertical" } else { "" }],
        class.as_deref(),
    );
    let interactive = on_select.is_some();
    let total = steps.len();
    let tab_stop_idx = active_id
        .as_deref()
        .and_then(|id| steps.iter().position(|s| s.id == id))
        .unwrap_or(0);
    let nav_steps = steps.clone();
    let mut mounted = use_signal(BTreeMap::<String, Rc<MountedData>>::new);

    rsx! {
        ol { class: "{list_cls}", aria_label: "{aria_label}",
            for (idx, step) in steps.into_iter().enumerate() {
                {
                    let is_selected = active_id.as_deref() == Some(step.id.as_str());
                    let is_current = is_selected || matches!(step.status, ItPhaseStepStatus::Active);
                    let step_cls = join_classes(
                        &[
                            "it-pipeline-step",
                            step.status.class_name(),
                            if interactive { "is-interactive" } else { "" },
                            if is_selected { "is-selected" } else { "" },
                        ],
                        None,
                    );
                    let id_cb = step.id.clone();
                    let id_key = step.id.clone();
                    let id_mount = step.id.clone();
                    let steps_for_key = nav_steps.clone();
                    let show_connector = idx + 1 < total;
                    let is_stop = idx == tab_stop_idx;

                    rsx! {
                        li { key: "{step.id}", aria_current: is_current.then_some("step"),
                            if interactive {
                                button {
                                    r#type: "button",
                                    class: "{step_cls}",
                                    tabindex: if is_stop { "0" } else { "-1" },
                                    onmounted: move |evt| {
                                        if let Ok(mut map) = mounted.try_write() {
                                            map.insert(id_mount.clone(), evt.data());
                                        }
                                    },
                                    onkeydown: move |evt| {
                                        if let Some(next_id) = next_enabled_phase_step_id(
                                            &steps_for_key,
                                            &id_key,
                                            &evt.key(),
                                            vertical,
                                        ) {
                                            evt.prevent_default();
                                            if let Some(handler) = &on_select {
                                                handler.call(next_id.clone());
                                            }
                                            if let Some(el) = mounted
                                                .try_peek()
                                                .ok()
                                                .and_then(|m| m.get(&next_id).cloned())
                                            {
                                                focus_mounted(el);
                                            }
                                        }
                                    },
                                    onclick: move |_| {
                                        if let Some(handler) = &on_select {
                                            handler.call(id_cb.clone());
                                        }
                                    },
                                    StepInner { step }
                                }
                            } else {
                                div { class: "{step_cls}",
                                    StepInner { step }
                                }
                            }
                            if show_connector {
                                span { class: "it-pipeline-connector", aria_hidden: "true" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StepInner(step: ItPhaseStep) -> Element {
    rsx! {
        span { class: "it-pipeline-marker", aria_hidden: "true",
            ItIcon { id: step.status.icon(), size: IconSize::Xs }
        }
        span { class: "it-pipeline-copy",
            span { "{step.label}" }
            if let Some(ref sub) = step.subtitle {
                span { class: "it-turn-bar-meta", "{sub}" }
            }
        }
        if let Some(cycles) = step.cycle_count {
            ItBadge { tone: ItTone::Neutral, numeric: true, "{cycles}" }
        }
    }
}
