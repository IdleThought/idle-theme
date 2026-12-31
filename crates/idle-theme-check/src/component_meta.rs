//! Canonical `It*` component metadata catalog (part 1: core, shell, containers, controls).

use serde::Serialize;

use crate::component_meta_ext::EXTENDED_COMPONENTS;
use crate::component_meta_wave2::{APP_SHELL_CLASSES, SIDEBAR_CLASSES, WAVE2_COMPONENTS};
use crate::component_meta_wave3::WAVE3_COMPONENTS;
use crate::component_meta_wave4::WAVE4_COMPONENTS;

/// Machine-readable description of a canonical `idle-theme-dioxus` component.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComponentSpec {
    pub id: &'static str,
    pub category: &'static str,
    pub css_classes: &'static [&'static str],
    pub variants: &'static [&'static str],
    pub sizes: &'static [&'static str],
    pub states: &'static [&'static str],
    pub aria_requirements: &'static str,
}

pub(crate) const DEFAULT_STATES: &[&str] =
    &["default", "hover", "active", "focus-visible", "disabled"];

pub(crate) const fn spec(
    id: &'static str,
    category: &'static str,
    css_classes: &'static [&'static str],
    variants: &'static [&'static str],
    sizes: &'static [&'static str],
    states: &'static [&'static str],
    aria_requirements: &'static str,
) -> ComponentSpec {
    ComponentSpec {
        id,
        category,
        css_classes,
        variants,
        sizes,
        states,
        aria_requirements,
    }
}

const CORE_COMPONENTS: &[ComponentSpec] = &[
    spec(
        "ItThemeProvider",
        "Provider & Icons",
        &[".it-root"],
        &["dark", "light"],
        &["default"],
        &["default"],
        "Sets data-it-* root attributes and injects stylesheets.",
    ),
    spec(
        "ItDensityZone",
        "Provider & Icons",
        &[".it-density-zone"],
        &["comfortable", "compact"],
        &["default"],
        &["default"],
        "Applies per-subtree data-it-density overrides.",
    ),
    spec(
        "ItIcon",
        "Provider & Icons",
        &[".it-icon"],
        &["decorative", "labeled"],
        &["xs", "sm", "md", "lg"],
        &["default"],
        "Decorative: aria-hidden=\"true\"; labeled: role=\"img\" aria-label.",
    ),
    spec(
        "ItAppShell",
        "App Shell",
        APP_SHELL_CLASSES,
        &["default"],
        &["default"],
        &["default"],
        "Semantic shell frame for topbar, strips, sidebar, pre-main, main, footer, and overlays.",
    ),
    spec(
        "ItTopBar",
        "App Shell",
        &[".it-topbar", ".it-topbar-zone"],
        &[
            "three-zone",
            "two-zone",
            "compact",
            "wrap",
            "glass",
            "opaque",
        ],
        &["comfortable", "compact"],
        &["default"],
        "Uses <header role=\"banner\"> with configurable layout modes and optional opaque override.",
    ),
    spec(
        "ItSidebar",
        "App Shell",
        SIDEBAR_CLASSES,
        &["expanded", "collapsed"],
        &["comfortable", "compact"],
        DEFAULT_STATES,
        "Uses <nav aria-label>, optional header/toggle, aria-current=\"page\", and collapsed right tooltips.",
    ),
    spec(
        "ItStatusFooter",
        "App Shell",
        &[".it-footer", ".it-footer-item"],
        &["default"],
        &["comfortable", "compact"],
        &["default"],
        "Uses <footer role=\"contentinfo\"> with tabular numerals.",
    ),
    spec(
        "ItContextualStrip",
        "App Shell",
        &[".it-strip", ".it-strip-actions"],
        &["accent", "safe", "warn", "danger"],
        &["comfortable", "compact"],
        &["default"],
        "Uses role=\"region\" or role=\"status\" when live.",
    ),
    spec(
        "ItSplitPane",
        "App Shell",
        &[".it-split-pane"],
        &["master-detail", "equal", "aside-right"],
        &["default"],
        &["default"],
        "Preserves logical DOM reading order.",
    ),
    spec(
        "ItSettingsShell",
        "App Shell",
        &[
            ".it-settings-shell",
            ".it-settings-rail",
            ".it-settings-stack",
        ],
        &["vertical-rail", "horizontal-tabs"],
        &["default"],
        &["default"],
        "Uses role=\"tablist\" with keyboard navigation.",
    ),
    spec(
        "ItCard",
        "Containers",
        &[
            ".it-card",
            ".it-card-head",
            ".it-card-title",
            ".it-card-title-group",
            ".it-card-subtitle",
            ".it-card-body",
            ".it-card-foot",
        ],
        &["default", "elevated", "hero", "dashed", "accent"],
        &["comfortable", "compact"],
        &["default", "hover", "focus-visible"],
        "Uses <section> with heading/header/subtitle/actions/footer slots; Plane 1 never blurs.",
    ),
    spec(
        "ItPanel",
        "Containers",
        &[
            ".it-panel",
            ".it-panel-head",
            ".it-panel-title",
            ".it-panel-desc",
        ],
        &["default"],
        &["comfortable", "compact"],
        &["default"],
        "Structured section panel with optional heading.",
    ),
    spec(
        "ItKpiTile",
        "Containers",
        &[
            ".it-kpi",
            ".it-kpi-label",
            ".it-kpi-value",
            ".it-kpi-delta",
            ".it-kpi-foot",
        ],
        &["default", "bordered", "safe", "warn", "danger"],
        &["comfortable", "compact"],
        &["default"],
        "Uses .it-num on quantitative values; supports icon, trend badge, info_tip, tooltip, and footer.",
    ),
    spec(
        "ItDisclosure",
        "Containers",
        &[
            ".it-disclosure",
            ".it-disclosure-summary",
            ".it-disclosure-trailing",
            ".it-disclosure-body",
            ".it-disclosure-chevron",
        ],
        &["subtle", "card", "inline-row"],
        &["comfortable", "compact"],
        &["default", "hover", "focus-visible"],
        "Uses native <details>/<summary> for keyboard toggling with optional trailing slot.",
    ),
    spec(
        "ItTabBar",
        "Containers",
        &[".it-tabs", ".it-tab"],
        &["underline", "pill", "rail", "wrap"],
        &["default", "sm"],
        DEFAULT_STATES,
        "Uses role=\"tablist\", role=\"tab\", aria-selected, roving tabindex, and Arrow/Home/End keyboard navigation; supports ItTabItem::new builders.",
    ),
    spec(
        "ItButton",
        "Actions & Controls",
        &[".it-btn"],
        &["default", "primary", "danger", "warn", "safe", "ghost"],
        &["default", "sm"],
        &[
            "default",
            "hover",
            "active",
            "focus-visible",
            "disabled",
            "loading",
        ],
        "Defaults to type=\"button\"; sets aria-busy when loading.",
    ),
    spec(
        "ItButtonGroup",
        "Actions & Controls",
        &[".it-btn-group"],
        &["default"],
        &["default"],
        &["default"],
        "Uses role=\"group\" with optional aria-label.",
    ),
    spec(
        "ItIconButton",
        "Actions & Controls",
        &[".it-icon-btn"],
        &["default", "ghost", "danger"],
        &["default", "sm"],
        DEFAULT_STATES,
        "Requires non-optional aria_label; never emits HTML title.",
    ),
    spec(
        "ItThemeToggle",
        "Actions & Controls",
        &[".it-icon-btn", ".it-tooltip-wrap", ".it-tooltip"],
        &["default", "ghost"],
        &["default", "sm"],
        DEFAULT_STATES,
        "Icon-only Sun/Moon toggle with canonical Switch to light/dark theme aria-label and Single-Tooltip.",
    ),
    spec(
        "ItSegmented",
        "Actions & Controls",
        &[".it-segmented", ".it-segmented-btn"],
        &["default", "full-width"],
        &["default", "sm"],
        DEFAULT_STATES,
        "Uses role=\"radiogroup\", role=\"radio\", aria-checked, roving tabindex, and Arrow/Home/End keyboard navigation; supports ItSegmentOption::new builders.",
    ),
    spec(
        "ItSwitch",
        "Actions & Controls",
        &[
            ".it-switch",
            ".it-switch-track",
            ".it-switch-thumb",
            ".it-switch-label",
            ".it-switch-desc",
        ],
        &["default"],
        &["default"],
        DEFAULT_STATES,
        "Uses role=\"switch\" with aria-checked.",
    ),
    spec(
        "ItCheckbox",
        "Actions & Controls",
        &[".it-checkbox", ".it-checkbox-input", ".it-checkbox-box"],
        &["default"],
        &["default"],
        DEFAULT_STATES,
        "Native <input type=\"checkbox\"> preserving Space/label.",
    ),
    spec(
        "ItRadioGroup",
        "Actions & Controls",
        &[".it-radio-group"],
        &["default"],
        &["default"],
        &["default"],
        "Uses role=\"radiogroup\" with descriptive aria-label.",
    ),
    spec(
        "ItRadioCard",
        "Actions & Controls",
        &[".it-radio-card"],
        &["default", "selected", "locked"],
        &["comfortable", "compact"],
        DEFAULT_STATES,
        "Uses role=\"radio\" with aria-checked.",
    ),
    spec(
        "ItInput",
        "Actions & Controls",
        &[
            ".it-input",
            ".it-input-wrap",
            ".it-input-icon",
            ".it-input-trailing",
            ".it-input-error",
        ],
        &["text", "search", "number", "password"],
        &["comfortable", "compact"],
        &["default", "hover", "focus-visible", "disabled"],
        "Supports aria-invalid and error feedback text.",
    ),
    spec(
        "ItSearchInput",
        "Actions & Controls",
        &[".it-input-wrap", ".it-input", ".it-input-icon"],
        &["search"],
        &["comfortable", "compact"],
        &["default", "hover", "focus-visible", "disabled"],
        "Uses IconId::Search leading glyph and clear ItIconButton.",
    ),
    spec(
        "ItTextarea",
        "Actions & Controls",
        &[".it-textarea"],
        &["default"],
        &["default"],
        &["default", "hover", "focus-visible", "disabled"],
        "Pairs with visible label and aria-invalid on error.",
    ),
    spec(
        "ItSelect",
        "Actions & Controls",
        &[".it-select-wrap", ".it-select", ".it-select-chevron"],
        &["default", "inline"],
        &["default", "sm"],
        &["default", "hover", "focus-visible", "disabled"],
        "Native <select> with ChevronDown and ItSelectOption::new builders; inline omits outer wrapper.",
    ),
    spec(
        "ItSlider",
        "Actions & Controls",
        &[
            ".it-slider",
            ".it-slider-row",
            ".it-slider-track-wrap",
            ".it-slider-detent",
        ],
        &["default", "detent"],
        &["default"],
        &["default", "hover", "focus-visible", "disabled"],
        "Native range input supporting Arrow/Home/End keys and optional detent reference tick.",
    ),
];

/// Returns the complete ordered catalog of canonical `It*` components.
#[must_use]
pub fn canonical_components() -> Vec<ComponentSpec> {
    CORE_COMPONENTS
        .iter()
        .chain(EXTENDED_COMPONENTS.iter())
        .chain(WAVE2_COMPONENTS.iter())
        .chain(WAVE3_COMPONENTS.iter())
        .chain(WAVE4_COMPONENTS.iter())
        .cloned()
        .collect()
}
