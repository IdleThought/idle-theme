//! Global workbench chrome: top bar, collapsible 7-view sidebar, footer, toasts, copy dialog.

use std::sync::OnceLock;

use dioxus::prelude::*;
use idle_theme_core::{
    BUILTIN_SWATCHES, BUILTIN_THEMES, Density, GlassIntensity, ThemeKind, round2,
};
use idle_theme_css::{DEFINED_IT_CLASSES, DEFINED_IT_VARS};
use idle_theme_dioxus::{
    ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItIcon, ItIconButton, ItIconButtonVariant,
    ItModal, ItModalSize, ItNavGroup, ItNavItem, ItPopover, ItSegmented, ItSegmentedOption,
    ItSelect, ItSelectOption, ItSidebar, ItStatusDot, ItStatusFooter, ItSwitch, ItTextarea,
    ItThemeToggle, ItToast, ItToastStack, ItTone, ItTopBar, wcag_headline_badge,
};
use idle_theme_icons::{IconId, IconSize};

use crate::state::{CopyFallbackState, PersistenceStatus, StudioState, StudioView, ToastItem};

#[derive(Clone, PartialEq)]
struct TopBarSlice {
    active_view: StudioView,
    theme_id: String,
    min_ratio_bits: u64,
    min_ratio: f64,
    density: Density,
    glass: GlassIntensity,
    inspect_spacing: bool,
    a11y_popover_open: bool,
    simulate_reduced_motion: bool,
    simulate_reduced_transparency: bool,
    theme_options: Vec<ItSelectOption>,
}

fn static_density_opts() -> Vec<ItSegmentedOption> {
    static OPTS: OnceLock<Vec<ItSegmentedOption>> = OnceLock::new();
    OPTS.get_or_init(|| {
        vec![
            seg_opt("comfortable", "Comfortable"),
            seg_opt("compact", "Compact"),
        ]
    })
    .clone()
}

fn static_glass_opts() -> Vec<ItSegmentedOption> {
    static OPTS: OnceLock<Vec<ItSegmentedOption>> = OnceLock::new();
    OPTS.get_or_init(|| {
        vec![
            seg_opt("liquid", "Liquid"),
            seg_opt("subtle", "Subtle"),
            seg_opt("crisp", "Crisp"),
        ]
    })
    .clone()
}

fn seg_opt(value: &str, label: &str) -> ItSegmentedOption {
    ItSegmentedOption {
        value: value.to_string(),
        label: label.to_string(),
        icon: None,
        disabled: false,
    }
}

/// Sticky Plane 2 workbench toolbar with live theme, polarity, density, glass, and inspect controls.
#[component]
pub fn StudioTopBar(state: Signal<StudioState>) -> Element {
    let slice_memo = use_memo(move || {
        let st = state.read();
        let resolved = st.resolved_theme();
        let min_ratio = resolved.wcag_report().min_ratio();
        let theme_options = st
            .registry
            .all_themes()
            .map(|def| ItSelectOption {
                value: def.id.to_string(),
                label: def.name.to_string(),
                disabled: false,
            })
            .collect();
        TopBarSlice {
            active_view: st.active_view,
            theme_id: resolved.theme_id().to_string(),
            min_ratio_bits: min_ratio.to_bits(),
            min_ratio,
            density: st.config.density,
            glass: st.config.glass,
            inspect_spacing: st.inspect_spacing,
            a11y_popover_open: st.a11y_popover_open,
            simulate_reduced_motion: st.simulate_reduced_motion,
            simulate_reduced_transparency: st.simulate_reduced_transparency,
            theme_options,
        }
    });
    let snap = slice_memo.read().clone();
    let _ = snap.min_ratio_bits;
    let (wcag_tone, wcag_icon, wcag_grade) = wcag_headline_badge(snap.min_ratio);

    let density_val = match snap.density {
        Density::Comfortable => "comfortable",
        Density::Compact => "compact",
    };
    let glass_val = match snap.glass {
        GlassIntensity::Liquid => "liquid",
        GlassIntensity::Subtle => "subtle",
        GlassIntensity::Crisp => "crisp",
    };

    rsx! {
        ItTopBar {
            sticky: true,
            wrap: true,
            start: rsx! {
                span { class: "studio-brand",
                    ItIcon { id: IconId::Layers, size: IconSize::Sm }
                    span { "Idle Theme Studio" }
                }
                ItBadge { tone: ItTone::Neutral, "{snap.active_view.label()}" }
                ItBadge { tone: wcag_tone, leading_icon: wcag_icon,
                    span { class: "it-num", "{wcag_grade} {round2(snap.min_ratio):.2}:1" }
                }
            },
            center: rsx! {
                div { class: "studio-topbar-controls",
                    ItSelect {
                        options: snap.theme_options,
                        value: snap.theme_id,
                        aria_label: "Quick theme selector".to_string(),
                        class: "studio-theme-select".to_string(),
                        onchange: move |evt: FormEvent| {
                            state.write().select_theme(&evt.value());
                        },
                    }
                    ItThemeToggle {
                        size: ItButtonSize::Sm,
                        on_toggle: move |_| state.write().toggle_polarity(),
                    }
                    ItSegmented {
                        options: static_density_opts(),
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
                        options: static_glass_opts(),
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
    let nav_memo = use_memo(move || {
        let st = state.read();
        (st.active_view, st.sidebar_collapsed)
    });
    let (active_view, collapsed) = *nav_memo.read();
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
                        active: active_view == view,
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
                        active: active_view == view,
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

#[derive(Clone, PartialEq)]
struct FooterSlice {
    theme_id: String,
    kind: ThemeKind,
    density: Density,
    glass: GlassIntensity,
    min_ratio_bits: u64,
    persistence_status: PersistenceStatus,
}

/// Bottom telemetry footer showing resolved theme state, persistence, and catalog counts.
#[component]
pub fn StudioStatusFooter(state: Signal<StudioState>) -> Element {
    let footer_memo = use_memo(move || {
        let st = state.read();
        let resolved = st.resolved_theme();
        let min_ratio = resolved.wcag_report().min_ratio();
        FooterSlice {
            theme_id: resolved.theme_id().to_string(),
            kind: resolved.kind,
            density: resolved.density,
            glass: resolved.glass,
            min_ratio_bits: min_ratio.to_bits(),
            persistence_status: st.persistence_status,
        }
    });
    let snap = footer_memo.read().clone();
    let (wcag_tone, _, wcag_grade) = wcag_headline_badge(f64::from_bits(snap.min_ratio_bits));
    let persist_tone = match snap.persistence_status {
        PersistenceStatus::Saved => ItTone::Safe,
        PersistenceStatus::SessionOnly => ItTone::Muted,
        PersistenceStatus::SaveError => ItTone::Danger,
    };

    rsx! {
        ItStatusFooter {
            start: rsx! {
                span { class: "studio-mono", "{snap.theme_id}" }
                span { class: "studio-footer-sep", "|" }
                span { "{snap.kind.as_str()}" }
                span { class: "studio-footer-sep", "|" }
                ItBadge { tone: wcag_tone,
                    span { class: "it-num", "{wcag_grade}" }
                }
                span { class: "studio-footer-sep", "|" }
                span { "{snap.density:?} / {snap.glass:?}" }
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
    let overlay_memo = use_memo(move || {
        let st = state.read();
        (st.toasts.clone(), st.copy_fallback.clone())
    });
    let (toasts, fallback): (Vec<ToastItem>, Option<CopyFallbackState>) =
        overlay_memo.read().clone();

    rsx! {
        ItToastStack {
            for toast in toasts {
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
