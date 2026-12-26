//! Zero-bundler static CSS modules and runtime `:root`/scoped theme emitter.

#![forbid(unsafe_code)]

pub mod catalog;
pub mod emit;

pub use catalog::{
    DEFINED_IT_CLASSES, DEFINED_IT_VARS, LEGACY_UNPREFIXED_PREFIXES, PLANE2_LEAF_SELECTORS,
};
pub use emit::{EmitOptions, ScopeTarget, SeriesNamespace, emit_scoped_theme_css, emit_theme_css};

/// Base `:root, .it-preview-scope` structural tokens and defaults.
pub const TOKENS_BASE_CSS: &str = include_str!("../styles/tokens.css");
/// `[data-it-*]` attribute modifiers (corners, glow, glass, density, reduced modes).
pub const MODIFIERS_CSS: &str = include_str!("../styles/modifiers.css");
/// Combined structural `--it-*` tokens and `data-it-*` modifiers.
pub const TOKENS_CSS: &str = concat!(
    include_str!("../styles/tokens.css"),
    include_str!("../styles/modifiers.css")
);
/// Opt-in Phase 4 Stage A legacy alias bridge (strictly excludes `--status-cliff`).
pub const LEGACY_ALIAS_CSS: &str = include_str!("../styles/legacy_aliases.css");
/// Base utilities, Plane 0 ambient glow, scrollbars, focus ring, and `.it-icon`.
pub const BASE_CSS: &str = include_str!("../styles/base.css");
/// App shell components (`ItTopBar`, `ItSidebar`, `ItStatusFooter`, etc.).
pub const SHELL_CSS: &str = include_str!("../styles/shell.css");
/// Container components (`ItCard`, `ItKpiTile`, `ItDisclosure`, `ItTabBar`).
pub const CONTAINERS_CSS: &str = include_str!("../styles/containers.css");
/// Button, icon-button, segmented, switch, checkbox, and radio-card styles.
pub const CONTROLS_BUTTONS_CSS: &str = include_str!("../styles/controls_buttons.css");
/// Input, textarea, select, slider, slide-to-confirm, and color-picker styles.
pub const CONTROLS_INPUTS_CSS: &str = include_str!("../styles/controls_inputs.css");
/// Combined controls stylesheet.
pub const CONTROLS_CSS: &str = concat!(
    include_str!("../styles/controls_buttons.css"),
    include_str!("../styles/controls_inputs.css")
);
/// Data and media components (`ItDataTable`, `ItBadge`, `.it-dot`, etc.).
pub const DATA_CSS: &str = include_str!("../styles/data.css");
/// Feedback and overlay components (`ItModal`, `ItDrawer`, `ItInfoTip`, etc.).
pub const OVERLAYS_CSS: &str = include_str!("../styles/overlays.css");
/// Unified `ItAppearanceSettingsPanel` layout and `.it-preview-scope` styles.
pub const SETTINGS_PANEL_CSS: &str = concat!(
    "@layer idle-theme {\n",
    include_str!("../styles/settings.css"),
    "\n}\n",
);
/// Lightweight floating toast stylesheet (standalone for `idle-sync` `toast.html`).
pub const TOAST_CSS: &str = include_str!("../styles/toast.css");
/// Additive Wave 3 primitive styles (`ItAppShell`, `ItPanel`, `ItList`, `ItTooltip`, etc.).
pub const PRIMITIVES_EXT_CSS: &str = include_str!("../styles/primitives_ext.css");

/// Combined component stylesheet across all 5 catalog categories plus toast styles.
pub const COMPONENTS_CSS: &str = concat!(
    "@layer idle-theme {\n",
    include_str!("../styles/base.css"),
    include_str!("../styles/shell.css"),
    include_str!("../styles/containers.css"),
    include_str!("../styles/controls_buttons.css"),
    include_str!("../styles/controls_inputs.css"),
    include_str!("../styles/data.css"),
    include_str!("../styles/overlays.css"),
    include_str!("../styles/toast.css"),
    include_str!("../styles/primitives_ext.css"),
    "\n}\n",
);

/// Full static bundle (`TOKENS_CSS` + `COMPONENTS_CSS` + `SETTINGS_PANEL_CSS`).
pub const BASE_BUNDLE_CSS: &str = concat!(
    include_str!("../styles/tokens.css"),
    include_str!("../styles/modifiers.css"),
    "@layer idle-theme {\n",
    include_str!("../styles/base.css"),
    include_str!("../styles/shell.css"),
    include_str!("../styles/containers.css"),
    include_str!("../styles/controls_buttons.css"),
    include_str!("../styles/controls_inputs.css"),
    include_str!("../styles/data.css"),
    include_str!("../styles/overlays.css"),
    include_str!("../styles/toast.css"),
    include_str!("../styles/primitives_ext.css"),
    include_str!("../styles/settings.css"),
    "\n}\n",
);

/// Lightweight bundle for floating toast windows (`idle-sync` `toast.html`).
pub const TOAST_BUNDLE_CSS: &str = concat!(
    include_str!("../styles/tokens.css"),
    include_str!("../styles/modifiers.css"),
    "@layer idle-theme {\n",
    include_str!("../styles/base.css"),
    include_str!("../styles/controls_buttons.css"),
    include_str!("../styles/controls_inputs.css"),
    include_str!("../styles/toast.css"),
    "\n}\n",
);

/// Named list of all 13 static CSS module files for hygiene and lint checks.
pub const STATIC_STYLESHEETS: &[(&str, &str)] = &[
    ("tokens.css", TOKENS_BASE_CSS),
    ("modifiers.css", MODIFIERS_CSS),
    ("legacy_aliases.css", LEGACY_ALIAS_CSS),
    ("base.css", BASE_CSS),
    ("shell.css", SHELL_CSS),
    ("containers.css", CONTAINERS_CSS),
    ("controls_buttons.css", CONTROLS_BUTTONS_CSS),
    ("controls_inputs.css", CONTROLS_INPUTS_CSS),
    ("data.css", DATA_CSS),
    ("overlays.css", OVERLAYS_CSS),
    ("settings.css", include_str!("../styles/settings.css")),
    ("toast.css", TOAST_CSS),
    ("primitives_ext.css", PRIMITIVES_EXT_CSS),
];
