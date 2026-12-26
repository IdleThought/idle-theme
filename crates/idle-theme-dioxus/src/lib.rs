//! Headless Dioxus `0.7.10` core UI primitives and `ItAppearanceSettingsPanel` for `idle-theme`.
//!
//! Zero desktop, WebView, GTK, X11, or LiveView dependencies are enabled in this crate,
//! allowing headless Linux server builds to compile cleanly.

#![forbid(unsafe_code)]
// Dioxus 0.7 `#[component]` and `#[derive(Props)]` generate public `*Props` and `*PropsBuilder`
// structs without `Debug`, so crate-level allowance keeps `-D warnings` clean while all
// hand-authored public enums and structs explicitly derive `Debug`.
#![allow(missing_debug_implementations)]

pub mod containers;
pub mod controls_buttons;
pub mod controls_choices;
pub mod controls_inputs;
pub mod controls_special;
pub mod data;
pub mod data_media;
pub mod data_table;
pub mod feedback;
pub mod icon;
mod overlay_geom;
mod overlay_portal;
pub mod overlays;
pub mod provider;
pub mod settings;
pub mod shell;
mod tooltip;
mod util;

pub use containers::{
    ItCard, ItCardVariant, ItDisclosure, ItDisclosureVariant, ItKpiTile, ItKpiVariant, ItPanel,
    ItTabBar, ItTabItem, ItTabVariant,
};
pub use controls_buttons::{
    ItButton, ItButtonGroup, ItButtonSize, ItButtonType, ItButtonVariant, ItCheckbox, ItIconButton,
    ItIconButtonVariant, ItRadioCard, ItRadioGroup, ItSegmented, ItSegmentedOption, ItSwitch,
    ItThemeToggle, theme_toggle_icon, theme_toggle_label, toggled_theme_kind,
};
pub use controls_inputs::{
    ItInput, ItInputType, ItSearchInput, ItSelect, ItSelectOption, ItSlider, ItTextarea,
};
pub use controls_special::{ItColorPicker, ItSlideConfirmVariant, ItSlideToConfirm};
pub use data::{
    ItBadge, ItDataTable, ItKeyValueItem, ItKeyValueStrip, ItList, ItListRow, ItProgressBar,
    ItProgressSegment, ItProgressSize, ItSortDirection, ItStatusDot, ItTableColumn, ItTableRow,
    ItTone,
};
pub use data_media::{ItChartFrame, ItChartLegendItem, ItLogConsole, ItLogEntry, ItMediaFrame};
pub use feedback::{
    ItAlertTone, ItBanner, ItEmptyState, ItErrorState, ItSkeleton, ItSkeletonShape, ItSpinner,
    ItSpinnerSize, ItToast, ItToastStack,
};
pub use icon::ItIcon;
pub use idle_theme_icons::{IconId, IconSize};
pub use overlays::{
    ItDrawer, ItDrawerMode, ItDrawerSide, ItInfoTip, ItModal, ItModalSize, ItPopover, ItTooltip,
    ItTooltipPlacement,
};
pub use provider::{
    ItDensityZone, ItThemeContext, ItThemeProvider, ItThemeProviderProps, try_use_it_theme,
    use_it_theme,
};
pub use settings::{
    ItAppearanceSettingsPanel, ItAppearanceSettingsPanelProps, ItDualProfileState,
    ItProfileAccentChange, ItProfileKind, ItProfileThemeSelection, ItSettingsBanner,
    delete_custom_theme, display_name_for, duplicate_theme_for_studio, export_theme_to_json,
    import_custom_theme_from_json, series_slot_label, update_palette_slot, wcag_headline_badge,
};
pub use shell::{
    ItAppShell, ItContextualStrip, ItNavGroup, ItNavItem, ItSettingsLayout, ItSettingsShell,
    ItSidebar, ItSplitLayout, ItSplitPane, ItStatusFooter, ItStripVariant, ItTopBar,
};
