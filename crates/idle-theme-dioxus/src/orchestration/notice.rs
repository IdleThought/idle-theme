//! Structured pause/guard blocking notice (`ItBlockingNotice`).

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::{ItButton, ItButtonSize, ItButtonVariant};
use crate::feedback::{ItSpinner, ItSpinnerSize};
use crate::icon::ItIcon;
use crate::util::join_classes;

/// Severity styling variants for [`ItBlockingNotice`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItBlockingSeverity {
    #[default]
    Warn,
    Danger,
    Info,
}

impl ItBlockingSeverity {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Warn => "is-warn",
            Self::Danger => "is-danger",
            Self::Info => "is-info",
        }
    }

    const fn default_icon(self) -> IconId {
        match self {
            Self::Warn => IconId::AlertTriangle,
            Self::Danger => IconId::AlertCircle,
            Self::Info => IconId::Info,
        }
    }
}

/// One offender/diagnostic key-value row displayed inside [`ItBlockingNotice`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItBlockingDetailItem {
    /// Label describing the field (e.g. `"PID 4820"` or `"Source"`).
    pub key: String,
    /// Primary monospace value (e.g. path, port, or process name).
    pub value: String,
    /// Optional secondary hint text.
    pub secondary: Option<String>,
}

/// Structured guard/pause notice with offender details and Resume/Override actions.
#[component]
pub fn ItBlockingNotice(
    #[props(default)] severity: ItBlockingSeverity,
    #[props(optional)] icon: Option<IconId>,
    #[props(into)] heading: String,
    #[props(into)] message: String,
    #[props(default)] details: Vec<ItBlockingDetailItem>,
    #[props(default)] polling: bool,
    #[props(optional, into)] primary_label: Option<String>,
    #[props(default)] primary_disabled: bool,
    #[props(optional, into)] secondary_label: Option<String>,
    #[props(default)] live: bool,
    #[props(optional)] on_primary: Option<EventHandler<()>>,
    #[props(optional)] on_secondary: Option<EventHandler<()>>,
    #[props(optional)] extra_actions: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(
        &["it-blocking-notice", severity.class_name()],
        class.as_deref(),
    );
    let icon_id = icon.unwrap_or_else(|| severity.default_icon());
    let has_actions =
        primary_label.is_some() || secondary_label.is_some() || extra_actions.is_some();

    rsx! {
        div {
            class: "{classes}",
            role: if live { "alert" } else { "region" },
            aria_label: (!live).then_some(heading.clone()),
            div { class: "it-blocking-head",
                div { class: "it-blocking-identity",
                    ItIcon { id: icon_id, size: IconSize::Sm }
                    strong { "{heading}" }
                }
                if polling {
                    ItSpinner {
                        size: ItSpinnerSize::Sm,
                        decorative: live,
                        aria_label: "Checking guard status".to_string(),
                    }
                }
            }
            p { class: "it-blocking-body", "{message}" }
            if !details.is_empty() {
                dl { class: "it-blocking-details",
                    for (idx, item) in details.into_iter().enumerate() {
                        div { key: "{idx}", class: "it-blocking-row",
                            dt { "{item.key}" }
                            dd { class: "it-num",
                                "{item.value}"
                                if let Some(ref sec) = item.secondary {
                                    span { class: "it-blocking-secondary", " ({sec})" }
                                }
                            }
                        }
                    }
                }
            }
            if has_actions {
                div { class: "it-blocking-actions",
                    if let Some(label) = primary_label {
                        ItButton {
                            variant: ItButtonVariant::Primary,
                            size: ItButtonSize::Sm,
                            disabled: primary_disabled,
                            onclick: move |_| {
                                if !primary_disabled && let Some(handler) = &on_primary {
                                    handler.call(());
                                }
                            },
                            "{label}"
                        }
                    }
                    if let Some(label) = secondary_label {
                        ItButton {
                            variant: ItButtonVariant::Ghost,
                            size: ItButtonSize::Sm,
                            onclick: move |_| {
                                if let Some(handler) = &on_secondary {
                                    handler.call(());
                                }
                            },
                            "{label}"
                        }
                    }
                    if let Some(extra) = extra_actions {
                        {extra}
                    }
                }
            }
        }
    }
}
