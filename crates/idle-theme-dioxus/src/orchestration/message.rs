//! Structured Plane 1 agent message card (`ItAgentMessage`).

use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::containers::ItDisclosure;
use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::data::{ItBadge, ItTone};
use crate::orchestration::bar::ItAgentRole;
use crate::signal::{ItAvatar, ItAvatarSize, ItChip};
use crate::util::join_classes;

/// Delivery or lifecycle status for one [`ItAgentMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItMessageStatus {
    #[default]
    Complete,
    Streaming,
    Aborted,
    Error,
}

impl ItMessageStatus {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Complete => "",
            Self::Streaming => "is-streaming",
            Self::Aborted => "is-aborted",
            Self::Error => "is-error",
        }
    }

    const fn badge_info(self) -> Option<(&'static str, ItTone)> {
        match self {
            Self::Complete => None,
            Self::Streaming => Some(("Streaming", ItTone::Accent)),
            Self::Aborted => Some(("Aborted", ItTone::Warn)),
            Self::Error => Some(("Error", ItTone::Danger)),
        }
    }
}

/// File or QA artifact attached to a rendered [`ItAgentMessage`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItMessageAttachment {
    /// Stable attachment identifier passed to `on_open_attachment`.
    pub id: String,
    /// Display filename or title.
    pub label: String,
    /// Short media/kind label (e.g. `"MP4"`, `"PNG"`, `"DIFF"`).
    pub kind_label: String,
    /// Optional human-readable file size.
    pub size_label: Option<String>,
    /// Canonical icon displayed on the chip.
    pub icon: IconId,
}

/// Compact parsed routing footer badge replacing raw machine markers in chat views.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItRoutingBadge {
    /// Next-step target identifier (e.g. `"ANTIGRAVITY"`, `"VERIFY_ONLY"`).
    pub target: String,
    /// One-sentence human summary of the transition.
    pub summary: String,
    /// Semantic tone applied to the routing badge.
    pub tone: ItTone,
}

/// Plane 1 message card with role accent stripe, metadata, routing badge, and attachments.
#[component]
pub fn ItAgentMessage(
    role: ItAgentRole,
    #[props(into)] author_label: String,
    #[props(optional, into)] model_label: Option<String>,
    #[props(optional, into)] timestamp: Option<String>,
    #[props(default)] status: ItMessageStatus,
    #[props(optional)] routing: Option<ItRoutingBadge>,
    #[props(default)] attachments: Vec<ItMessageAttachment>,
    #[props(optional)] raw_details: Option<Element>,
    #[props(optional)] on_copy: Option<EventHandler<()>>,
    #[props(optional)] on_open_attachment: Option<EventHandler<String>>,
    #[props(optional)] actions: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(
        &["it-msg", role.message_class(), status.class_name()],
        class.as_deref(),
    );
    let article_label = format!("{author_label} message");
    let has_attachments = !attachments.is_empty();
    let has_foot = routing.is_some() || raw_details.is_some();

    rsx! {
        article { class: "{classes}", aria_label: "{article_label}",
            header { class: "it-msg-head",
                div { class: "it-msg-identity",
                    ItAvatar { icon: role.icon(), size: ItAvatarSize::Sm }
                    strong { "{author_label}" }
                    if let Some(ref model) = model_label {
                        ItBadge { tone: role.badge_tone(), "{model}" }
                    }
                    if let Some((lbl, tone)) = status.badge_info() {
                        ItBadge { tone: tone, "{lbl}" }
                    }
                }
                div { class: "it-msg-meta",
                    if let Some(ref ts) = timestamp {
                        span { class: "it-num", "{ts}" }
                    }
                    if let Some(action_nodes) = actions {
                        {action_nodes}
                    }
                    if on_copy.is_some() {
                        ItIconButton {
                            icon: IconId::Copy,
                            aria_label: "Copy message".to_string(),
                            size: ItButtonSize::Sm,
                            variant: ItIconButtonVariant::Ghost,
                            onclick: move |_| {
                                if let Some(handler) = &on_copy {
                                    handler.call(());
                                }
                            },
                        }
                    }
                }
            }
            div { class: "it-msg-body",
                {children}
            }
            if has_attachments {
                div { class: "it-msg-attachments",
                    for att in attachments {
                        {
                            let att_id = att.id.clone();
                            let clickable = on_open_attachment.is_some();
                            let chip_text = match att.size_label {
                                Some(ref sz) => format!("{} ({}, {sz})", att.label, att.kind_label),
                                None => format!("{} ({})", att.label, att.kind_label),
                            };
                            if clickable {
                                rsx! {
                                    ItChip {
                                        key: "{att.id}",
                                        label: chip_text,
                                        leading_icon: att.icon,
                                        interactive: true,
                                        onclick: move |_| {
                                            if let Some(handler) = &on_open_attachment {
                                                handler.call(att_id.clone());
                                            }
                                        },
                                    }
                                }
                            } else {
                                rsx! {
                                    ItChip {
                                        key: "{att.id}",
                                        label: chip_text,
                                        leading_icon: att.icon,
                                        interactive: false,
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if has_foot {
                footer { class: "it-msg-foot",
                    if let Some(route) = routing {
                        ItBadge { tone: route.tone, wrap: true, tooltip: route.summary.clone(),
                            "{route.target}"
                        }
                    }
                    if let Some(details) = raw_details {
                        ItDisclosure { summary: "Raw details".to_string(),
                            {details}
                        }
                    }
                }
            }
        }
    }
}
