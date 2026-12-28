//! Wave 2B page header (`ItPageHeader`) and filter/action toolbar (`ItToolbar`) primitives.

use dioxus::prelude::*;

use crate::util::join_classes;

/// Standardized page header unifying screen titles, eyebrows, badges, leading controls, and actions.
#[component]
pub fn ItPageHeader(
    #[props(into)] title: String,
    #[props(optional, into)] subtitle: Option<String>,
    #[props(optional, into)] eyebrow: Option<String>,
    #[props(optional)] badge: Option<Element>,
    #[props(optional)] actions: Option<Element>,
    #[props(optional)] leading: Option<Element>,
    #[props(default)] compact: bool,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let compact_cls = if compact { "is-compact" } else { "" };
    let classes = join_classes(&["it-page-header", compact_cls], class.as_deref());

    rsx! {
        header { class: "{classes}",
            div { class: "it-page-header-main",
                if let Some(lead) = leading {
                    div { class: "it-page-header-leading",
                        {lead}
                    }
                }
                div { class: "it-page-header-copy",
                    if let Some(eyebrow_text) = eyebrow {
                        span { class: "it-page-eyebrow", "{eyebrow_text}" }
                    }
                    div { class: "it-page-title-row",
                        h1 { class: "it-page-title", "{title}" }
                        if let Some(badge_el) = badge {
                            {badge_el}
                        }
                    }
                    if let Some(sub_text) = subtitle {
                        p { class: "it-page-subtitle", "{sub_text}" }
                    }
                }
            }
            if let Some(action_nodes) = actions {
                div { class: "it-page-actions",
                    {action_nodes}
                }
            }
        }
    }
}

/// Filter and action toolbar with start/end zones, compact sizing, and responsive wrapping.
#[component]
pub fn ItToolbar(
    #[props(optional)] start: Option<Element>,
    #[props(optional)] end: Option<Element>,
    #[props(default)] compact: bool,
    #[props(default = true)] wrap: bool,
    #[props(default = "Toolbar".to_string(), into)] aria_label: String,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let compact_cls = if compact { "is-compact" } else { "" };
    let wrap_cls = if wrap { "is-wrap" } else { "" };
    let classes = join_classes(&["it-toolbar", compact_cls, wrap_cls], class.as_deref());
    let has_slots = start.is_some() || end.is_some();

    rsx! {
        div {
            class: "{classes}",
            role: "toolbar",
            aria_label: "{aria_label}",
            if has_slots {
                div { class: "it-toolbar-group is-start",
                    if let Some(start_nodes) = start {
                        {start_nodes}
                    }
                    {children}
                }
                if let Some(end_nodes) = end {
                    div { class: "it-toolbar-group is-end",
                        {end_nodes}
                    }
                }
            } else {
                {children}
            }
        }
    }
}
