//! Headless Dioxus `0.7.10` core UI primitives and `ItAppearanceSettingsPanel` for `idle-theme`.
//!
//! Zero desktop, WebView, GTK, X11, or LiveView dependencies are enabled in this crate,
//! allowing headless Linux server builds to compile cleanly.

#![forbid(unsafe_code)]
// Dioxus 0.7 `#[component]` and `#[derive(Props)]` generate public `*Props` and `*PropsBuilder`
// structs without `Debug`, so crate-level allowance keeps `-D warnings` clean while all
// hand-authored public enums and structs explicitly derive `Debug`.
#![allow(missing_debug_implementations)]

pub mod charts;
pub mod containers;
pub mod context_menu;
mod context_menu_rows;
pub mod controls_buttons;
pub mod controls_choices;
pub mod controls_inputs;
pub mod controls_segmented;
pub mod controls_special;
pub mod data;
pub mod data_media;
pub mod data_table;
pub mod dialogs;
pub mod feedback;
pub mod forms;
pub mod headers;
pub mod hotkey_input;
pub mod icon;
mod infotip;
mod overlay_bounds;
mod overlay_geom;
mod overlay_portal;
pub mod overlays;
pub mod provider;
pub mod settings;
pub mod shell;
mod shell_nav;
pub mod signal;
pub mod slide_confirm;
mod slide_confirm_state;
mod slider;
pub mod tables;
mod theme_toggle;
pub mod tiles;
mod tooltip;
mod tooltip_timer;
mod util;

pub use charts::{
    ItChartFrame, ItChartLegend, ItChartLegendEntry, ItChartLegendItem, ItChartSwatchColor,
    ItChartYAxis,
};
pub use containers::{
    ItCard, ItCardVariant, ItDisclosure, ItDisclosureVariant, ItKpiTile, ItKpiVariant, ItPanel,
    ItTabBar, ItTabItem, ItTabVariant,
};
pub use controls_buttons::{
    ItButton, ItButtonGroup, ItButtonSize, ItButtonType, ItButtonVariant, ItCheckbox, ItIconButton,
    ItIconButtonVariant, ItRadioCard, ItRadioGroup, ItSegmentOption, ItSegmented,
    ItSegmentedOption, ItSwitch, ItThemeToggle, theme_toggle_icon, theme_toggle_label,
    toggled_theme_kind,
};
pub use controls_inputs::{
    ItInput, ItInputType, ItSearchInput, ItSelect, ItSelectOption, ItSlider, ItTextarea,
};
pub use controls_special::ItColorPicker;
pub use data::{
    ItBadge, ItDataTable, ItKeyValueItem, ItKeyValueStrip, ItList, ItListRow, ItProgressBar,
    ItProgressSegment, ItProgressSize, ItSortDirection, ItStatusDot, ItTableColumn, ItTableRow,
    ItTone,
};
pub use data_media::{ItLogConsole, ItLogEntry, ItMediaFrame};
pub use dialogs::{
    InlineConfirmOutcome, ItConfirmModal, ItInlineConfirm, ItInlineConfirmState, ItModal,
    ItModalSize,
};
pub use feedback::{
    ItAlertTone, ItBanner, ItEmptyState, ItErrorState, ItSkeleton, ItSkeletonShape, ItSpinner,
    ItSpinnerSize, ItToast, ItToastStack,
};
pub use forms::{ItField, ItFormGrid, ItSettingRow};
pub use headers::{ItPageHeader, ItToolbar};
pub use hotkey_input::{ItHotkeyInput, format_dioxus_hotkey};
pub use icon::ItIcon;
pub use idle_theme_core::ItTooltipConfig;
pub use idle_theme_icons::{IconId, IconSize};
pub use overlays::{
    ItContextMenu, ItContextMenuControlRow, ItContextMenuDivider, ItContextMenuItem,
    ItContextMenuSection, ItContextMenuSliderRow, ItDrawer, ItDrawerMode, ItDrawerSide, ItInfoTip,
    ItOverlayBounds, ItPopover, ItSliderRange, ItTooltip, ItTooltipPlacement,
    compute_context_menu_position, compute_context_menu_position_in_bounds,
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
    ItAppShell, ItContextualStrip, ItNavGroup, ItNavItem, ItNavItemContent, ItNavLinkFrame,
    ItSettingsLayout, ItSettingsShell, ItSidebar, ItSplitLayout, ItSplitPane, ItStatusFooter,
    ItStripVariant, ItTopBar, ItTopBarLayout, it_nav_item_class, nav_item_tooltip_text,
};
pub use signal::{
    ItAvatar, ItAvatarSize, ItChip, ItLevelMeter, ItLevelMeterSize, ItLevelMeterState,
    normalize_unit_level, resolve_level_meter_state,
};
pub use slide_confirm::{
    ItSlideConfirmState, ItSlideConfirmVariant, ItSlideToConfirm, KEYBOARD_HOLD_STEPS,
    SLIDE_CONFIRM_THRESHOLD, SlideConfirmOutcome, SlideKeyAction,
};
pub use tables::{ItSortHeader, ItTable, ItTableAlign, ItTableEmptyRow};
pub use tiles::{ItTile, ItTileHeader, ItTileTone};
