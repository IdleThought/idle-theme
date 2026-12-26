//! Predicate helpers detecting text-only Light/Dark theme toggle buttons for `IT006`.

const TEXT_THEME_TOGGLE_LABELS: &[&str] = &[
    "light",
    "dark",
    "light mode",
    "dark mode",
    "light theme",
    "dark theme",
    "switch to light",
    "switch to dark",
    "switch to light mode",
    "switch to dark mode",
    "switch to light theme",
    "switch to dark theme",
    "toggle light",
    "toggle dark",
    "toggle theme",
    "toggle dark/light",
    "toggle dark / light",
    "toggle light/dark",
    "toggle light / dark",
    "toggle dark/light theme",
    "toggle dark / light theme",
    "toggle light/dark theme",
    "toggle light / dark theme",
    "dark/light",
    "dark / light",
    "light/dark",
    "light / dark",
];

const NON_ACTION_BUTTON_CLASSES: &[&str] = &[
    "it-tab",
    "it-segmented-btn",
    "it-nav-item",
    "it-theme-card",
    "it-swatch-btn",
    "it-radio-card",
    "it-switch",
    "it-infotip-btn",
    "it-th-btn",
    "it-slide-thumb",
];

/// Returns `true` for specialized control button classes exempt from the text-toggle ban.
#[must_use]
pub(crate) fn is_non_action_button_class(cls: &str) -> bool {
    NON_ACTION_BUTTON_CLASSES.contains(&cls)
}

/// Normalizes whitespace and ASCII case before matching canonical text-only toggle labels.
#[must_use]
pub(crate) fn is_text_theme_toggle_label(raw: &str) -> bool {
    let mut normalized = String::with_capacity(raw.len());
    for word in raw.split_whitespace() {
        if !normalized.is_empty() {
            normalized.push(' ');
        }
        normalized.push_str(&word.to_ascii_lowercase());
    }
    TEXT_THEME_TOGGLE_LABELS.contains(&normalized.as_str())
}

/// Returns `true` when all resolved button text literals match text-only Light/Dark toggle labels.
#[must_use]
pub(crate) fn is_text_theme_toggle(literals: &[String], has_unresolved: bool) -> bool {
    !has_unresolved
        && !literals.is_empty()
        && literals.iter().all(|s| is_text_theme_toggle_label(s))
}
