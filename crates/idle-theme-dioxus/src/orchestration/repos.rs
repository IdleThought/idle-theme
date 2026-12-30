//! Specialized pinned repository sidebar panel (`ItRepoPinSidebar`).

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::data::{ItBadge, ItStatusDot, ItTone};
use crate::icon::ItIcon;
use crate::shell_nav::{ItNavGroup, ItNavLinkFrame, ItSidebar, it_nav_item_class};
use crate::util::join_classes;

/// Health dot tone for one pinned repository in [`ItRepoPinSidebar`].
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

/// One repository row displayed inside [`ItRepoPinSidebar`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItPinnedRepoItem {
    /// Stable repository identifier.
    pub id: String,
    /// Display repository name.
    pub name: String,
    /// Shortened path hint shown on tooltip or metadata.
    pub path_hint: String,
    /// Active git branch name when known.
    pub branch: Option<String>,
    /// Whether the repository is pinned.
    pub pinned: bool,
    /// Optional active phase label badge.
    pub active_phase_label: Option<String>,
    /// Live MCP/guard/session health tone.
    pub health: ItRepoHealthTone,
}

/// Sidebar panel displaying pinned repositories, branch, health dot, pin toggle, and Add CTA.
#[component]
pub fn ItRepoPinSidebar(
    repos: Vec<ItPinnedRepoItem>,
    #[props(optional, into)] active_repo_id: Option<String>,
    #[props(default)] collapsed: bool,
    #[props(default)] wide: bool,
    #[props(default = "Pinned repositories".to_string(), into)] aria_label: String,
    #[props(optional)] on_select_repo: Option<EventHandler<String>>,
    #[props(optional)] on_toggle_pin: Option<EventHandler<String>>,
    #[props(optional)] on_add_repo: Option<EventHandler<()>>,
    #[props(optional)] on_toggle_collapse: Option<EventHandler<()>>,
    #[props(optional)] footer: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-repo-sidebar"], class.as_deref());
    let header_el = Some(rsx! {
        div { class: "it-repo-sidebar-head",
            if !collapsed {
                strong { "Repositories" }
            }
            if on_add_repo.is_some() {
                ItIconButton {
                    icon: IconId::Plus,
                    aria_label: "Add repository".to_string(),
                    size: ItButtonSize::Sm,
                    variant: ItIconButtonVariant::Ghost,
                    onclick: move |_| {
                        if let Some(handler) = &on_add_repo {
                            handler.call(());
                        }
                    },
                }
            }
        }
    });

    rsx! {
        ItSidebar {
            collapsed: collapsed,
            wide: wide,
            aria_label: aria_label,
            on_toggle_collapse: on_toggle_collapse,
            header: header_el,
            footer: footer,
            class: classes,
            ItNavGroup { label: (!collapsed).then(|| "Pinned".to_string()),
                for repo in repos {
                    {
                        let active = active_repo_id.as_deref() == Some(repo.id.as_str());
                        let select_id = repo.id.clone();
                        let pin_id = repo.id.clone();
                        let path_hint = repo.path_hint.trim();
                        let base_tip = match repo.branch {
                            Some(ref br) => format!("{} ({br})", repo.name),
                            None => repo.name.clone(),
                        };
                        let tooltip_text = if collapsed {
                            if path_hint.is_empty() {
                                Some(base_tip.clone())
                            } else {
                                Some(format!("{base_tip} — {path_hint}"))
                            }
                        } else if !path_hint.is_empty() {
                            Some(path_hint.to_string())
                        } else {
                            None
                        };
                        let main_cls = it_nav_item_class(active, false, Some("it-repo-row-main"));
                        let has_pin = !collapsed && on_toggle_pin.is_some();
                        let row_cls = if has_pin {
                            "it-repo-row has-pin"
                        } else {
                            "it-repo-row"
                        };
                        let pin_label = if repo.pinned {
                            format!("Unpin {}", repo.name)
                        } else {
                            format!("Pin {}", repo.name)
                        };

                        let btn = rsx! {
                            button {
                                r#type: "button",
                                class: "{main_cls}",
                                aria_current: active.then_some("page"),
                                aria_label: if collapsed { tooltip_text.clone() } else { None },
                                onclick: move |_| {
                                    if let Some(handler) = &on_select_repo {
                                        handler.call(select_id.clone());
                                    }
                                },
                                if collapsed {
                                    ItStatusDot {
                                        tone: repo.health.to_it_tone(),
                                        pulse: repo.health.is_pulsing(),
                                    }
                                    ItIcon { id: IconId::FolderGit, size: IconSize::Sm }
                                } else {
                                    span { class: "it-repo-row-copy",
                                        ItStatusDot {
                                            tone: repo.health.to_it_tone(),
                                            pulse: repo.health.is_pulsing(),
                                        }
                                        ItIcon { id: IconId::FolderGit, size: IconSize::Xs }
                                        span { class: "it-repo-row-name", "{repo.name}" }
                                    }
                                    if repo.branch.is_some() || repo.active_phase_label.is_some() {
                                        span { class: "it-repo-row-meta",
                                            if let Some(ref br) = repo.branch {
                                                ItIcon { id: IconId::GitBranch, size: IconSize::Xs }
                                                span { "{br}" }
                                            }
                                            if let Some(ref phase) = repo.active_phase_label {
                                                ItBadge { tone: repo.health.to_it_tone(),
                                                    "{phase}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        };

                        rsx! {
                            div { key: "{repo.id}", class: "{row_cls}",
                                ItNavLinkFrame {
                                    label: repo.name.clone(),
                                    collapsed: collapsed,
                                    tooltip: tooltip_text,
                                    {btn}
                                }
                                if has_pin {
                                    ItIconButton {
                                        icon: IconId::Pin,
                                        aria_label: pin_label,
                                        size: ItButtonSize::Sm,
                                        variant: ItIconButtonVariant::Ghost,
                                        active: repo.pinned,
                                        pressed: Some(repo.pinned),
                                        class: "it-repo-pin-btn".to_string(),
                                        onclick: move |_| {
                                            if let Some(handler) = &on_toggle_pin {
                                                handler.call(pin_id.clone());
                                            }
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
