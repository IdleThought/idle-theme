//! Category B — Container primitives: card, panel, KPI tile, disclosure, and tab bar.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::ItButtonSize;
use crate::data::{ItBadge, ItTone};
use crate::icon::ItIcon;
use crate::util::{bool_attr, join_classes};

pub use crate::tiles::{ItKpiTile, ItKpiVariant};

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

impl ItTabItem {
    /// Creates an enabled tab item without icon or badge.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            count: None,
            disabled: false,
        }
    }

    /// Attaches a leading [`IconId`].
    #[must_use]
    pub const fn icon(mut self, icon: IconId) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Attaches a trailing numeric count badge.
    #[must_use]
    pub const fn badge(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// Marks the tab disabled when `true`.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Plane 1 surface card container (zero `backdrop-filter`).
#[component]
pub fn ItCard(
    #[props(default)] variant: ItCardVariant,
    #[props(optional, into)] heading: Option<String>,
    #[props(optional, into)] subtitle: Option<String>,
    #[props(optional)] header: Option<Element>,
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
    let has_title_group = header.is_some() || subtitle.is_some();
    let has_head = heading.is_some() || has_title_group || actions.is_some();

    rsx! {
        section {
            class: "{classes}",
            tabindex: interactive.then_some("0"),
            if has_head {
                div { class: "it-card-head",
                    if has_title_group {
                        div { class: "it-card-title-group",
                            if let Some(custom_head) = header {
                                {custom_head}
                            }
                            if let Some(text) = heading {
                                h3 { class: "it-card-title", "{text}" }
                            }
                            if let Some(sub) = subtitle {
                                p { class: "it-card-subtitle", "{sub}" }
                            }
                        }
                    } else if let Some(text) = heading {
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

/// Native `<details>/<summary>` collapsible disclosure / accordion row with optional trailing slot.
#[component]
pub fn ItDisclosure(
    #[props(into)] summary: String,
    #[props(default)] open: bool,
    #[props(default)] variant: ItDisclosureVariant,
    #[props(optional)] trailing: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-disclosure", variant.class_name()], class.as_deref());
    rsx! {
        details { class: "{classes}", open: open,
            summary { class: "it-disclosure-summary",
                span { "{summary}" }
                if let Some(trail) = trailing {
                    span { class: "it-disclosure-trailing",
                        {trail}
                        ItIcon {
                            id: IconId::ChevronRight,
                            size: IconSize::Sm,
                            class: "it-disclosure-chevron",
                        }
                    }
                } else {
                    ItIcon {
                        id: IconId::ChevronRight,
                        size: IconSize::Sm,
                        class: "it-disclosure-chevron",
                    }
                }
            }
            div { class: "it-disclosure-body",
                {children}
            }
        }
    }
}

/// Accessible tab bar supporting underline, pill, and vertical rail variants plus size parity.
#[component]
pub fn ItTabBar(
    items: Vec<ItTabItem>,
    #[props(into)] active_id: String,
    #[props(default)] variant: ItTabVariant,
    #[props(default)] size: ItButtonSize,
    #[props(default = "Tabs".to_string(), into)] aria_label: String,
    #[props(optional)] on_select: Option<EventHandler<String>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(
        &["it-tabs", variant.class_name(), size.class_name()],
        class.as_deref(),
    );
    let icon_size = size.icon_size();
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
                                ItIcon { id: icon_id, size: icon_size }
                            }
                            span { "{item.label}" }
                            if let Some(count) = item.count {
                                ItBadge { tone: ItTone::Neutral, numeric: true, "{count}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
