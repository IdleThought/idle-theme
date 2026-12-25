//! Global workbench chrome: top bar, collapsible 7-view sidebar, footer, toasts, copy dialog.

use dioxus::prelude::*;
use idle_theme_core::{
    BUILTIN_SWATCHES, BUILTIN_THEMES, Density, GlassIntensity, ThemeKind, round2,
};
use idle_theme_css::{DEFINED_IT_CLASSES, DEFINED_IT_VARS};
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItIcon, ItIconButton, ItIconButtonVariant,
    ItModal, ItModalSize, ItNavGroup, ItNavItem, ItPopover, ItSegmented, ItSegmentedOption,
    ItSelect, ItSelectOption, ItSidebar, ItStatusDot, ItStatusFooter, ItSwitch, ItTextarea,
    ItToast, ItToastStack, ItTone, ItTopBar, wcag_headline_badge,
};
use idle_theme_icons::{IconId, IconSize};

use crate::state::{StudioState, StudioView};

/// Sticky Plane 2 workbench toolbar with live theme, polarity, density, glass, and inspect controls.
#[component]
pub fn StudioTopBar(state: Signal<StudioState>) -> Element {
    let snap = state.read().clone();
    let resolved = snap.resolved_theme();
    let min_ratio = resolved.wcag_report().min_ratio();
    let (wcag_tone, wcag_icon, wcag_grade) = wcag_headline_badge(min_ratio);
    let overrides = snap.simulated_app.theme_label_overrides();

    let theme_options: Vec<ItSelectOption> = snap
        .registry
        .all_themes()
        .map(|def| {
            let label = overrides
                .get(def.id.as_str())
                .cloned()
                .unwrap_or_else(|| def.name.to_string());
            ItSelectOption {
                value: def.id.to_string(),
                label,
                disabled: false,
            }
        })
        .collect();

    let density_opts = vec![
        ItSegmentedOption {
            value: "comfortable".to_string(),
            label: "Comfortable".to_string(),
            icon: None,
            disabled: false,
        },
        ItSegmentedOption {
            value: "compact".to_string(),
            label: "Compact".to_string(),
            icon: None,
            disabled: false,
        },
    ];
    let glass_opts = vec![
        ItSegmentedOption {
            value: "liquid".to_string(),
            label: "Liquid".to_string(),
            icon: None,
            disabled: false,
        },
        ItSegmentedOption {
            value: "subtle".to_string(),
            label: "Subtle".to_string(),
            icon: None,
            disabled: false,
        },
        ItSegmentedOption {
            value: "crisp".to_string(),
            label: "Crisp".to_string(),
            icon: None,
            disabled: false,
        },
    ];

    let polarity_icon = match resolved.kind {
        ThemeKind::Dark => IconId::Sun,
        ThemeKind::Light => IconId::Moon,
    };
    let density_val = match snap.config.density {
        Density::Comfortable => "comfortable",
        Density::Compact => "compact",
    };
    let glass_val = match snap.config.glass {
        GlassIntensity::Liquid => "liquid",
        GlassIntensity::Subtle => "subtle",
        GlassIntensity::Crisp => "crisp",
    };

    rsx! {
        ItTopBar {
            sticky: true,
            start: rsx! {
                span { class: "studio-brand",
                    ItIcon { id: IconId::Layers, size: IconSize::Sm }
                    span { "Idle Theme Studio" }
                }
                ItBadge { tone: ItTone::Neutral, "{snap.active_view.label()}" }
                ItBadge { tone: wcag_tone, leading_icon: wcag_icon,
                    span { class: "it-num", "{wcag_grade} {round2(min_ratio):.2}:1" }
                }
            },
            center: rsx! {
                div { class: "studio-topbar-controls",
                    ItSelect {
                        options: theme_options,
                        value: resolved.theme_id().to_string(),
                        aria_label: "Quick theme selector".to_string(),
                        class: "studio-theme-select".to_string(),
                        onchange: move |evt: FormEvent| {
                            state.write().select_theme(&evt.value());
                        },
                    }
                    ItIconButton {
                        icon: polarity_icon,
                        aria_label: "Toggle dark or light polarity".to_string(),
                        variant: ItIconButtonVariant::Default,
                        size: ItButtonSize::Sm,
                        onclick: move |_| state.write().toggle_polarity(),
                    }
                    ItSegmented {
                        options: density_opts,
                        value: density_val.to_string(),
                        aria_label: "Density preset".to_string(),
                        on_change: move |val: String| {
                            let next = if val == "compact" {
                                Density::Compact
                            } else {
                                Density::Comfortable
                            };
                            state.write().set_density(next);
                        },
                    }
                    ItSegmented {
                        options: glass_opts,
                        value: glass_val.to_string(),
                        aria_label: "Glass intensity".to_string(),
                        on_change: move |val: String| {
                            let next = match val.as_str() {
                                "liquid" => GlassIntensity::Liquid,
                                "subtle" => GlassIntensity::Subtle,
                                _ => GlassIntensity::Crisp,
                            };
                            state.write().set_glass(next);
                        },
                    }
                }
            },
            end: rsx! {
                ItButton {
                    variant: ItButtonVariant::Default,
                    size: ItButtonSize::Sm,
                    leading_icon: IconId::Crosshair,
                    active: snap.inspect_spacing,
                    pressed: Some(snap.inspect_spacing),
                    onclick: move |_| state.write().toggle_inspect_spacing(),
                    "Inspect Spacing"
                }
                ItPopover {
                    open: snap.a11y_popover_open,
                    aria_label: "Accessibility overrides".to_string(),
                    trigger: rsx! {
                        ItIconButton {
                            icon: IconId::Activity,
                            aria_label: "Accessibility overrides".to_string(),
                            variant: ItIconButtonVariant::Default,
                            size: ItButtonSize::Sm,
                            active: snap.a11y_popover_open,
                            expanded: Some(snap.a11y_popover_open),
                            onclick: move |_| {
                                let mut w = state.write();
                                w.a11y_popover_open = !w.a11y_popover_open;
                            },
                        }
                    },
                    div { class: "studio-popover-stack",
                        p { class: "studio-popover-title", "Accessibility Simulation" }
                        ItSwitch {
                            checked: snap.simulate_reduced_motion,
                            label: "Reduced Motion".to_string(),
                            description: "Collapses transitions to 0ms".to_string(),
                            on_toggle: move |val| state.write().set_reduced_motion(val),
                        }
                        ItSwitch {
                            checked: snap.simulate_reduced_transparency,
                            label: "Reduced Transparency".to_string(),
                            description: "Disables Plane 2 chrome blur".to_string(),
                            on_toggle: move |val| state.write().set_reduced_transparency(val),
                        }
                    }
                }
            },
        }
    }
}

/// Collapsible navigation rail listing all 7 Studio views in 2 semantic groups.
#[component]
pub fn StudioSidebar(state: Signal<StudioState>) -> Element {
    let snap = state.read().clone();
    let collapsed = snap.sidebar_collapsed;
    let version = env!("CARGO_PKG_VERSION");

    rsx! {
        ItSidebar {
            collapsed: collapsed,
            aria_label: "Studio navigation".to_string(),
            on_toggle_collapse: move |_| state.write().toggle_sidebar(),
            footer: rsx! {
                if !collapsed {
                    div { class: "studio-sidebar-meta",
                        span { class: "it-num", "v{version}" }
                        span { "7-view workbench" }
                    }
                }
            },
            ItNavGroup { label: "Design System".to_string(),
                for view in StudioView::DESIGN_GROUP {
                    ItNavItem {
                        key: "{view.as_str()}",
                        label: view.label().to_string(),
                        icon: view.icon(),
                        active: snap.active_view == view,
                        collapsed: collapsed,
                        badge: view.badge_text().map(|txt| rsx! {
                            ItBadge { tone: ItTone::Neutral,
                                span { class: "it-num", "{txt}" }
                            }
                        }),
                        onclick: move |_| state.write().set_active_view(view),
                    }
                }
            }
            ItNavGroup { label: "Verification".to_string(), divider: true,
                for view in StudioView::VERIFY_GROUP {
                    ItNavItem {
                        key: "{view.as_str()}",
                        label: view.label().to_string(),
                        icon: view.icon(),
                        active: snap.active_view == view,
                        collapsed: collapsed,
                        badge: view.badge_text().map(|txt| rsx! {
                            ItBadge { tone: ItTone::Neutral,
                                span { class: "it-num", "{txt}" }
                            }
                        }),
                        onclick: move |_| state.write().set_active_view(view),
                    }
                }
            }
        }
    }
}

/// Bottom telemetry footer showing resolved theme state, persistence, and catalog counts.
#[component]
pub fn StudioStatusFooter(state: Signal<StudioState>) -> Element {
    let snap = state.read().clone();
    let resolved = snap.resolved_theme();
    let min_ratio = resolved.wcag_report().min_ratio();
    let (wcag_tone, _, wcag_grade) = wcag_headline_badge(min_ratio);
    let persist_tone = match snap.persistence_status {
        crate::state::PersistenceStatus::Saved => ItTone::Safe,
        crate::state::PersistenceStatus::SessionOnly => ItTone::Muted,
        crate::state::PersistenceStatus::SaveError => ItTone::Danger,
    };

    rsx! {
        ItStatusFooter {
            start: rsx! {
                span { class: "studio-mono", "{resolved.theme_id()}" }
                span { class: "studio-footer-sep", "|" }
                span { "{resolved.kind.as_str()}" }
                span { class: "studio-footer-sep", "|" }
                ItBadge { tone: wcag_tone,
                    span { class: "it-num", "{wcag_grade}" }
                }
                span { class: "studio-footer-sep", "|" }
                span { "{resolved.density:?} / {resolved.glass:?}" }
            },
            center: rsx! {
                ItStatusDot { tone: persist_tone }
                span { "{snap.persistence_status.label()}" }
            },
            end: rsx! {
                span { class: "it-num",
                    "{BUILTIN_THEMES.len()} themes | {BUILTIN_SWATCHES.len()} swatches | {IconId::ALL.len()} icons | {DEFINED_IT_VARS.len()} vars | {DEFINED_IT_CLASSES.len()} classes"
                }
            },
        }
    }
}

/// Global toast stack and inline copy-fallback modal dialog.
#[component]
pub fn StudioOverlays(state: Signal<StudioState>) -> Element {
    let snap = state.read().clone();
    let fallback = snap.copy_fallback.clone();

    rsx! {
        ItToastStack {
            for toast in snap.toasts {
                ItToast {
                    key: "{toast.id}",
                    tone: toast.tone,
                    heading: toast.heading,
                    body: toast.body,
                    on_dismiss: move |_| state.write().dismiss_toast(toast.id),
                }
            }
        }
        if let Some(payload) = fallback {
            ItModal {
                open: true,
                heading: format!("Copy {}", payload.label),
                size: ItModalSize::Lg,
                heading_id: "studio-copy-fallback-title".to_string(),
                on_close: move |_| state.write().close_copy_fallback(),
                footer: rsx! {
                    ItButton {
                        variant: ItButtonVariant::Primary,
                        onclick: move |_| state.write().close_copy_fallback(),
                        "Close"
                    }
                },
                div { class: "studio-copy-fallback",
                    p { class: "it-panel-desc",
                        "Select and copy the snippet below (clipboard API unavailable in this runtime)."
                    }
                    ItTextarea {
                        value: payload.content,
                        readonly: true,
                        rows: 12,
                        aria_label: "Copy fallback snippet".to_string(),
                    }
                }
            }
        }
    }
}
