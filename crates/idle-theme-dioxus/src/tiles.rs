//! Composable Wave 2A tile surface (`ItTile`, `ItTileHeader`) and upgraded `ItKpiTile` v2.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::data::{ItBadge, ItTone};
use crate::icon::ItIcon;
use crate::overlays::{ItInfoTip, ItTooltip, ItTooltipPlacement};
use crate::tooltip::wrap_optional_tooltip;
use crate::util::{bool_attr, is_activate_key, join_classes};

/// Semantic accent tones for [`ItTile`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItTileTone {
    #[default]
    Default,
    Accent,
    Safe,
    Warn,
    Danger,
    Info,
}

impl ItTileTone {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Accent => "is-accent",
            Self::Safe => "is-safe",
            Self::Warn => "is-warn",
            Self::Danger => "is-danger",
            Self::Info => "is-info",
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

/// Structured header compound subcomponent for [`ItTile`].
#[component]
pub fn ItTileHeader(
    #[props(optional, into)] eyebrow: Option<String>,
    #[props(optional, into)] title: Option<String>,
    #[props(optional)] icon: Option<IconId>,
    #[props(optional)] actions: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-tile-head"], class.as_deref());
    let has_titles = eyebrow.is_some() || title.is_some();
    rsx! {
        div { class: "{classes}",
            if let Some(icon_id) = icon {
                span { class: "it-tile-icon",
                    ItIcon { id: icon_id, size: IconSize::Sm }
                }
            }
            if has_titles {
                div { class: "it-tile-title-group",
                    if let Some(eyebrow_text) = eyebrow {
                        span { class: "it-tile-eyebrow", "{eyebrow_text}" }
                    }
                    if let Some(title_text) = title {
                        h4 { class: "it-tile-title", "{title_text}" }
                    }
                }
            }
            if let Some(action_nodes) = actions {
                div { class: "it-tile-actions",
                    {action_nodes}
                }
            }
        }
    }
}

/// Composable Plane 1 tile surface replacing fragmented app-local metric/verdict/peer tiles.
#[component]
pub fn ItTile(
    #[props(default)] tone: ItTileTone,
    #[props(default)] interactive: bool,
    #[props(default)] selected: bool,
    #[props(optional)] header: Option<Element>,
    #[props(optional)] footer: Option<Element>,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional)] on_activate: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let clickable = onclick.is_some() || on_activate.is_some();
    let is_interactive = interactive || clickable;
    let classes = join_classes(
        &[
            "it-tile",
            tone.class_name(),
            if is_interactive { "is-interactive" } else { "" },
            if selected { "is-selected" } else { "" },
        ],
        class.as_deref(),
    );

    let tile = rsx! {
        div {
            class: "{classes}",
            role: clickable.then_some("button"),
            tabindex: is_interactive.then_some("0"),
            aria_pressed: clickable.then_some(bool_attr(selected)),
            onclick: move |evt| {
                if let Some(handler) = &onclick {
                    handler.call(evt);
                }
                if let Some(handler) = &on_activate {
                    handler.call(());
                }
            },
            onkeydown: move |evt| {
                if clickable && is_activate_key(&evt.key()) {
                    evt.prevent_default();
                    if let Some(handler) = &on_activate {
                        handler.call(());
                    }
                }
            },
            if let Some(head) = header {
                {head}
            }
            div { class: "it-tile-body",
                {children}
            }
            if let Some(foot) = footer {
                div { class: "it-tile-foot",
                    {foot}
                }
            }
        }
    };
    wrap_optional_tooltip(tooltip, tooltip_placement, tooltip_multiline, true, tile)
}

/// Compact KPI/stat block enforcing tabular numerals (`.it-num`) with optional icon, badge, tooltip, and footer.
#[component]
pub fn ItKpiTile(
    #[props(into)] label: String,
    #[props(into)] value: String,
    #[props(optional, into)] delta: Option<String>,
    #[props(default)] variant: ItKpiVariant,
    #[props(optional, into)] info_tip: Option<String>,
    #[props(optional)] icon: Option<IconId>,
    #[props(optional)] trend_tone: Option<ItTone>,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional)] footer: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-kpi", variant.class_name()], class.as_deref());
    let tile = rsx! {
        div { class: "{classes}",
            div { class: "it-kpi-label",
                if let Some(icon_id) = icon {
                    ItIcon { id: icon_id, size: IconSize::Xs }
                }
                span { "{label}" }
                if let Some(tip) = info_tip {
                    ItInfoTip { content: tip, aria_label: format!("Info: {label}") }
                }
            }
            div { class: "it-kpi-value it-num", "{value}" }
            if let Some(delta_text) = delta {
                if let Some(tone) = trend_tone {
                    div { class: "it-kpi-delta",
                        ItBadge { tone: tone, numeric: true, "{delta_text}" }
                    }
                } else {
                    div { class: "it-kpi-delta it-num", "{delta_text}" }
                }
            }
            if let Some(foot) = footer {
                div { class: "it-kpi-foot",
                    {foot}
                }
            }
        }
    };

    if let Some(tip_text) = tooltip {
        rsx! {
            ItTooltip {
                content: tip_text,
                placement: tooltip_placement,
                multiline: tooltip_multiline,
                block: true,
                {tile}
            }
        }
    } else {
        tile
    }
}
