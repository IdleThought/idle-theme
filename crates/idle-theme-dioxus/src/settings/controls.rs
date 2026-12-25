//! Sections 4, 7 & 8 — Appearance mode, material/density/font scale grid, and vibe tweaks.

use dioxus::prelude::*;
use idle_theme_core::{
    AmbientGlowLevel, AppThemeDefaults, AppearanceMode, AreaFillOpacity, ChartColorMode,
    CornerStyle, Density, FONT_SCALE_MAX_PCT, FONT_SCALE_MIN_PCT, GlassIntensity, LineStrokeStyle,
    ThemeConfig, VibeTweaks,
};
use idle_theme_icons::IconId;

use crate::containers::ItCard;
use crate::controls_buttons::{
    ItButtonSize, ItIconButton, ItSegmented, ItSegmentedOption, ItSwitch,
};
use crate::controls_inputs::{ItSelect, ItSelectOption, ItSlider};
use crate::data::{ItBadge, ItTone};

use super::types::{corners_label, density_label, glass_label, glow_label};

/// Section 4: Appearance mode selector (`Dark` | `Light` | `Follow Windows`).
#[component]
pub fn AppearanceModeSection(
    /// Current appearance mode.
    appearance: AppearanceMode,
    /// Host-provided OS dark-mode flag shown when `FollowWindows` is selected.
    os_prefers_dark: bool,
    /// Invoked with the selected appearance mode.
    on_change: EventHandler<AppearanceMode>,
) -> Element {
    let options = vec![
        ItSegmentedOption {
            value: "dark".to_string(),
            label: "Dark".to_string(),
            icon: Some(IconId::Moon),
            disabled: false,
        },
        ItSegmentedOption {
            value: "light".to_string(),
            label: "Light".to_string(),
            icon: Some(IconId::Sun),
            disabled: false,
        },
        ItSegmentedOption {
            value: "follow-windows".to_string(),
            label: "Follow Windows".to_string(),
            icon: Some(IconId::Tv),
            disabled: false,
        },
    ];
    let current = match appearance {
        AppearanceMode::Dark => "dark",
        AppearanceMode::Light => "light",
        AppearanceMode::FollowWindows => "follow-windows",
    };
    let os_label = if os_prefers_dark {
        "OS: Dark"
    } else {
        "OS: Light"
    };

    rsx! {
        ItCard {
            heading: "Appearance Mode",
            actions: (appearance == AppearanceMode::FollowWindows).then(|| rsx! {
                ItBadge { tone: ItTone::Info, "{os_label}" }
            }),
            ItSegmented {
                options: options,
                value: current,
                aria_label: "Appearance mode",
                on_change: move |val: String| {
                    let next = match val.as_str() {
                        "light" => AppearanceMode::Light,
                        "follow-windows" => AppearanceMode::FollowWindows,
                        _ => AppearanceMode::Dark,
                    };
                    on_change.call(next);
                },
            }
        }
    }
}

/// Section 7: Two-column grid for Glass, Ambient Glow, Corners, Density, and UI Font Scale.
#[component]
pub fn MaterialAndDensityGrid(
    /// Current theme configuration.
    config: ThemeConfig,
    /// Application defaults used to label `(App default)` pills.
    defaults: AppThemeDefaults,
    /// Invoked when glass intensity changes.
    on_change_glass: EventHandler<GlassIntensity>,
    /// Invoked when ambient glow changes.
    on_change_glow: EventHandler<AmbientGlowLevel>,
    /// Invoked when corner preset changes.
    on_change_corners: EventHandler<CornerStyle>,
    /// Invoked when layout density changes.
    on_change_density: EventHandler<Density>,
    /// Invoked when UI font scale percentage changes (`85..=135`).
    on_change_font_scale: EventHandler<u16>,
) -> Element {
    let scale = config.vibe.effective_font_scale_pct();
    let preset_val = ((scale / 5) * 5).clamp(FONT_SCALE_MIN_PCT, FONT_SCALE_MAX_PCT);
    let scale_presets: Vec<ItSelectOption> = (FONT_SCALE_MIN_PCT..=FONT_SCALE_MAX_PCT)
        .step_by(5)
        .map(|pct| ItSelectOption {
            value: pct.to_string(),
            label: format!("{pct}%"),
            disabled: false,
        })
        .collect();
    let glass_default_label = format!("{} (App default)", glass_label(defaults.glass));
    let glow_default_label = format!("{} (App default)", glow_label(defaults.glow));
    let corners_default_label = format!("{} (App default)", corners_label(defaults.corners));
    let density_default_label = format!("{} (App default)", density_label(defaults.density));

    rsx! {
        div { class: "it-settings-controls-grid",
            ItCard {
                heading: "Glass Intensity",
                actions: rsx! {
                    ItBadge { tone: ItTone::Accent, "{glass_default_label}" }
                },
                ItSegmented {
                    options: seg_opts(&[
                        ("liquid", "Liquid"),
                        ("subtle", "Subtle"),
                        ("crisp", "Crisp"),
                    ]),
                    value: match config.glass {
                        GlassIntensity::Liquid => "liquid",
                        GlassIntensity::Subtle => "subtle",
                        GlassIntensity::Crisp => "crisp",
                    },
                    aria_label: "Glass intensity",
                    on_change: move |val: String| {
                        let next = match val.as_str() {
                            "liquid" => GlassIntensity::Liquid,
                            "subtle" => GlassIntensity::Subtle,
                            _ => GlassIntensity::Crisp,
                        };
                        on_change_glass.call(next);
                    },
                }
                p { class: "it-settings-meta",
                    "Crisp uses 0px blur for gaming-safe rendering. OS reduced transparency automatically collapses glass to Crisp."
                }
            }
            ItCard {
                heading: "Ambient Glow",
                actions: rsx! {
                    ItBadge { tone: ItTone::Neutral, "{glow_default_label}" }
                },
                ItSegmented {
                    options: seg_opts(&[
                        ("off", "Off"),
                        ("subtle", "Subtle"),
                        ("vivid", "Vivid"),
                    ]),
                    value: match config.glow {
                        AmbientGlowLevel::Off => "off",
                        AmbientGlowLevel::Subtle => "subtle",
                        AmbientGlowLevel::Vivid => "vivid",
                    },
                    aria_label: "Ambient glow",
                    on_change: move |val: String| {
                        let next = match val.as_str() {
                            "subtle" => AmbientGlowLevel::Subtle,
                            "vivid" => AmbientGlowLevel::Vivid,
                            _ => AmbientGlowLevel::Off,
                        };
                        on_change_glow.call(next);
                    },
                }
                p { class: "it-settings-meta",
                    "Controls soft Plane 0 canvas gradients behind cards without blurring text."
                }
            }
            ItCard {
                heading: "Corner Style",
                actions: rsx! {
                    ItBadge { tone: ItTone::Neutral, "{corners_default_label}" }
                },
                ItSegmented {
                    options: seg_opts(&[
                        ("sharp", "Sharp"),
                        ("modern", "Modern"),
                        ("soft", "Soft"),
                    ]),
                    value: match config.corners {
                        CornerStyle::Sharp => "sharp",
                        CornerStyle::Modern => "modern",
                        CornerStyle::Soft => "soft",
                    },
                    aria_label: "Corner style",
                    on_change: move |val: String| {
                        let next = match val.as_str() {
                            "sharp" => CornerStyle::Sharp,
                            "soft" => CornerStyle::Soft,
                            _ => CornerStyle::Modern,
                        };
                        on_change_corners.call(next);
                    },
                }
            }
            ItCard {
                heading: "Spatial Density",
                actions: rsx! {
                    ItBadge { tone: ItTone::Neutral, "{density_default_label}" }
                },
                ItSegmented {
                    options: seg_opts(&[
                        ("comfortable", "Comfortable"),
                        ("compact", "Compact"),
                    ]),
                    value: match config.density {
                        Density::Comfortable => "comfortable",
                        Density::Compact => "compact",
                    },
                    aria_label: "Spatial density",
                    on_change: move |val: String| {
                        let next = match val.as_str() {
                            "compact" => Density::Compact,
                            _ => Density::Comfortable,
                        };
                        on_change_density.call(next);
                    },
                }
                p { class: "it-settings-meta",
                    "Comfortable balances everyday desktop spacing; Compact lowers chrome height for dense toolbars and media rails."
                }
            }
            ItCard {
                heading: "UI Font Scale",
                actions: rsx! {
                    ItBadge { tone: ItTone::Info,
                        span { class: "it-num", "{scale}%" }
                    }
                },
                div { class: "it-font-scale-row",
                    ItIconButton {
                        icon: IconId::Minus,
                        aria_label: "Decrease UI font scale",
                        size: ItButtonSize::Sm,
                        disabled: scale <= FONT_SCALE_MIN_PCT,
                        onclick: move |_| {
                            on_change_font_scale
                                .call(VibeTweaks::clamp_font_scale(scale.saturating_sub(5)));
                        },
                    }
                    ItSlider {
                        min: f64::from(FONT_SCALE_MIN_PCT),
                        max: f64::from(FONT_SCALE_MAX_PCT),
                        step: 1.0,
                        value: f64::from(scale),
                        unit_label: "%",
                        aria_label: "UI font scale",
                        oninput: move |evt: FormEvent| {
                            if let Ok(parsed) = evt.value().parse::<f64>() {
                                let clamped = VibeTweaks::clamp_font_scale(parsed.round() as u16);
                                on_change_font_scale.call(clamped);
                            }
                        },
                    }
                    ItIconButton {
                        icon: IconId::Plus,
                        aria_label: "Increase UI font scale",
                        size: ItButtonSize::Sm,
                        disabled: scale >= FONT_SCALE_MAX_PCT,
                        onclick: move |_| {
                            on_change_font_scale
                                .call(VibeTweaks::clamp_font_scale(scale.saturating_add(5)));
                        },
                    }
                    ItSelect {
                        options: scale_presets,
                        value: preset_val.to_string(),
                        aria_label: "UI font scale preset",
                        onchange: move |evt: FormEvent| {
                            if let Ok(parsed) = evt.value().parse::<u16>() {
                                on_change_font_scale.call(VibeTweaks::clamp_font_scale(parsed));
                            }
                        },
                    }
                }
            }
        }
    }
}

/// Section 8: Chart series mode, line stroke, area fill, and OLED Pure Black controls.
#[component]
pub fn VibeTweaksSection(
    /// Current fine-grained visual and chart tweaks.
    vibe: VibeTweaks,
    /// Invoked with updated vibe tweaks.
    on_change: EventHandler<VibeTweaks>,
) -> Element {
    rsx! {
        ItCard {
            heading: "Chart & OLED Vibe Tweaks",
            div { class: "it-vibe-grid",
                div {
                    p { class: "it-settings-meta", "Chart Series Mode" }
                    ItSegmented {
                        options: seg_opts(&[
                            ("multi", "Multi-Color"),
                            ("mono", "Monochrome"),
                        ]),
                        value: match vibe.chart_color_mode {
                            ChartColorMode::MultiColor => "multi",
                            ChartColorMode::Monochrome => "mono",
                        },
                        aria_label: "Chart series mode",
                        on_change: move |val: String| {
                            let mut next = vibe;
                            next.chart_color_mode = match val.as_str() {
                                "mono" => ChartColorMode::Monochrome,
                                _ => ChartColorMode::MultiColor,
                            };
                            on_change.call(next);
                        },
                    }
                }
                div {
                    p { class: "it-settings-meta", "Line Stroke" }
                    ItSegmented {
                        options: seg_opts(&[
                            ("crisp", "Crisp (1.5px)"),
                            ("bold", "Bold (2.5px)"),
                        ]),
                        value: match vibe.line_stroke {
                            LineStrokeStyle::Crisp => "crisp",
                            LineStrokeStyle::Bold => "bold",
                        },
                        aria_label: "Chart line stroke",
                        on_change: move |val: String| {
                            let mut next = vibe;
                            next.line_stroke = match val.as_str() {
                                "bold" => LineStrokeStyle::Bold,
                                _ => LineStrokeStyle::Crisp,
                            };
                            on_change.call(next);
                        },
                    }
                }
                div {
                    p { class: "it-settings-meta", "Area Fill" }
                    ItSegmented {
                        options: seg_opts(&[
                            ("off", "Off (0%)"),
                            ("subtle", "Subtle (16%)"),
                            ("vibrant", "Vibrant (28%)"),
                        ]),
                        value: match vibe.area_fill {
                            AreaFillOpacity::Off => "off",
                            AreaFillOpacity::Subtle => "subtle",
                            AreaFillOpacity::Vibrant => "vibrant",
                        },
                        aria_label: "Chart area fill opacity",
                        on_change: move |val: String| {
                            let mut next = vibe;
                            next.area_fill = match val.as_str() {
                                "off" => AreaFillOpacity::Off,
                                "vibrant" => AreaFillOpacity::Vibrant,
                                _ => AreaFillOpacity::Subtle,
                            };
                            on_change.call(next);
                        },
                    }
                }
                ItSwitch {
                    checked: vibe.oled_pure_black,
                    label: "OLED Pure Black",
                    description: "Uses a pure black canvas on dark themes",
                    on_toggle: move |checked| {
                        let mut next = vibe;
                        next.oled_pure_black = checked;
                        on_change.call(next);
                    },
                }
            }
        }
    }
}

fn seg_opts(pairs: &[(&str, &str)]) -> Vec<ItSegmentedOption> {
    pairs
        .iter()
        .map(|(value, label)| ItSegmentedOption {
            value: (*value).to_string(),
            label: (*label).to_string(),
            icon: None,
            disabled: false,
        })
        .collect()
}
