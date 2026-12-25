//! Category B — Container primitives: card, panel, KPI tile, disclosure, and tab bar.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::data::{ItBadge, ItTone};
use crate::icon::ItIcon;
use crate::overlays::ItInfoTip;
use crate::util::{bool_attr, join_classes};

/// Surface styling variants for Plane 1 [`ItCard`] (zero `backdrop-filter`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItCardVariant {
    #[default]
    Default,
    Elevated,
    Hero,
    Dashed,
    Accent,
}

impl ItCardVariant {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Elevated => "is-elevated",
            Self::Hero => "is-hero",
            Self::Dashed => "is-dashed",
            Self::Accent => "is-accent",
        }
    }
}

/// Visual emphasis variants for [`ItKpiTile`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItKpiVariant {
    #[default]
    Default,
    Bordered,
    Safe,
    Warn,
    Danger,
}

impl ItKpiVariant {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Bordered => "is-bordered",
            Self::Safe => "is-safe",
            Self::Warn => "is-warn",
            Self::Danger => "is-danger",
        }
    }
}

/// Visual container styles for [`ItDisclosure`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItDisclosureVariant {
    #[default]
    Subtle,
    Card,
    InlineRow,
}

impl ItDisclosureVariant {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Subtle => "",
            Self::Card => "is-card",
            Self::InlineRow => "is-inline-row",
        }
    }
}

/// Visual tab indicator styles for [`ItTabBar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItTabVariant {
    #[default]
    Underline,
    Pill,
    Rail,
}

impl ItTabVariant {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Underline => "is-underline",
            Self::Pill => "is-pill",
            Self::Rail => "is-rail",
        }
    }

    const fn orientation(self) -> &'static str {
        match self {
            Self::Rail => "vertical",
            Self::Underline | Self::Pill => "horizontal",
        }
    }
}

/// Metadata describing one tab item inside [`ItTabBar`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItTabItem {
    /// Stable tab identifier.
    pub id: String,
    /// Visible tab label.
    pub label: String,
    /// Optional leading icon.
    pub icon: Option<IconId>,
    /// Optional trailing count badge.
    pub count: Option<usize>,
    /// Disables selection when `true`.
    pub disabled: bool,
}

/// Plane 1 surface card container (zero `backdrop-filter`).
#[component]
pub fn ItCard(
    #[props(default)] variant: ItCardVariant,
    #[props(optional, into)] heading: Option<String>,
    #[props(optional)] actions: Option<Element>,
    #[props(optional)] footer: Option<Element>,
    #[props(default)] interactive: bool,
    #[props(default)] dragging: bool,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let interactive_cls = if interactive { "is-interactive" } else { "" };
    let dragging_cls = if dragging { "is-dragging" } else { "" };
    let classes = join_classes(
        &[
            "it-card",
            variant.class_name(),
            interactive_cls,
            dragging_cls,
        ],
        class.as_deref(),
    );
    let has_head = heading.is_some() || actions.is_some();

    rsx! {
        section {
            class: "{classes}",
            tabindex: interactive.then_some("0"),
            if has_head {
                div { class: "it-card-head",
                    if let Some(text) = heading {
                        h3 { class: "it-card-title", "{text}" }
                    }
                    if let Some(action_nodes) = actions {
                        div { class: "it-btn-group",
                            {action_nodes}
                        }
                    }
                }
            }
            div { class: "it-card-body",
                {children}
            }
            if let Some(foot) = footer {
                div { class: "it-card-foot",
                    {foot}
                }
            }
        }
    }
}

/// Borderless semantic panel/section grouping a heading, description, and body content.
#[component]
pub fn ItPanel(
    #[props(optional, into)] heading: Option<String>,
    #[props(optional, into)] description: Option<String>,
    #[props(optional)] actions: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-panel"], class.as_deref());
    let has_head = heading.is_some() || description.is_some() || actions.is_some();
    rsx! {
        section { class: "{classes}",
            if has_head {
                div { class: "it-panel-head",
                    div {
                        if let Some(text) = heading {
                            h2 { class: "it-panel-title", "{text}" }
                        }
                        if let Some(desc) = description {
                            p { class: "it-panel-desc", "{desc}" }
                        }
                    }
                    if let Some(action_nodes) = actions {
                        div { class: "it-btn-group",
                            {action_nodes}
                        }
                    }
                }
            }
            {children}
        }
    }
}

/// Compact KPI/stat block enforcing tabular numerals (`.it-num`).
#[component]
pub fn ItKpiTile(
    #[props(into)] label: String,
    #[props(into)] value: String,
    #[props(optional, into)] delta: Option<String>,
    #[props(default)] variant: ItKpiVariant,
    #[props(optional, into)] info_tip: Option<String>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-kpi", variant.class_name()], class.as_deref());
    rsx! {
        div { class: "{classes}",
            div { class: "it-kpi-label",
                span { "{label}" }
                if let Some(tip) = info_tip {
                    ItInfoTip { content: tip, aria_label: format!("Info: {label}") }
                }
            }
            div { class: "it-kpi-value it-num", "{value}" }
            if let Some(delta_text) = delta {
                div { class: "it-kpi-delta it-num", "{delta_text}" }
            }
        }
    }
}

/// Native `<details>/<summary>` collapsible disclosure / accordion row.
#[component]
pub fn ItDisclosure(
    #[props(into)] summary: String,
    #[props(default)] open: bool,
    #[props(default)] variant: ItDisclosureVariant,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-disclosure", variant.class_name()], class.as_deref());
    rsx! {
        details { class: "{classes}", open: open,
            summary { class: "it-disclosure-summary",
                span { "{summary}" }
                ItIcon {
                    id: IconId::ChevronRight,
                    size: IconSize::Sm,
                    class: "it-disclosure-chevron",
                }
            }
            div { class: "it-disclosure-body",
                {children}
            }
        }
    }
}

/// Accessible tab bar supporting underline, pill, and vertical rail variants.
#[component]
pub fn ItTabBar(
    items: Vec<ItTabItem>,
    #[props(into)] active_id: String,
    #[props(default)] variant: ItTabVariant,
    #[props(default = "Tabs".to_string(), into)] aria_label: String,
    #[props(optional)] on_select: Option<EventHandler<String>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-tabs", variant.class_name()], class.as_deref());
    rsx! {
        div {
            class: "{classes}",
            role: "tablist",
            aria_label: "{aria_label}",
            aria_orientation: variant.orientation(),
            for item in items {
                {
                    let is_active = item.id == active_id;
                    let active_cls = if is_active { "is-active" } else { "" };
                    let tab_cls = join_classes(&["it-tab", active_cls], None);
                    let id_for_cb = item.id.clone();
                    rsx! {
                        button {
                            key: "{item.id}",
                            r#type: "button",
                            role: "tab",
                            class: "{tab_cls}",
                            aria_selected: bool_attr(is_active),
                            aria_disabled: item.disabled.then_some("true"),
                            tabindex: if is_active { "0" } else { "-1" },
                            disabled: item.disabled,
                            onclick: move |_| {
                                if let Some(handler) = &on_select {
                                    handler.call(id_for_cb.clone());
                                }
                            },
                            if let Some(icon_id) = item.icon {
                                ItIcon { id: icon_id, size: IconSize::Sm }
                            }
                            span { "{item.label}" }
                            if let Some(count) = item.count {
                                ItBadge { tone: ItTone::Neutral, "{count}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
