//! View 6 (`Settings Panel Preview`): generic workbench host for `ItAppearanceSettingsPanel`.

use std::collections::BTreeMap;

use dioxus::prelude::*;
use idle_theme_core::{
    ThemeConfig, ThemeDefinition, ThemeKind, ThemeRegistry, resolve_theme, round2,
};
use idle_theme_dioxus::{
    ItAlertTone, ItAppearanceSettingsPanel, ItBadge, ItBanner, ItButton, ItButtonSize,
    ItButtonVariant, ItCard, ItCardVariant, ItDualProfileState, ItKeyValueStrip,
    ItProfileAccentChange, ItProfileKind, ItProfileThemeSelection, ItSegmented, ItSegmentedOption,
    ItSwitch, ItTone, wcag_headline_badge,
};
use idle_theme_icons::IconId;

use crate::state::{DualProfileRecord, SeriesLabelPreset, StudioState, host_defaults_for};
use crate::views::settings_preview_meta::{
    SandboxSignals, SettingsPreviewInit, SettingsSyncMode, apply_profile_swap,
    apply_profile_switch, handle_cfg_change, handle_delete_custom, handle_save_custom,
    host_capability_key_values, store_dual_record,
};

/// Default route component for View 6 (`Settings Panel Preview`).
#[component]
pub fn SettingsPreviewView(state: Signal<StudioState>) -> Element {
    rsx! { SettingsPreviewPanel { state, init: SettingsPreviewInit::default() } }
}

/// Interactive generic host preview running the real drop-in `ItAppearanceSettingsPanel`.
#[component]
pub fn SettingsPreviewPanel(state: Signal<StudioState>, init: SettingsPreviewInit) -> Element {
    let sync_mode = use_signal(|| init.sync_mode);
    let sb = SandboxSignals {
        dual_enabled: use_signal(|| {
            init.dual_profile_enabled
                .unwrap_or_else(|| state.peek().dual_profile_enabled)
        }),
        series_labels: use_signal(|| {
            init.series_labels
                .unwrap_or_else(|| state.peek().series_labels)
        }),
        config: use_signal(|| state.peek().config.clone()),
        registry: use_signal(|| state.peek().registry.clone()),
        dual: use_signal(|| state.peek().dual_profile.clone()),
        os_dark: use_signal(|| {
            init.os_prefers_dark
                .unwrap_or_else(|| state.peek().os_prefers_dark_sim)
        }),
    };

    let mode = *sync_mode.read();
    let is_synced = mode == SettingsSyncMode::SyncShell;
    let inspect_spacing = *use_memo(move || state.read().inspect_spacing).read();
    let (
        active_dual_enabled,
        active_series,
        active_config,
        active_registry,
        active_dual,
        active_os_dark,
    ) = if is_synced {
        let st = state.read();
        (
            st.dual_profile_enabled,
            st.series_labels,
            st.config.clone(),
            st.registry.clone(),
            st.dual_profile.clone(),
            st.os_prefers_dark_sim,
        )
    } else {
        (
            *sb.dual_enabled.read(),
            *sb.series_labels.read(),
            sb.config.read().clone(),
            sb.registry.read().clone(),
            sb.dual.read().clone(),
            *sb.os_dark.read(),
        )
    };
    let active_defaults = host_defaults_for(active_dual_enabled);
    let resolved = resolve_theme(
        &active_config,
        &active_registry,
        active_defaults,
        active_os_dark,
    );
    let min_ratio = resolved.wcag_report().min_ratio();
    let (wcag_tone, wcag_icon, wcag_grade) = wcag_headline_badge(min_ratio);

    rsx! {
        div { class: "studio-view-stack",
            ItCard {
                variant: ItCardVariant::Plain,
                heading: "Settings Panel Preview".to_string(),
                subtitle: "Live generic workbench preview of the drop-in ItAppearanceSettingsPanel with configurable host capability toggles.".to_string(),
                actions: rsx! {
                    ItBadge { tone: ItTone::Accent,
                        if active_dual_enabled { "Dual Profiles" } else { "Single Profile" }
                    }
                    ItBadge { tone: if is_synced { ItTone::Safe } else { ItTone::Info }, "{mode.label()}" }
                    ItBadge { tone: wcag_tone, leading_icon: wcag_icon,
                        span { class: "it-num", "{wcag_grade} {round2(min_ratio):.2}:1" }
                    }
                    if inspect_spacing {
                        span { class: "studio-inspect-chip", "data-it-inspect=\"spacing\"" }
                    }
                },
                SimulatorHeaderCard {
                    state,
                    sync_mode,
                    sb,
                    active_dual_enabled,
                    active_series,
                    active_config: active_config.clone(),
                    active_os_dark,
                    is_synced,
                }
            }
            LiveSettingsHost {
                state,
                sync_mode,
                sb,
                active_dual_enabled,
                active_series,
                active_config,
                active_registry: RegProp(active_registry),
                active_dual,
                active_os_dark,
                active_kind: resolved.kind,
            }
        }
    }
}

#[component]
fn SimulatorHeaderCard(
    mut state: Signal<StudioState>,
    mut sync_mode: Signal<SettingsSyncMode>,
    mut sb: SandboxSignals,
    active_dual_enabled: bool,
    active_series: SeriesLabelPreset,
    active_config: ThemeConfig,
    active_os_dark: bool,
    is_synced: bool,
) -> Element {
    let mode = *sync_mode.read();
    let mode_opts = vec![
        seg(
            SettingsSyncMode::SyncShell.as_str(),
            SettingsSyncMode::SyncShell.label(),
        ),
        seg(
            SettingsSyncMode::IsolatedSandbox.as_str(),
            SettingsSyncMode::IsolatedSandbox.label(),
        ),
    ];
    let series_opts: Vec<ItSegmentedOption> = SeriesLabelPreset::ALL
        .into_iter()
        .map(|preset| seg(preset.as_str(), preset.label()))
        .collect();
    let kv_items = host_capability_key_values(active_dual_enabled, active_series, &active_config);

    rsx! {
        ItCard {
            div { class: "studio-sim-header",
                div { class: "studio-sim-controls",
                    ItSegmented {
                        options: mode_opts,
                        value: mode.as_str().to_string(),
                        aria_label: "Settings panel sync mode".to_string(),
                        on_change: move |val: String| {
                            let next_mode = SettingsSyncMode::from_str_id(&val);
                            if next_mode == SettingsSyncMode::IsolatedSandbox
                                && *sync_mode.peek() != SettingsSyncMode::IsolatedSandbox
                            {
                                let cur = state.peek();
                                sb.dual_enabled.set(cur.dual_profile_enabled);
                                sb.series_labels.set(cur.series_labels);
                                sb.config.set(cur.config.clone());
                                sb.registry.set(cur.registry.clone());
                                sb.dual.set(cur.dual_profile.clone());
                                sb.os_dark.set(cur.os_prefers_dark_sim);
                            }
                            sync_mode.set(next_mode);
                            let body = if next_mode == SettingsSyncMode::SyncShell {
                                "Settings edits now drive the whole Studio window."
                            } else {
                                "Settings edits are isolated inside View 6."
                            };
                            state.write().push_toast(
                                ItAlertTone::Info,
                                next_mode.label().to_string(),
                                Some(body.to_string()),
                            );
                        },
                    }
                    ItSegmented {
                        options: series_opts,
                        value: active_series.as_str().to_string(),
                        aria_label: "Chart series labels".to_string(),
                        on_change: move |val: String| {
                            let next = SeriesLabelPreset::from_str_id(&val);
                            if *sync_mode.peek() == SettingsSyncMode::SyncShell {
                                let mut w = state.write();
                                w.series_labels = next;
                                w.persist_now();
                            } else {
                                sb.series_labels.set(next);
                            }
                        },
                    }
                }
                div { class: "studio-sim-controls",
                    ItSwitch {
                        checked: active_dual_enabled,
                        label: "Enable Dual Profiles".to_string(),
                        description: "Toggles optional secondary profile theme pairing inside the settings panel".to_string(),
                        on_toggle: move |val: bool| {
                            if *sync_mode.peek() == SettingsSyncMode::SyncShell {
                                let mut w = state.write();
                                w.dual_profile_enabled = val;
                                w.persist_now();
                            } else {
                                sb.dual_enabled.set(val);
                            }
                        },
                    }
                    ItSwitch {
                        checked: active_os_dark,
                        label: "Simulate OS Dark Mode".to_string(),
                        description: "Drives Follow Windows resolution".to_string(),
                        on_toggle: move |val: bool| {
                            if *sync_mode.peek() == SettingsSyncMode::SyncShell {
                                let mut w = state.write();
                                w.os_prefers_dark_sim = val;
                                w.persist_now();
                            } else {
                                sb.os_dark.set(val);
                            }
                        },
                    }
                    ItButton {
                        variant: ItButtonVariant::Default,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::Refresh,
                        onclick: move |_| {
                            let reset_cfg = ThemeConfig::default_for(host_defaults_for(active_dual_enabled));
                            reset_preview_settings(state, sync_mode, sb, reset_cfg, "Preview settings reset");
                        },
                        "Reset Preview Settings"
                    }
                }
                if !is_synced {
                    ItBanner {
                        tone: ItAlertTone::Info,
                        heading: "Isolated Sandbox active".to_string(),
                        "Edits below stay inside this simulator and do not modify the Studio shell theme, density, or persisted state."
                    }
                }
                p { class: "it-panel-desc",
                    "All consuming applications share this identical ItAppearanceSettingsPanel and adjust theme, accent, density, glass, glow, corners, and chart tweaks via ThemeConfig."
                }
                ItKeyValueStrip { items: kv_items }
            }
        }
    }
}

#[derive(Clone)]
struct RegProp(ThemeRegistry);

impl PartialEq for RegProp {
    fn eq(&self, other: &Self) -> bool {
        self.0.custom_themes() == other.0.custom_themes()
    }
}

#[component]
fn LiveSettingsHost(
    mut state: Signal<StudioState>,
    sync_mode: Signal<SettingsSyncMode>,
    mut sb: SandboxSignals,
    active_dual_enabled: bool,
    active_series: SeriesLabelPreset,
    active_config: ThemeConfig,
    active_registry: RegProp,
    active_dual: DualProfileRecord,
    active_os_dark: bool,
    active_kind: ThemeKind,
) -> Element {
    let dual_prop = active_dual_enabled.then(|| active_dual.to_dual_profile_state());
    rsx! {
        ItAppearanceSettingsPanel {
            config: active_config,
            registry: active_registry.0,
            defaults: host_defaults_for(active_dual_enabled),
            os_prefers_dark: active_os_dark,
            series_namespace: active_series.to_series_namespace(),
            theme_label_overrides: BTreeMap::new(),
            dual_profile: dual_prop,
            on_change: move |next: ThemeConfig| {
                let synced = *sync_mode.peek() == SettingsSyncMode::SyncShell;
                handle_cfg_change(state, synced, sb, next, active_dual_enabled, active_kind);
            },
            on_save_custom: move |def: ThemeDefinition| {
                let synced = *sync_mode.peek() == SettingsSyncMode::SyncShell;
                handle_save_custom(state, synced, sb, def);
            },
            on_delete_custom: move |id: String| {
                let synced = *sync_mode.peek() == SettingsSyncMode::SyncShell;
                handle_delete_custom(state, synced, sb, id);
            },
            on_reset_defaults: move |reset_cfg: ThemeConfig| {
                reset_preview_settings(state, sync_mode, sb, reset_cfg, "Reset to default settings");
            },
            on_select_profile: move |profile: ItProfileKind| {
                let synced = *sync_mode.peek() == SettingsSyncMode::SyncShell;
                let msg = format!("{} profile: {}", if synced { "Switched to" } else { "Sandbox" }, profile.label());
                if synced {
                    let mut w = state.write();
                    let (mut cfg, mut dp) = (w.config.clone(), w.dual_profile.clone());
                    apply_profile_switch(&mut cfg, &mut dp, profile, active_kind);
                    (w.config, w.dual_profile) = (cfg, dp);
                    w.persist_now();
                    w.push_toast(ItAlertTone::Info, msg, None);
                } else {
                    let (mut cfg, mut dp) = (sb.config.peek().clone(), sb.dual.peek().clone());
                    apply_profile_switch(&mut cfg, &mut dp, profile, active_kind);
                    sb.config.set(cfg);
                    sb.dual.set(dp);
                    state.write().push_toast(ItAlertTone::Info, msg, None);
                }
            },
            on_swap_profiles: move |swapped: ItDualProfileState| {
                let synced = *sync_mode.peek() == SettingsSyncMode::SyncShell;
                let title = if synced { "Swapped dual profiles" } else { "Swapped sandbox profiles" };
                let body = Some("Standard and KIT (31d) themes exchanged.".to_string());
                if synced {
                    let mut w = state.write();
                    let (mut cfg, mut dp) = (w.config.clone(), w.dual_profile.clone());
                    apply_profile_swap(&mut cfg, &mut dp, swapped, active_kind);
                    (w.config, w.dual_profile) = (cfg, dp);
                    w.persist_now();
                    w.push_toast(ItAlertTone::Safe, title, body);
                } else {
                    let (mut cfg, mut dp) = (sb.config.peek().clone(), sb.dual.peek().clone());
                    apply_profile_swap(&mut cfg, &mut dp, swapped, active_kind);
                    sb.config.set(cfg);
                    sb.dual.set(dp);
                    state.write().push_toast(ItAlertTone::Safe, title, body);
                }
            },
            on_select_theme_for_profile: move |sel: ItProfileThemeSelection| {
                let synced = *sync_mode.peek() == SettingsSyncMode::SyncShell;
                store_dual_record(state, synced, sb, sel.dual_profile);
            },
            on_change_profile_accent: move |chg: ItProfileAccentChange| {
                let synced = *sync_mode.peek() == SettingsSyncMode::SyncShell;
                store_dual_record(state, synced, sb, chg.dual_profile);
            },
        }
    }
}

fn reset_preview_settings(
    mut state: Signal<StudioState>,
    sync_mode: Signal<SettingsSyncMode>,
    mut sb: SandboxSignals,
    reset_cfg: ThemeConfig,
    heading: &str,
) {
    let msg = "Restored generic default appearance settings.".to_string();
    if *sync_mode.peek() == SettingsSyncMode::SyncShell {
        let mut w = state.write();
        w.config = reset_cfg;
        w.dual_profile = DualProfileRecord::default();
        w.persist_now();
        w.push_toast(ItAlertTone::Safe, heading, Some(msg));
    } else {
        sb.config.set(reset_cfg);
        sb.dual.set(DualProfileRecord::default());
        state
            .write()
            .push_toast(ItAlertTone::Safe, heading, Some(msg));
    }
}

fn seg(value: &str, label: &str) -> ItSegmentedOption {
    ItSegmentedOption {
        value: value.to_string(),
        label: label.to_string(),
        icon: None,
        disabled: false,
    }
}
