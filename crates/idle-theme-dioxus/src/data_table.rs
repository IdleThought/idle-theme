//! Category D (Part 1B) — Sortable, expandable data table primitive.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::icon::ItIcon;
use crate::util::join_classes;

/// Column sort direction mapped directly to HTML `aria-sort`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItSortDirection {
    #[default]
    None,
    Ascending,
    Descending,
}

impl ItSortDirection {
    const fn aria_sort(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Ascending => "ascending",
            Self::Descending => "descending",
        }
    }

    const fn icon(self) -> IconId {
        match self {
            Self::None => IconId::ChevronsUpDown,
            Self::Ascending => IconId::ChevronUp,
            Self::Descending => IconId::ChevronDown,
        }
    }
}

/// Column descriptor for [`ItDataTable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItTableColumn {
    /// Stable column identifier passed to `on_sort`.
    pub key: String,
    /// Visible column header text.
    pub label: String,
    /// Enables sortable header button and `aria-sort`.
    pub sortable: bool,
    /// Applies `.it-num` tabular right-alignment.
    pub numeric: bool,
}

/// Row data model for [`ItDataTable`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItTableRow {
    /// Stable row identifier.
    pub id: String,
    /// Cell text values aligned to `columns`.
    pub cells: Vec<String>,
    /// Renders indented child row styling (`.it-tr-child`).
    pub is_child: bool,
    /// Shows an expand/collapse button in the first cell.
    pub expandable: bool,
    /// Current expanded state when `expandable` is `true`.
    pub expanded: bool,
}

/// Accessible data table with sortable headers, `.it-num` columns, and expandable child rows.
#[component]
pub fn ItDataTable(
    columns: Vec<ItTableColumn>,
    rows: Vec<ItTableRow>,
    #[props(optional, into)] sort_key: Option<String>,
    #[props(default)] sort_dir: ItSortDirection,
    #[props(optional)] on_sort: Option<EventHandler<String>>,
    #[props(optional)] on_toggle_expand: Option<EventHandler<String>>,
    #[props(default)] sticky_header: bool,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional)] empty: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let sticky_cls = if sticky_header { "is-sticky-head" } else { "" };
    let table_cls = join_classes(&["it-table", sticky_cls], class.as_deref());
    let col_numeric: Vec<bool> = columns.iter().map(|c| c.numeric).collect();

    if rows.is_empty()
        && let Some(empty_el) = empty
    {
        return rsx! {
            div { class: "it-table-wrap", tabindex: "0",
                {empty_el}
            }
        };
    }

    rsx! {
        div { class: "it-table-wrap", tabindex: "0",
            table { class: "{table_cls}", aria_label: aria_label,
                thead {
                    tr {
                        for col in columns {
                            {
                                let is_sorted = sort_key.as_deref() == Some(col.key.as_str());
                                let active_dir = if is_sorted { sort_dir } else { ItSortDirection::None };
                                let th_cls = if col.numeric { "it-num" } else { "" };
                                let key_for_cb = col.key.clone();
                                rsx! {
                                    th {
                                        key: "{col.key}",
                                        scope: "col",
                                        class: "{th_cls}",
                                        aria_sort: col.sortable.then_some(active_dir.aria_sort()),
                                        if col.sortable {
                                            button {
                                                r#type: "button",
                                                class: "it-th-btn",
                                                onclick: move |_| {
                                                    if let Some(handler) = &on_sort {
                                                        handler.call(key_for_cb.clone());
                                                    }
                                                },
                                                span { "{col.label}" }
                                                ItIcon { id: active_dir.icon(), size: IconSize::Xs }
                                            }
                                        } else {
                                            "{col.label}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                tbody {
                    for row in rows {
                        {
                            let tr_cls = if row.is_child { "it-tr-child" } else { "" };
                            let row_id = row.id.clone();
                            rsx! {
                                tr { key: "{row.id}", class: "{tr_cls}",
                                    for (idx, cell) in row.cells.into_iter().enumerate() {
                                        {
                                            let td_cls = if col_numeric.get(idx).copied().unwrap_or(false) {
                                                "it-num"
                                            } else {
                                                ""
                                            };
                                            let expand_id = row_id.clone();
                                            let expand_icon = if row.expanded {
                                                IconId::ChevronDown
                                            } else {
                                                IconId::ChevronRight
                                            };
                                            let expand_label = if row.expanded {
                                                format!("Collapse row {row_id}")
                                            } else {
                                                format!("Expand row {row_id}")
                                            };
                                            rsx! {
                                                td { key: "{idx}", class: "{td_cls}",
                                                    if idx == 0 && row.expandable {
                                                        ItIconButton {
                                                            icon: expand_icon,
                                                            aria_label: expand_label,
                                                            size: ItButtonSize::Sm,
                                                            variant: ItIconButtonVariant::Ghost,
                                                            expanded: Some(row.expanded),
                                                            onclick: move |_| {
                                                                if let Some(handler) = &on_toggle_expand {
                                                                    handler.call(expand_id.clone());
                                                                }
                                                            },
                                                        }
                                                    }
                                                    span { "{cell}" }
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
        }
    }
}
