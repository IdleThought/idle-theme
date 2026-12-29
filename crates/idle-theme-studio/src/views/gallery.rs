//! View 3 (`Component Gallery`): category filter, live state bar, and specimen dispatch.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItBadge, ItButtonSize, ItCard, ItDrawerMode, ItDrawerSide, ItModalSize, ItPanel, ItSegmented,
    ItSegmentedOption, ItSortDirection, ItSwitch, ItTabBar, ItTabItem, ItTabVariant, ItTone,
};
use idle_theme_icons::IconId;

use crate::state::StudioState;
use crate::views::gallery_controls::ControlsSection;
use crate::views::gallery_data::DataMediaSection;
use crate::views::gallery_feedback::FeedbackOverlaysSection;
use crate::views::gallery_orchestration::OrchestrationSection;
use crate::views::gallery_shell::{AppShellSection, ContainersSection};
use crate::views::gallery_wave2::Wave2ShowcaseSection;

/// Category filter tabs across the 5 canonical `idle-theme-dioxus` primitive groups plus Wave 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GalleryCategory {
    #[default]
    All,
    AppShell,
    Containers,
    Controls,
    DataMedia,
    Feedback,
    Wave2,
    Orchestration,
}

impl GalleryCategory {
    /// Stable tab identifier string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::AppShell => "app-shell",
            Self::Containers => "containers",
            Self::Controls => "controls",
            Self::DataMedia => "data-media",
            Self::Feedback => "feedback",
            Self::Wave2 => "wave2",
            Self::Orchestration => "orchestration",
        }
    }

    /// Parses a tab identifier back to a [`GalleryCategory`].
    #[must_use]
    pub fn from_str_id(id: &str) -> Self {
        match id {
            "app-shell" => Self::AppShell,
            "containers" => Self::Containers,
            "controls" => Self::Controls,
            "data-media" => Self::DataMedia,
            "feedback" => Self::Feedback,
            "wave2" => Self::Wave2,
            "orchestration" => Self::Orchestration,
            _ => Self::All,
        }
    }

    /// Human-readable label shown on category badges and headers.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All (7)",
            Self::AppShell => "App Shell",
            Self::Containers => "Containers",
            Self::Controls => "Actions & Controls",
            Self::DataMedia => "Data & Media",
            Self::Feedback => "Feedback & Overlays",
            Self::Wave2 => "Wave 2 (v0.2.0)",
            Self::Orchestration => "Orchestration",
        }
    }

    /// Returns `true` when `target` should render under this active filter.
    #[must_use]
    pub const fn shows(self, target: Self) -> bool {
        matches!(self, Self::All) || self as u8 == target as u8
    }
}

/// Icon slot placement mode applied live across gallery button specimens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GalleryIconSlot {
    None,
    #[default]
    Leading,
    Trailing,
}

impl GalleryIconSlot {
    /// Stable segmented option identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Leading => "leading",
            Self::Trailing => "trailing",
        }
    }

    /// Parses a segmented option identifier back to a [`GalleryIconSlot`].
    #[must_use]
    pub fn from_str_id(id: &str) -> Self {
        match id {
            "none" => Self::None,
            "trailing" => Self::Trailing,
            _ => Self::Leading,
        }
    }

    /// Returns `(leading_icon, trailing_icon)` for the active slot setting.
    #[must_use]
    pub const fn slots_for(self, icon: IconId) -> (Option<IconId>, Option<IconId>) {
        match self {
            Self::None => (None, None),
            Self::Leading => (Some(icon), None),
            Self::Trailing => (None, Some(icon)),
        }
    }
}

/// Live specimen toggle state passed from the Gallery controls bar to all 5 sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GalleryControls {
    pub disabled: bool,
    pub loading: bool,
    pub error: bool,
    pub btn_size: ItButtonSize,
    pub icon_slot: GalleryIconSlot,
}

/// Initial state for [`ComponentGalleryPanel`] (enables deterministic SSR testing).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GalleryInit {
    pub category: GalleryCategory,
    pub disabled: bool,
    pub loading: bool,
    pub error: bool,
    pub btn_size: ItButtonSize,
    pub icon_slot: GalleryIconSlot,
    pub modal_open: bool,
    pub modal_size: ItModalSize,
    pub drawer_open: bool,
    pub drawer_mode: ItDrawerMode,
    pub drawer_side: ItDrawerSide,
    pub popover_open: bool,
    pub context_menu_open: bool,
    pub infotip_open: bool,
    pub tooltip_open: bool,
    pub table_sort_key: Option<String>,
    pub table_sort_dir: ItSortDirection,
    pub table_expanded: bool,
}

impl Default for GalleryInit {
    fn default() -> Self {
        Self {
            category: GalleryCategory::All,
            disabled: false,
            loading: false,
            error: false,
            btn_size: ItButtonSize::Default,
            icon_slot: GalleryIconSlot::Leading,
            modal_open: false,
            modal_size: ItModalSize::Md,
            drawer_open: false,
            drawer_mode: ItDrawerMode::Overlay,
            drawer_side: ItDrawerSide::Right,
            popover_open: false,
            context_menu_open: false,
            infotip_open: false,
            tooltip_open: false,
            table_sort_key: None,
            table_sort_dir: ItSortDirection::None,
            table_expanded: false,
        }
    }
}

/// Default route component for View 3 (`Component Gallery`).
#[component]
pub fn ComponentGalleryView(state: Signal<StudioState>) -> Element {
    rsx! { ComponentGalleryPanel { state, init: GalleryInit::default() } }
}

/// Parameterized interactive gallery spanning all 5 canonical primitive categories.
#[component]
pub fn ComponentGalleryPanel(state: Signal<StudioState>, init: GalleryInit) -> Element {
    let mut category = use_signal(|| init.category);
    let disabled = use_signal(|| init.disabled);
    let loading = use_signal(|| init.loading);
    let error = use_signal(|| init.error);
    let btn_size = use_signal(|| init.btn_size);
    let icon_slot = use_signal(|| init.icon_slot);

    let active_cat = *category.read();
    let controls = GalleryControls {
        disabled: *disabled.read(),
        loading: *loading.read(),
        error: *error.read(),
        btn_size: *btn_size.read(),
        icon_slot: *icon_slot.read(),
    };
    let snap = state.read().clone();
    let resolved = snap.resolved_theme();

    let tabs = vec![
        gallery_tab(GalleryCategory::All),
        gallery_tab(GalleryCategory::AppShell),
        gallery_tab(GalleryCategory::Containers),
        gallery_tab(GalleryCategory::Controls),
        gallery_tab(GalleryCategory::DataMedia),
        gallery_tab(GalleryCategory::Feedback),
        gallery_tab(GalleryCategory::Wave2),
        gallery_tab(GalleryCategory::Orchestration),
    ];

    rsx! {
        div { class: "studio-view-stack",
            ItPanel {
                heading: "Component Gallery".to_string(),
                description: "Live interactive catalog of canonical It* primitives across all 5 categories with real state toggles and overlay triggers.".to_string(),
                actions: rsx! {
                    ItBadge { tone: ItTone::Accent, "{active_cat.label()}" }
                    ItBadge { tone: ItTone::Neutral, "{resolved.density:?} / {resolved.glass:?}" }
                    if snap.inspect_spacing {
                        span { class: "studio-inspect-chip", "data-it-inspect=\"spacing\"" }
                    }
                },
                ItCard {
                    div { class: "studio-stack-sm",
                        ItTabBar {
                            items: tabs,
                            active_id: active_cat.as_str().to_string(),
                            variant: ItTabVariant::Pill,
                            aria_label: "Component gallery categories".to_string(),
                            on_select: move |id: String| category.set(GalleryCategory::from_str_id(&id)),
                        }
                        GalleryControlsBar { disabled, loading, error, btn_size, icon_slot }
                    }
                }
            }
            if active_cat.shows(GalleryCategory::AppShell) {
                AppShellSection { controls }
            }
            if active_cat.shows(GalleryCategory::Containers) {
                ContainersSection { controls }
            }
            if active_cat.shows(GalleryCategory::Controls) {
                ControlsSection { controls, init_context_menu_open: init.context_menu_open }
            }
            if active_cat.shows(GalleryCategory::DataMedia) {
                DataMediaSection {
                    controls,
                    init_sort_key: init.table_sort_key.clone(),
                    init_sort_dir: init.table_sort_dir,
                    init_expanded: init.table_expanded,
                }
            }
            if active_cat.shows(GalleryCategory::Feedback) {
                FeedbackOverlaysSection { state, controls, init }
            }
            if active_cat.shows(GalleryCategory::Wave2) {
                Wave2ShowcaseSection { controls }
            }
            if active_cat.shows(GalleryCategory::Orchestration) {
                OrchestrationSection { controls }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct GalleryControlsBarProps {
    disabled: Signal<bool>,
    loading: Signal<bool>,
    error: Signal<bool>,
    btn_size: Signal<ItButtonSize>,
    icon_slot: Signal<GalleryIconSlot>,
}

#[component]
fn GalleryControlsBar(mut props: GalleryControlsBarProps) -> Element {
    let size_val = if matches!(*props.btn_size.read(), ItButtonSize::Sm) {
        "sm"
    } else {
        "default"
    };
    let slot_val = props.icon_slot.read().as_str().to_string();

    rsx! {
        div { class: "studio-gallery-row",
            ItSwitch {
                checked: *props.disabled.read(),
                label: "Disabled".to_string(),
                on_toggle: move |val| props.disabled.set(val),
            }
            ItSwitch {
                checked: *props.loading.read(),
                label: "Loading".to_string(),
                on_toggle: move |val| props.loading.set(val),
            }
            ItSwitch {
                checked: *props.error.read(),
                label: "Error State".to_string(),
                on_toggle: move |val| props.error.set(val),
            }
            ItSegmented {
                options: vec![
                    seg_opt("default", "Default"),
                    seg_opt("sm", "Sm"),
                ],
                value: size_val.to_string(),
                aria_label: "Button size".to_string(),
                on_change: move |val: String| {
                    props.btn_size.set(if val == "sm" {
                        ItButtonSize::Sm
                    } else {
                        ItButtonSize::Default
                    });
                },
            }
            ItSegmented {
                options: vec![
                    seg_opt("none", "None"),
                    seg_opt("leading", "Leading"),
                    seg_opt("trailing", "Trailing"),
                ],
                value: slot_val,
                aria_label: "Icon slots".to_string(),
                on_change: move |val: String| props.icon_slot.set(GalleryIconSlot::from_str_id(&val)),
            }
        }
    }
}

fn gallery_tab(cat: GalleryCategory) -> ItTabItem {
    ItTabItem {
        id: cat.as_str().to_string(),
        label: cat.label().to_string(),
        icon: None,
        count: None,
        disabled: false,
    }
}

fn seg_opt(value: &str, label: &str) -> ItSegmentedOption {
    ItSegmentedOption {
        value: value.to_string(),
        label: label.to_string(),
        icon: None,
        disabled: false,
    }
}
