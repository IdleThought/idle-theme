//! Top-level `ItAppearanceSettingsPanel` composing all 9 canonical sections.

use dioxus::prelude::*;
use idle_theme_core::{
    AmbientGlowLevel, AppearanceMode, BUILTIN_THEMES, CornerStyle, Density, GlassIntensity,
    ThemeConfig, ThemeDefinition, ThemeKind, VibeTweaks, resolve_theme,
};

use crate::feedback::ItAlertTone;
use crate::provider::try_use_it_theme;
use crate::util::join_classes;

use super::controls::{AppearanceModeSection, MaterialAndDensityGrid, VibeTweaksSection};
use super::dual_profile::{ItProfileKind, ItProfileThemeSelection};
use super::gallery::{AccentPickerSection, ThemeGallerySection};
use super::panel_helpers::{
    DualProfileSection, PanelHeaderSection, apply_theme_selection, build_effective_registry,
    default_dual_profile, emit_cfg, handle_delete_action, handle_duplicate_action,
    handle_hex_change, handle_import_action, sync_profile_accent,
};
pub use super::panel_props::ItAppearanceSettingsPanelProps;
use super::preview::PreviewStrip;
use super::studio_editor::StudioEditorSection;
use super::types::{ItSettingsBanner, display_name_for, export_theme_to_json};

/// Canonical 9-section drop-in Appearance & Theme settings panel.
#[component]
pub fn ItAppearanceSettingsPanel(props: ItAppearanceSettingsPanelProps) -> Element {
    let ctx = try_use_it_theme();
    let defaults = props
        .defaults
        .or_else(|| ctx.as_ref().map(|c| c.defaults))
        .unwrap_or_default();
    let os_prefers_dark = props
        .os_prefers_dark
        .or_else(|| ctx.as_ref().map(|c| c.os_prefers_dark))
        .unwrap_or(true);
    let series_namespace = props
        .series_namespace
        .or_else(|| ctx.as_ref().map(|c| c.series_namespace))
        .unwrap_or_default();
    let overrides = props
        .theme_label_overrides
        .clone()
        .or_else(|| ctx.as_ref().map(|c| c.theme_label_overrides.clone()))
        .unwrap_or_default();

    let ctx_reg = ctx.as_ref().map(|c| &c.registry);
    let initial_cfg = props
        .config
        .clone()
        .or_else(|| ctx.as_ref().map(|c| c.config.clone()))
        .unwrap_or_else(|| ThemeConfig::default_for(defaults));
    let initial_reg = build_effective_registry(
        props.registry.as_ref().or(ctx_reg),
        props.custom_themes.as_deref(),
    );
    let mut local_config = use_signal(move || initial_cfg);
    let mut local_registry = use_signal(move || initial_reg);
    let mut local_dual = use_signal(|| {
        props
            .dual_profile
            .clone()
            .unwrap_or_else(|| default_dual_profile(&local_config.peek(), os_prefers_dark))
    });
    let mut confirm_reset = use_signal(|| props.confirm_reset_open);
    let mut hex_error = use_signal(|| None::<String>);
    let mut studio_banner = use_signal(|| props.status_banner.clone());

    if let Some(cfg) = &props.config
        && *local_config.peek() != *cfg
    {
        local_config.set(cfg.clone());
    }
    if props.registry.is_some() || props.custom_themes.is_some() {
        let synced = build_effective_registry(
            props.registry.as_ref().or(ctx_reg),
            props.custom_themes.as_deref(),
        );
        if local_registry.peek().custom_themes() != synced.custom_themes() {
            local_registry.set(synced);
        }
    }
    if let Some(dp) = &props.dual_profile
        && *local_dual.peek() != *dp
    {
        local_dual.set(dp.clone());
    }

    let config = local_config.read().clone();
    let registry = local_registry.read().clone();
    let resolved = resolve_theme(&config, &registry, defaults, os_prefers_dark);
    let active_theme = registry
        .get(resolved.theme_id())
        .cloned()
        .unwrap_or_else(|| BUILTIN_THEMES[0].clone());
    let active_name =
        display_name_for(&overrides, active_theme.id.as_str(), &active_theme.name).to_string();
    let exported_json = export_theme_to_json(&registry, active_theme.id.as_str())
        .unwrap_or_else(|err| format!("{{\"error\": \"{err}\"}}"));
    let wcag_min = resolved.wcag_report().min_ratio();
    let dual_state = defaults
        .supports_dual_profile
        .then(|| local_dual.read().clone());
    let active_banner = studio_banner
        .read()
        .clone()
        .or_else(|| props.status_banner.clone());
    let panel_cls = join_classes(&["it-settings-panel"], props.class.as_deref());
    let on_change = props.on_change;
    let on_select_profile = props.on_select_profile;
    let on_swap_profiles = props.on_swap_profiles;
    let on_select_theme_for_profile = props.on_select_theme_for_profile;
    let on_change_profile_accent = props.on_change_profile_accent;
    let active_id_for_dup = active_theme.id.as_str().to_string();

    rsx! {
        div { class: "{panel_cls}",
            PanelHeaderSection {
                wcag_min: wcag_min,
                confirm_reset_open: *confirm_reset.read(),
                on_request_reset: move |_| confirm_reset.set(true),
                on_cancel_reset: move |_| confirm_reset.set(false),
                on_confirm_reset: move |_| {
                    let reset_cfg = ThemeConfig::default_for(defaults);
                    confirm_reset.set(false);
                    hex_error.set(None);
                    if let Some(handler) = props.on_reset_defaults {
                        handler.call(reset_cfg.clone());
                    }
                    emit_cfg(local_config, on_change, reset_cfg);
                },
            }
            if let Some(dp) = dual_state.clone() {
                DualProfileSection {
                    state: dp,
                    kind: resolved.kind,
                    on_select: move |profile: ItProfileKind| {
                        let mut next = local_dual.peek().clone();
                        next.active_profile = profile;
                        next.enforce_distinct_pairs();
                        local_dual.set(next.clone());
                        let mut cfg = local_config.peek().clone();
                        next.apply_to_config(&mut cfg);
                        local_config.set(cfg.clone());
                        if let Some(handler) = on_select_profile {
                            handler.call(profile);
                        } else if let Some(handler) = on_change {
                            handler.call(cfg);
                        }
                    },
                    on_swap: move |_| {
                        let mut swapped = local_dual.peek().swapped();
                        swapped.enforce_distinct_pairs();
                        local_dual.set(swapped.clone());
                        let mut cfg = local_config.peek().clone();
                        swapped.apply_to_config(&mut cfg);
                        local_config.set(cfg.clone());
                        if let Some(handler) = on_swap_profiles {
                            handler.call(swapped);
                        } else if let Some(handler) = on_change {
                            handler.call(cfg);
                        }
                    },
                }
            }
            PreviewStrip {
                resolved: resolved,
                theme_name: active_name,
                series_namespace: series_namespace,
            }
            AppearanceModeSection {
                appearance: config.appearance,
                os_prefers_dark: os_prefers_dark,
                on_change: move |mode: AppearanceMode| {
                    let mut next = local_config.peek().clone();
                    next.appearance = mode;
                    if defaults.supports_dual_profile {
                        local_dual.peek().apply_themes_to_config(&mut next);
                    }
                    emit_cfg(local_config, on_change, next);
                },
            }
            ThemeGallerySection {
                custom_themes: registry.custom_themes().to_vec(),
                active_theme_id: active_theme.id.as_str().to_string(),
                theme_label_overrides: overrides,
                dual_profile: dual_state,
                on_select_theme: move |(id, kind): (String, ThemeKind)| {
                    let mut dp = local_dual.peek().clone();
                    let Some(next) = apply_theme_selection(
                        local_config.peek().clone(),
                        id.clone(),
                        kind,
                        defaults,
                        &mut dp,
                    ) else {
                        return;
                    };
                    if defaults.supports_dual_profile {
                        let profile = dp.active_profile;
                        local_dual.set(dp.clone());
                        if let Some(handler) = on_select_theme_for_profile {
                            handler.call(ItProfileThemeSelection {
                                profile,
                                theme_id: id,
                                kind,
                                dual_profile: dp,
                            });
                        }
                    }
                    emit_cfg(local_config, on_change, next);
                },
            }
            AccentPickerSection {
                config: config.clone(),
                resolved: resolved,
                hex_error: hex_error.read().clone(),
                on_select_swatch: move |swatch: Option<String>| {
                    hex_error.set(None);
                    let mut next = local_config.peek().clone();
                    next.accent_swatch_id = swatch.clone();
                    next.vibe.accent_override = None;
                    sync_profile_accent(
                        defaults.supports_dual_profile,
                        local_dual,
                        swatch,
                        None,
                        on_change_profile_accent,
                    );
                    emit_cfg(local_config, on_change, next);
                },
                on_change_hex: move |raw: String| {
                    if let Some((swatch, accent_override)) =
                        handle_hex_change(&raw, local_config, hex_error, on_change)
                    {
                        sync_profile_accent(
                            defaults.supports_dual_profile,
                            local_dual,
                            swatch,
                            accent_override,
                            on_change_profile_accent,
                        );
                    }
                },
                on_clear_override: move |_| {
                    hex_error.set(None);
                    let mut next = local_config.peek().clone();
                    next.vibe.accent_override = None;
                    let swatch = next.accent_swatch_id.clone();
                    sync_profile_accent(
                        defaults.supports_dual_profile,
                        local_dual,
                        swatch,
                        None,
                        on_change_profile_accent,
                    );
                    emit_cfg(local_config, on_change, next);
                },
            }
            MaterialAndDensityGrid {
                config: config.clone(),
                defaults: defaults,
                on_change_glass: move |glass: GlassIntensity| {
                    let mut next = local_config.peek().clone();
                    next.glass = glass;
                    emit_cfg(local_config, on_change, next);
                },
                on_change_glow: move |glow: AmbientGlowLevel| {
                    let mut next = local_config.peek().clone();
                    next.glow = glow;
                    emit_cfg(local_config, on_change, next);
                },
                on_change_corners: move |corners: CornerStyle| {
                    let mut next = local_config.peek().clone();
                    next.corners = corners;
                    emit_cfg(local_config, on_change, next);
                },
                on_change_density: move |density: Density| {
                    let mut next = local_config.peek().clone();
                    next.density = density;
                    emit_cfg(local_config, on_change, next);
                },
                on_change_font_scale: move |pct: u16| {
                    let mut next = local_config.peek().clone();
                    next.vibe.set_font_scale_pct(pct);
                    emit_cfg(local_config, on_change, next);
                },
            }
            VibeTweaksSection {
                vibe: config.vibe,
                on_change: move |vibe: VibeTweaks| {
                    let mut next = local_config.peek().clone();
                    next.vibe = vibe;
                    emit_cfg(local_config, on_change, next);
                },
            }
            StudioEditorSection {
                active_theme: active_theme,
                series_namespace: series_namespace,
                exported_json: exported_json,
                status_banner: active_banner,
                confirm_delete_theme_id: props.confirm_delete_theme_id,
                initial_import_json: props.initial_import_json,
                on_duplicate: move |_| {
                    let mut reg = local_registry.peek().clone();
                    let (res, banner) = handle_duplicate_action(
                        &mut reg,
                        &active_id_for_dup,
                        local_config.peek().clone(),
                    );
                    studio_banner.set(Some(banner));
                    if let Ok((created, next)) = res {
                        local_registry.set(reg);
                        if let Some(handler) = props.on_save_custom {
                            handler.call(created);
                        }
                        emit_cfg(local_config, on_change, next);
                    }
                },
                on_import_json: move |payload: String| {
                    let mut reg = local_registry.peek().clone();
                    let (res, banner) =
                        handle_import_action(&mut reg, &payload, local_config.peek().clone());
                    studio_banner.set(Some(banner));
                    if let Ok((imported, next)) = res {
                        local_registry.set(reg);
                        if let Some(handler) = props.on_save_custom {
                            handler.call(imported);
                        }
                        emit_cfg(local_config, on_change, next);
                    }
                },
                on_delete_confirm: move |id: String| {
                    let mut reg = local_registry.peek().clone();
                    let (res, banner) =
                        handle_delete_action(&mut reg, &id, local_config.peek().clone());
                    studio_banner.set(Some(banner));
                    if let Ok(next) = res {
                        local_registry.set(reg);
                        if let Some(handler) = props.on_delete_custom {
                            handler.call(id);
                        }
                        emit_cfg(local_config, on_change, next);
                    }
                },
                on_update_custom: move |updated: ThemeDefinition| {
                    let mut reg = local_registry.peek().clone();
                    match reg.upsert_custom(updated.clone()) {
                        Ok(()) => {
                            local_registry.set(reg);
                            if let Some(handler) = &props.on_save_custom {
                                handler.call(updated);
                            }
                        }
                        Err(err) => studio_banner.set(Some(ItSettingsBanner::new(
                            ItAlertTone::Danger,
                            "Update failed",
                            err.to_string(),
                        ))),
                    }
                },
            }
        }
    }
}
