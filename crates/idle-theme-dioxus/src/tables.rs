//! Wave 2C composable table primitives (`ItTable`, `ItSortHeader`, `ItTableEmptyRow`).

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::icon::ItIcon;
use crate::overlays::ItTooltip;
use crate::util::join_classes;

/// Horizontal cell alignment shared across [`ItSortHeader`] and [`ItChartYAxis`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItTableAlign {
    #[default]
    Left,
    Right,
    Center,
}

impl ItTableAlign {
    /// Returns the alignment modifier class for table cells and headers.
    pub(crate) const fn class_name(self) -> &'static str {
        match self {
            Self::Left => "",
            Self::Right => "is-align-right",
            Self::Center => "is-align-center",
        }
    }

    /// Returns the explicit alignment class for Y-axis columns.
    pub(crate) const fn axis_class(self) -> &'static str {
        match self {
            Self::Left => "is-align-left",
            Self::Right => "is-align-right",
            Self::Center => "is-align-center",
        }
    }
}

/// Composable scrollable HTML table wrapper allowing arbitrary RSX cells inside `<td>`.
#[component]
pub fn ItTable(
    #[props(default)] sticky_header: bool,
    #[props(default)] compact: bool,
    #[props(default)] striped: bool,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let table_cls = join_classes(
        &[
            "it-table",
            if sticky_header { "is-sticky-head" } else { "" },
            if compact { "is-compact" } else { "" },
            if striped { "is-striped" } else { "" },
        ],
        class.as_deref(),
    );
    rsx! {
        div { class: "it-table-wrap", tabindex: "0",
            table {
                class: "{table_cls}",
                aria_label: aria_label,
                {children}
            }
        }
    }
}

/// Sortable `<th scope="col">` header cell with `aria-sort`, `.it-th-btn`, and optional tooltip.
#[component]
pub fn ItSortHeader(
    #[props(into)] label: String,
    #[props(default)] active: bool,
    #[props(default)] descending: bool,
    #[props(default)] align: ItTableAlign,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] disabled: bool,
    #[props(optional)] onclick: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let aria_sort = if !active {
        "none"
    } else if descending {
        "descending"
    } else {
        "ascending"
    };
    let th_cls = join_classes(&[align.class_name()], class.as_deref());
    let btn_cls = join_classes(
        &[
            "it-th-btn",
            align.class_name(),
            if active { "is-active" } else { "" },
        ],
        None,
    );
    let icon_cls = if active {
        "it-th-sort-icon is-active"
    } else {
        "it-th-sort-icon is-inactive"
    };
    let icon_id = if !active {
        IconId::ChevronsUpDown
    } else if descending {
        IconId::ChevronDown
    } else {
        IconId::ChevronUp
    };
    let tip_opt = tooltip.filter(|t| !t.trim().is_empty());

    let btn = rsx! {
        button {
            r#type: "button",
            class: "{btn_cls}",
            disabled: disabled,
            aria_disabled: disabled.then_some("true"),
            onclick: move |_| {
                if !disabled && let Some(handler) = &onclick {
                    handler.call(());
                }
            },
            span { "{label}" }
            span { class: "{icon_cls}", aria_hidden: "true",
                ItIcon { id: icon_id, size: IconSize::Xs }
            }
        }
    };

    rsx! {
        th {
            scope: "col",
            class: "{th_cls}",
            aria_sort: "{aria_sort}",
            if let Some(tip) = tip_opt {
                ItTooltip { content: tip,
                    {btn}
                }
            } else {
                {btn}
            }
        }
    }
}

/// Full-width empty-state row rendered inside a composable [`ItTable`] `<tbody>`.
#[component]
pub fn ItTableEmptyRow(
    colspan: usize,
    #[props(into)] message: String,
    #[props(optional)] icon: Option<IconId>,
    #[props(optional, into)] class: Option<String>,
    #[props(optional)] children: Option<Element>,
) -> Element {
    let row_cls = join_classes(&["it-table-empty-row"], class.as_deref());
    let span_str = colspan.max(1).to_string();
    rsx! {
        tr { class: "{row_cls}",
            td { class: "it-table-empty-cell", colspan: "{span_str}",
                div { class: "it-table-empty-body",
                    if let Some(icon_id) = icon {
                        ItIcon { id: icon_id, size: IconSize::Md }
                    }
                    span { "{message}" }
                    if let Some(extra) = children {
                        {extra}
                    }
                }
            }
        }
    }
}
