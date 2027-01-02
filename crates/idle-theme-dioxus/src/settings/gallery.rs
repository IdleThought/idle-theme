//! Sections 5 & 6 — Theme Gallery Grid (Dark/Light/Custom) and Accent Swatch Picker.

use core::fmt::Write as _;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use dioxus::prelude::*;
use idle_theme_core::{
    DARK_THEMES, HexColor, LIGHT_THEMES, ResolvedTheme, ThemeConfig, ThemeDefinition, ThemeKind,
};
use idle_theme_icons::{IconId, IconSize};

use crate::containers::ItCard;
use crate::controls_buttons::{ItButton, ItButtonSize, ItButtonVariant};
use crate::controls_special::ItColorPicker;
use crate::data::{ItBadge, ItTone};
use crate::feedback::{ItAlertTone, ItBanner};
use crate::icon::ItIcon;
use crate::util::bool_attr;

use super::types::{ItDualProfileState, display_name_for, wcag_headline_badge};

/// Section 5: Grouped gallery rendering all 10 Dark, 6 Light, and N Custom themes.
#[component]
pub fn ThemeGallerySection(
    /// Custom user-defined themes registered alongside the 16 built-ins.
    custom_themes: Vec<ThemeDefinition>,
    /// Currently active theme ID from resolved snapshot.
    #[props(into)]
    active_theme_id: String,
    /// Optional per-app display label overrides keyed by canonical theme ID.
    theme_label_overrides: BTreeMap<String, String>,
    /// Optional dual-profile state for rendering "In use by ..." badges.
    #[props(optional)]
    dual_profile: Option<ItDualProfileState>,
    /// Invoked with `(theme_id, kind)` when the user chooses a theme card.
    on_select_theme: EventHandler<(String, ThemeKind)>,
) -> Element {
    let total_count = DARK_THEMES.len() + LIGHT_THEMES.len() + custom_themes.len();
    let custom_for_css = custom_themes.clone();

    rsx! {
        ItCard {
            heading: "Theme Gallery",
            actions: rsx! {
                ItBadge { tone: ItTone::Neutral,
                    span { class: "it-num", "{total_count} themes" }
                }
            },
            GalleryStylesheet { custom_themes: custom_for_css }
            ThemeGroup {
                heading: "Dark Themes",
                themes: DARK_THEMES.to_vec(),
                active_theme_id: active_theme_id.clone(),
                theme_label_overrides: theme_label_overrides.clone(),
                dual_profile: dual_profile.clone(),
                on_select_theme: on_select_theme,
            }
            ThemeGroup {
                heading: "Light Themes",
                themes: LIGHT_THEMES.to_vec(),
                active_theme_id: active_theme_id.clone(),
                theme_label_overrides: theme_label_overrides.clone(),
                dual_profile: dual_profile.clone(),
                on_select_theme: on_select_theme,
            }
            if !custom_themes.is_empty() {
                ThemeGroup {
                    heading: "Custom Themes",
                    themes: custom_themes,
                    active_theme_id: active_theme_id,
                    theme_label_overrides: theme_label_overrides,
                    dual_profile: dual_profile,
                    on_select_theme: on_select_theme,
                }
            }
        }
    }
}

#[component]
fn ThemeGroup(
    #[props(into)] heading: String,
    themes: Vec<ThemeDefinition>,
    #[props(into)] active_theme_id: String,
    theme_label_overrides: BTreeMap<String, String>,
    dual_profile: Option<ItDualProfileState>,
    on_select_theme: EventHandler<(String, ThemeKind)>,
) -> Element {
    let count = themes.len();
    rsx! {
        div { class: "it-settings-group-head",
            span { "{heading}" }
            ItBadge { tone: ItTone::Muted,
                span { class: "it-num", "{count}" }
            }
        }
        div { class: "it-theme-grid",
            for theme in themes {
                {
                    let id = theme.id.as_str().to_string();
                    let id_for_cb = id.clone();
                    let is_active = id == active_theme_id;
                    let card_cls = if is_active {
                        "it-theme-card is-active"
                    } else {
                        "it-theme-card"
                    };
                    let display_name = display_name_for(
                        &theme_label_overrides,
                        &id,
                        theme.name.as_ref(),
                    )
                    .to_string();
                    let kind = theme.kind;
                    let polarity_label = match kind {
                        ThemeKind::Dark => "DARK",
                        ThemeKind::Light => "LIGHT",
                    };
                    let in_use_by = dual_profile
                        .as_ref()
                        .and_then(|dp| dp.in_use_by_other_profile(&id, kind));
                    let is_locked = dual_profile
                        .as_ref()
                        .and_then(|dp| dp.locked_by_other_profile(&id, kind))
                        .is_some();

                    rsx! {
                        button {
                            key: "{id}",
                            r#type: "button",
                            class: "{card_cls}",
                            "data-it-card-theme": "{id}",
                            disabled: is_locked,
                            aria_disabled: is_locked.then_some("true"),
                            aria_pressed: bool_attr(is_active),
                            onclick: move |_| {
                                if !is_locked {
                                    on_select_theme.call((id_for_cb.clone(), kind));
                                }
                            },
                            div { class: "it-theme-card-strip",
                                span { class: "it-theme-card-dots",
                                    for dot_idx in 0..5 {
                                        span {
                                            key: "{dot_idx}",
                                            class: "it-swatch-dot",
                                            "data-it-card-dot": "{dot_idx}",
                                            aria_hidden: "true",
                                        }
                                    }
                                }
                                if is_active {
                                    ItIcon { id: IconId::Check, size: IconSize::Xs }
                                }
                            }
                            div { class: "it-theme-card-meta",
                                span { class: "it-theme-card-name", "{display_name}" }
                                div { class: "it-btn-group",
                                    ItBadge { tone: ItTone::Neutral, uppercase: true, "{polarity_label}" }
                                    if !theme.is_builtin {
                                        ItBadge { tone: ItTone::Accent, uppercase: true, "CUSTOM" }
                                    }
                                    if let Some(other_label) = in_use_by {
                                        ItBadge { tone: ItTone::Info, "In use by {other_label}" }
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

/// Section 6: Polarity-aware 11-swatch accent picker, custom hex override, and WCAG warning.
#[component]
pub fn AccentPickerSection(
    /// Current theme configuration.
    config: ThemeConfig,
    /// Resolved active theme snapshot.
    resolved: ResolvedTheme,
    /// Optional parse error surfaced when user enters a malformed hex override.
    #[props(optional, into)]
    hex_error: Option<String>,
    /// Invoked when user chooses `"Theme Default"` (`None`) or a curated swatch ID.
    on_select_swatch: EventHandler<Option<String>>,
    /// Invoked when user edits the custom hex picker or text input.
    on_change_hex: EventHandler<String>,
    /// Invoked when user clears a custom hex override.
    on_clear_override: EventHandler<()>,
) -> Element {
    let meter = resolved.accent_contrast_meter();
    let min_ratio = meter.min_ratio();
    let (grade_tone, grade_icon, grade_label) = wcag_headline_badge(min_ratio);
    let surface_ratio = meter.on_surface.rounded_ratio();
    let ink_ratio = meter.ink_on_accent.rounded_ratio();
    let has_override = config.vibe.accent_override.is_some();

    rsx! {
        ItCard {
            heading: "Accent Swatch & Contrast",
            actions: rsx! {
                ItBadge { tone: grade_tone, leading_icon: grade_icon,
                    span { class: "it-num", "{min_ratio:.1}:1 {grade_label}" }
                }
                if has_override {
                    ItButton {
                        variant: ItButtonVariant::Ghost,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::Close,
                        onclick: move |_| on_clear_override.call(()),
                        "Clear Override"
                    }
                }
            },
            ItColorPicker {
                selected_swatch_id: config.accent_swatch_id,
                custom_hex: config.vibe.accent_override,
                kind: Some(resolved.kind),
                surface_bg: Some(resolved.effective_palette.bg_surface),
                on_select_swatch: move |swatch| on_select_swatch.call(swatch),
                on_change_hex: move |hex| on_change_hex.call(hex),
            }
            if let Some(err) = hex_error {
                ItBanner { tone: ItAlertTone::Danger, heading: "Invalid Accent Hex", "{err}" }
            }
            if !meter.passes_aa() {
                ItBanner {
                    tone: ItAlertTone::Warn,
                    heading: "Low Accent Contrast",
                    actions: rsx! {
                        ItBadge { tone: ItTone::Warn, uppercase: true, "LOW" }
                    },
                    span {
                        "Accent contrast drops below WCAG AA (4.5:1): surface "
                        span { class: "it-num", "{surface_ratio:.2}:1" }
                        ", ink "
                        span { class: "it-num", "{ink_ratio:.2}:1" }
                        "."
                    }
                }
            }
        }
    }
}

#[component]
fn GalleryStylesheet(custom_themes: Vec<ThemeDefinition>) -> Element {
    let builtin_css = builtin_gallery_stylesheet();
    if custom_themes.is_empty() {
        return rsx! {
            style { "{builtin_css}" }
        };
    }
    let mut css = String::with_capacity(builtin_css.len() + custom_themes.len() * 256);
    css.push_str(builtin_css);
    for theme in &custom_themes {
        write_theme_card_rules(&mut css, theme);
    }
    rsx! {
        style { "{css}" }
    }
}

fn builtin_gallery_stylesheet() -> &'static str {
    static BUILTIN: OnceLock<String> = OnceLock::new();
    BUILTIN.get_or_init(|| {
        let mut css = String::with_capacity(4096);
        for theme in DARK_THEMES.iter().chain(LIGHT_THEMES.iter()) {
            write_theme_card_rules(&mut css, theme);
        }
        css
    })
}

fn write_theme_card_rules(css: &mut String, theme: &ThemeDefinition) {
    let id = theme.id.as_str();
    let p = theme.palette;
    let _ = writeln!(
        css,
        ".it-theme-grid [data-it-card-theme=\"{id}\"] .it-theme-card-strip {{ background: {}; border-color: {}; }}",
        p.bg_canvas, p.border_default
    );
    let dots: [HexColor; 5] = [
        p.accent_primary,
        p.accent_secondary,
        p.status_safe,
        p.status_warn,
        p.status_danger,
    ];
    for (idx, color) in dots.iter().enumerate() {
        let _ = writeln!(
            css,
            ".it-theme-grid [data-it-card-theme=\"{id}\"] [data-it-card-dot=\"{idx}\"] {{ background: {color}; }}"
        );
    }
}
