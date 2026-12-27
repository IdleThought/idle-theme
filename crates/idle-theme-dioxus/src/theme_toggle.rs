//! Canonical icon-only light/dark theme toggle (`ItThemeToggle`) and pure polarity helpers.

use dioxus::prelude::*;
use idle_theme_core::ThemeKind;
use idle_theme_icons::IconId;

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::overlays::ItTooltipPlacement;
use crate::provider::try_use_it_theme;

/// Returns the canonical toggle icon representing the theme polarity to switch to.
#[must_use]
pub const fn theme_toggle_icon(kind: ThemeKind) -> IconId {
    match kind {
        ThemeKind::Dark => IconId::Sun,
        ThemeKind::Light => IconId::Moon,
    }
}

/// Returns the canonical accessible label and tooltip text for the theme toggle.
#[must_use]
pub const fn theme_toggle_label(kind: ThemeKind) -> &'static str {
    match kind {
        ThemeKind::Dark => "Switch to light theme",
        ThemeKind::Light => "Switch to dark theme",
    }
}

/// Returns the opposite [`ThemeKind`] polarity.
#[must_use]
pub const fn toggled_theme_kind(kind: ThemeKind) -> ThemeKind {
    match kind {
        ThemeKind::Dark => ThemeKind::Light,
        ThemeKind::Light => ThemeKind::Dark,
    }
}

/// Canonical icon-only light/dark theme toggle button using `IconId::Sun` / `IconId::Moon`.
///
/// Automatically reads polarity from [`crate::provider::ItThemeContext`] when `kind` is `None`.
#[component]
pub fn ItThemeToggle(
    #[props(optional)] kind: Option<ThemeKind>,
    #[props(default)] variant: ItIconButtonVariant,
    #[props(default)] size: ItButtonSize,
    #[props(default)] disabled: bool,
    #[props(default = true)] show_tooltip: bool,
    #[props(default)] tooltip_open: bool,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(optional)] on_toggle: Option<EventHandler<ThemeKind>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let active_kind = kind
        .or_else(|| try_use_it_theme().map(|c| c.resolved.kind))
        .unwrap_or(ThemeKind::Dark);
    let icon = theme_toggle_icon(active_kind);
    let label = theme_toggle_label(active_kind);
    let next_kind = toggled_theme_kind(active_kind);
    let tooltip = show_tooltip.then(|| label.to_string());

    rsx! {
        ItIconButton {
            icon: icon,
            aria_label: label.to_string(),
            variant: variant,
            size: size,
            disabled: disabled,
            tooltip: tooltip,
            show_tooltip: show_tooltip,
            tooltip_open: tooltip_open,
            tooltip_placement: tooltip_placement,
            class: class,
            onclick: move |_| {
                if !disabled && let Some(handler) = &on_toggle {
                    handler.call(next_kind);
                }
            },
        }
    }
}
