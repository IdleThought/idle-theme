//! View 4 (`Icon Browser`): canonical icon/group search, optical size switcher, and detail aside.

use std::sync::OnceLock;

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItCard, ItCardVariant, ItEmptyState, ItIcon,
    ItSearchInput, ItSegmented, ItSegmentedOption, ItSelect, ItSelectOption, ItSplitLayout,
    ItSplitPane, ItSwitch, ItTone,
};
use idle_theme_icons::{
    ALL_ICONS, IconCategory, IconGroup, IconGroupDisposition, IconId, IconSize,
};

use crate::state::StudioState;
use crate::views::icons_detail::{Group33Banner, Group36Banner, IconDetailInspector};
pub use crate::views::icons_detail::{filter_icons, icon_groups_for, icon_style_kind};

/// Optional initial state for [`IconBrowserPanel`] (used by headless `dioxus-ssr` tests).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IconBrowserInit {
    pub query: String,
    pub category: Option<IconCategory>,
    pub group: Option<IconGroup>,
    pub preview_size: IconSize,
    pub selected: Option<IconId>,
    pub aria_labeled: bool,
}

/// Default route component for View 4 (`Icon Browser`).
#[component]
pub fn IconBrowserView(state: Signal<StudioState>) -> Element {
    rsx! { IconBrowserPanel { state, init: IconBrowserInit::default() } }
}

/// Filterable canonical icon catalog and optical-size / ARIA detail inspector.
#[component]
pub fn IconBrowserPanel(state: Signal<StudioState>, init: IconBrowserInit) -> Element {
    let mut query = use_signal(|| init.query.clone());
    let mut category = use_signal(|| init.category);
    let mut group_filter = use_signal(|| init.group);
    let preview_size = use_signal(|| init.preview_size);
    let mut selected = use_signal(|| init.selected.unwrap_or(IconId::Settings));
    let aria_labeled = use_signal(|| init.aria_labeled);
    let mut custom_aria = use_signal(String::new);

    let filtered_memo =
        use_memo(move || filter_icons(&query.read(), *category.read(), *group_filter.read()));
    let inspect_memo = use_memo(move || state.read().inspect_spacing);
    let active_group = *group_filter.read();
    let active_size = *preview_size.read();
    let active_id = *selected.read();
    let is_labeled = *aria_labeled.read();
    let filtered = filtered_memo.read().clone();
    let inspect_spacing = *inspect_memo.read();

    rsx! {
        div { class: "studio-view-stack",
            ItCard {
                variant: ItCardVariant::Plain,
                heading: "Icon Browser".to_string(),
                subtitle: format!("Search all {} IconId variants across {} semantic groups, compare 4 optical sizes, inspect ARIA output, and copy Rust/kebab/TS snippets.", IconId::ALL.len(), IconGroup::ALL.len()),
                actions: rsx! {
                    ItBadge { tone: ItTone::Accent,
                        span { class: "it-num", "{filtered.len()} / {IconId::ALL.len()} icons" }
                    }
                    ItBadge { tone: ItTone::Neutral,
                        span { class: "it-num", "{IconGroup::ALL.len()} groups" }
                    }
                    ItBadge { tone: ItTone::Info,
                        span { class: "it-num", "{active_size.px()}px ({active_size.css_var()})" }
                    }
                    if inspect_spacing {
                        span { class: "studio-inspect-chip", "data-it-inspect=\"spacing\"" }
                    }
                },
                IconFilterBar {
                    query,
                    category,
                    group_filter,
                    preview_size,
                    aria_labeled,
                }
            }
            if active_group == Some(IconGroup::StatusPresenceDot) {
                Group33Banner {}
            } else if active_group == Some(IconGroup::AppBrandingTray) {
                Group36Banner {}
            }
            ItSplitPane {
                layout: ItSplitLayout::AsideRight,
                primary: rsx! {
                    ItCard {
                        heading: "Canonical Icon Grid".to_string(),
                        actions: rsx! {
                            ItBadge { tone: ItTone::Muted,
                                span { class: "it-num", "{filtered.len()} shown" }
                            }
                        },
                        if filtered.is_empty() {
                            if matches!(active_group, Some(IconGroup::StatusPresenceDot | IconGroup::AppBrandingTray)) {
                                p { class: "it-settings-meta",
                                    "This semantic group has 0 SVG IconId entries; review the boundary notice above."
                                }
                            } else {
                                ItEmptyState {
                                    icon: IconId::Search,
                                    heading: "No icons match your filter".to_string(),
                                    description: "Adjust your search query, category tab, or semantic group filter.".to_string(),
                                    action: rsx! {
                                        ItButton {
                                            variant: ItButtonVariant::Primary,
                                            size: ItButtonSize::Sm,
                                            leading_icon: IconId::Refresh,
                                            onclick: move |_| {
                                                query.set(String::new());
                                                category.set(None);
                                                group_filter.set(None);
                                            },
                                            "Clear Filters"
                                        }
                                    },
                                }
                            }
                        } else {
                            div { class: "studio-icon-grid",
                                for spec in filtered {
                                    {
                                        let is_selected = spec.id == active_id;
                                        let style_kind = icon_style_kind(spec);
                                        let tile_aria = if is_labeled {
                                            Some(spec.aria_hint.to_string())
                                        } else {
                                            None
                                        };
                                        rsx! {
                                            ItButton {
                                                key: "{spec.slug}",
                                                variant: ItButtonVariant::Default,
                                                active: is_selected,
                                                pressed: Some(is_selected),
                                                class: "studio-icon-tile".to_string(),
                                                onclick: move |_| {
                                                    selected.set(spec.id);
                                                    custom_aria.set(String::new());
                                                },
                                                div { class: "studio-icon-tile-top",
                                                    ItIcon {
                                                        id: spec.id,
                                                        size: active_size,
                                                        aria_label: tile_aria,
                                                    }
                                                    ItBadge {
                                                        tone: if style_kind == "Stroke" { ItTone::Neutral } else { ItTone::Accent },
                                                        "{style_kind}"
                                                    }
                                                }
                                                span { "{spec.id:?}" }
                                                span { class: "studio-mono", "{spec.slug}" }
                                                ItBadge { tone: ItTone::Muted, "{spec.group.as_str()}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                secondary: rsx! {
                    IconDetailInspector {
                        state,
                        selected_id: active_id,
                        preview_size: active_size,
                        aria_labeled,
                        custom_aria,
                    }
                },
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct IconFilterBarProps {
    query: Signal<String>,
    category: Signal<Option<IconCategory>>,
    group_filter: Signal<Option<IconGroup>>,
    preview_size: Signal<IconSize>,
    aria_labeled: Signal<bool>,
}

#[component]
fn IconFilterBar(mut props: IconFilterBarProps) -> Element {
    let cat_val = props
        .category
        .read()
        .map_or("all", IconCategory::as_str)
        .to_string();
    let group_val = props
        .group_filter
        .read()
        .map_or("all", IconGroup::as_str)
        .to_string();
    let size_val = size_value(*props.preview_size.read());

    rsx! {
        ItCard {
            div { class: "studio-stack-sm",
                IconSearchBox { query: props.query }
                div { class: "studio-toolbar-row",
                    ItSegmented {
                        options: static_cat_options(),
                        value: cat_val,
                        aria_label: "Icon category filter".to_string(),
                        on_change: move |val: String| {
                            let next = IconCategory::ALL.into_iter().find(|c| c.as_str() == val);
                            props.category.set(next);
                        },
                    }
                    ItSelect {
                        options: static_group_options(),
                        value: group_val,
                        aria_label: "Semantic icon group filter".to_string(),
                        onchange: move |evt: FormEvent| {
                            let raw = evt.value();
                            let next = IconGroup::ALL.into_iter().find(|g| g.as_str() == raw);
                            props.group_filter.set(next);
                        },
                    }
                }
                div { class: "studio-toolbar-row",
                    ItSegmented {
                        options: static_size_options(),
                        value: size_val.to_string(),
                        aria_label: "Icon optical size".to_string(),
                        on_change: move |val: String| {
                            let next = match val.as_str() {
                                "14" => IconSize::Xs,
                                "20" => IconSize::Md,
                                "24" => IconSize::Lg,
                                _ => IconSize::Sm,
                            };
                            props.preview_size.set(next);
                        },
                    }
                    ItSwitch {
                        checked: *props.aria_labeled.read(),
                        label: "Labeled ARIA (role=\"img\")".to_string(),
                        description: "Off = decorative (aria-hidden)".to_string(),
                        on_toggle: move |val| props.aria_labeled.set(val),
                    }
                }
            }
        }
    }
}

#[component]
fn IconSearchBox(mut query: Signal<String>) -> Element {
    rsx! {
        ItSearchInput {
            value: query.read().clone(),
            placeholder: "Search by variant, kebab ID, ARIA label, or group...".to_string(),
            aria_label: "Search icons".to_string(),
            oninput: move |evt: FormEvent| query.set(evt.value()),
            on_clear: move |_| query.set(String::new()),
        }
    }
}

fn static_group_options() -> Vec<ItSelectOption> {
    static OPTS: OnceLock<Vec<ItSelectOption>> = OnceLock::new();
    OPTS.get_or_init(|| {
        let mut opts = Vec::with_capacity(IconGroup::ALL.len() + 1);
        opts.push(ItSelectOption {
            value: "all".to_string(),
            label: format!("All Groups ({})", IconId::ALL.len()),
            disabled: false,
        });
        for (idx, grp) in IconGroup::ALL.into_iter().enumerate() {
            let suffix = match grp.disposition() {
                IconGroupDisposition::Svg => format!("{} icons", grp.icons().len()),
                IconGroupDisposition::CssStatusDot => "CSS .it-dot".to_string(),
                IconGroupDisposition::AppOwnedBrand => "App-Owned".to_string(),
            };
            opts.push(ItSelectOption {
                value: grp.as_str().to_string(),
                label: format!("{:02}. {} ({suffix})", idx + 1, grp.as_str()),
                disabled: false,
            });
        }
        opts
    })
    .clone()
}

fn static_cat_options() -> Vec<ItSegmentedOption> {
    static OPTS: OnceLock<Vec<ItSegmentedOption>> = OnceLock::new();
    OPTS.get_or_init(|| {
        let cat_count = |cat: IconCategory| ALL_ICONS.iter().filter(|s| s.category == cat).count();
        vec![
            seg("all", format!("All ({})", IconId::ALL.len())),
            seg("nav", format!("Nav ({})", cat_count(IconCategory::Nav))),
            seg(
                "actions",
                format!("Actions ({})", cat_count(IconCategory::Actions)),
            ),
            seg(
                "domain",
                format!("Domain ({})", cat_count(IconCategory::Domain)),
            ),
            seg("lab", format!("Lab ({})", cat_count(IconCategory::Lab))),
        ]
    })
    .clone()
}

fn static_size_options() -> Vec<ItSegmentedOption> {
    static OPTS: OnceLock<Vec<ItSegmentedOption>> = OnceLock::new();
    OPTS.get_or_init(|| {
        vec![
            seg("14", "14px".into()),
            seg("16", "16px".into()),
            seg("20", "20px".into()),
            seg("24", "24px".into()),
        ]
    })
    .clone()
}

fn seg(value: &str, label: String) -> ItSegmentedOption {
    ItSegmentedOption {
        value: value.into(),
        label,
        icon: None,
        disabled: false,
    }
}

const fn size_value(size: IconSize) -> &'static str {
    match size {
        IconSize::Xs => "14",
        IconSize::Sm => "16",
        IconSize::Md => "20",
        IconSize::Lg => "24",
    }
}
