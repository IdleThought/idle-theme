//! Zero-bundler static CSS modules and runtime `:root`/scoped theme emitter.

#![forbid(unsafe_code)]

pub mod bundles;
pub mod catalog;
mod catalog_classes;
mod catalog_classes_a;
mod catalog_classes_b;
pub mod emit;
mod emit_modifiers;

pub use bundles::{
    AGENT_ACTIVITY_CSS, ATTACHMENTS_CSS, BASE_BUNDLE_CSS, BASE_CSS, CHARTS_CSS, COMPONENTS_CSS,
    CONTAINERS_CSS, CONTEXT_MENU_CSS, CONTROLS_BUTTONS_CSS, CONTROLS_CSS, CONTROLS_INPUTS_CSS,
    CONVERSATION_CSS, DATA_CSS, DIALOGS_CSS, FORMS_CSS, HEADERS_CSS, LEGACY_ALIAS_CSS,
    MARKDOWN_CSS, MODIFIERS_CSS, ORCHESTRATION_CSS, OVERLAYS_CSS, OVERLAYS_EXT_CSS, POLISH_CSS,
    PRIMITIVES_EXT_CSS, SETTINGS_PANEL_CSS, SHELL_CSS, SHELL_EXT_CSS, SIGNAL_CSS,
    SLIDE_CONFIRM_CSS, STATIC_STYLESHEETS, TABLES_CSS, TILES_CSS, TOAST_BUNDLE_CSS, TOAST_CSS,
    TOKENS_BASE_CSS, TOKENS_CSS, TOOL_GROUP_CSS, WORKSPACE_CSS,
};
pub use catalog::{
    DEFINED_IT_CLASSES, DEFINED_IT_VARS, LEGACY_UNPREFIXED_PREFIXES, PLANE2_LEAF_SELECTORS,
};
pub use emit::{EmitOptions, ScopeTarget, SeriesNamespace, emit_scoped_theme_css, emit_theme_css};
