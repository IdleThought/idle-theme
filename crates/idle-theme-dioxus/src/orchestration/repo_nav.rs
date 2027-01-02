//! Readable two-row sidebar repository navigation card (`ItRepoNavItem`).

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::data::{ItBadge, ItStatusDot, ItTone};
use crate::icon::ItIcon;
use crate::overlays::ItTooltipPlacement;
use crate::tooltip::wrap_optional_tooltip;
use crate::util::{bool_attr, join_classes};

/// Health dot tone for one repository row in [`ItRepoNavItem`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItRepoHealthTone {
    #[default]
    Idle,
    Ready,
    Busy,
    Warn,
    Error,
}

impl ItRepoHealthTone {
    pub(crate) const fn to_it_tone(self) -> ItTone {
        match self {
            Self::Idle => ItTone::Muted,
            Self::Ready => ItTone::Safe,
            Self::Busy => ItTone::Accent,
            Self::Warn => ItTone::Warn,
            Self::Error => ItTone::Danger,
        }
    }

    pub(crate) const fn is_pulsing(self) -> bool {
        matches!(self, Self::Busy)
    }
}

/// Character count above which an expanded [`ItRepoNavItem`] shows a full-name tooltip.
pub const LONG_REPO_NAME_THRESHOLD: usize = 24;

/// Additional compact metadata pill rendered on row 2 of [`ItRepoNavItem`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItRepoMetaPill {
    /// Short pill text (e.g. `"P2"` or `"v0.2"`).
    pub label: String,
    /// Optional leading canonical icon.
    pub icon: Option<IconId>,
    /// Semantic badge tone.
    pub tone: ItTone,
    /// Applies tabular numerals (`.it-num`) when `true`.
    pub numeric: bool,
}

impl ItRepoMetaPill {
    /// Creates a neutral metadata pill with plain text.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            tone: ItTone::Neutral,
            numeric: false,
        }
    }
}

fn resolve_repo_tooltip(
    name: &str,
    branch: Option<&str>,
    collapsed: bool,
    explicit: Option<&str>,
) -> Option<String> {
    if let Some(trimmed) = explicit.map(str::trim).filter(|s| !s.is_empty()) {
        return Some(trimmed.to_string());
    }
    if collapsed {
        return Some(match branch.map(str::trim).filter(|s| !s.is_empty()) {
            Some(br) => format!("{name} ({br})"),
            None => name.to_string(),
        });
    }
    (name.chars().count() > LONG_REPO_NAME_THRESHOLD).then(|| name.to_string())
}

/// Two-row sidebar repository card giving the full repo name priority over row-2 metadata pills.
#[component]
pub fn ItRepoNavItem(
    #[props(into)] name: String,
    #[props(default)] health: ItRepoHealthTone,
    #[props(default)] active: bool,
    #[props(default)] disabled: bool,
    #[props(default)] collapsed: bool,
    #[props(optional, into)] branch: Option<String>,
    #[props(optional)] dirty_count: Option<usize>,
    #[props(optional)] run_count: Option<usize>,
    #[props(default)] extra_pills: Vec<ItRepoMetaPill>,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(optional)] trailing: Option<Element>,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let has_trailing = !collapsed && trailing.is_some();
    let item_cls = join_classes(
        &[
            "it-repo-nav-item",
            if active { "is-active" } else { "" },
            if disabled { "is-disabled" } else { "" },
            if has_trailing { "has-trailing" } else { "" },
        ],
        class.as_deref(),
    );
    let branch_clean = branch
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let dirty_val = dirty_count.filter(|&c| c > 0);
    let run_val = run_count.filter(|&c| c > 0);
    let has_meta = branch_clean.is_some()
        || dirty_val.is_some()
        || run_val.is_some()
        || !extra_pills.is_empty();
    let tip = resolve_repo_tooltip(
        &name,
        branch_clean.as_deref(),
        collapsed,
        tooltip.as_deref(),
    );
    let tone = health.to_it_tone();
    let pulse = health.is_pulsing();

    let trigger = rsx! {
        button {
            r#type: "button",
            class: "it-nav-item it-repo-nav-trigger",
            aria_current: active.then_some("page"),
            aria_label: collapsed.then_some(name.clone()),
            aria_disabled: disabled.then_some(bool_attr(true)),
            disabled: disabled,
            onclick: move |evt| {
                if !disabled && let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            if collapsed {
                ItStatusDot { tone: tone, pulse: pulse }
                ItIcon { id: IconId::FolderGit, size: IconSize::Sm }
            } else {
                span { class: "it-repo-nav-top",
                    ItStatusDot { tone: tone, pulse: pulse }
                    span { class: "it-repo-nav-name", "{name}" }
                }
                if has_meta {
                    span { class: "it-repo-nav-meta",
                        if let Some(ref br) = branch_clean {
                            ItBadge {
                                tone: ItTone::Neutral,
                                leading_icon: IconId::GitBranch,
                                class: "it-repo-nav-pill".to_string(),
                                "{br}"
                            }
                        }
                        if let Some(n) = dirty_val {
                            ItBadge {
                                tone: ItTone::Warn,
                                numeric: true,
                                class: "it-repo-nav-pill".to_string(),
                                "{n} dirty"
                            }
                        }
                        if let Some(n) = run_val {
                            ItBadge {
                                tone: ItTone::Neutral,
                                numeric: true,
                                class: "it-repo-nav-pill".to_string(),
                                "{n} .run"
                            }
                        }
                        for (idx, pill) in extra_pills.into_iter().enumerate() {
                            ItBadge {
                                key: "{idx}",
                                tone: pill.tone,
                                leading_icon: pill.icon,
                                numeric: pill.numeric,
                                class: "it-repo-nav-pill".to_string(),
                                "{pill.label}"
                            }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        div { class: "{item_cls}",
            {wrap_optional_tooltip(tip, ItTooltipPlacement::Right, false, true, trigger)}
            if !collapsed && let Some(trail_el) = trailing {
                div { class: "it-repo-nav-trailing",
                    {trail_el}
                }
            }
        }
    }
}
