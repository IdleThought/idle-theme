//! View 6 (`Settings Panel Preview`): 4-app profile simulator hosting `ItAppearanceSettingsPanel`.

use dioxus::prelude::*;
use idle_theme_core::{ThemeConfig, ThemeDefinition, ThemeKind, resolve_theme, round2};
use idle_theme_dioxus::{
    ItAlertTone, ItAppearanceSettingsPanel, ItBadge, ItBanner, ItButton, ItButtonSize,
    ItButtonVariant, ItCard, ItDualProfileState, ItKeyValueStrip, ItPanel, ItProfileAccentChange,
    ItProfileKind, ItProfileThemeSelection, ItSegmented, ItSegmentedOption, ItSwitch, ItTone,
    wcag_headline_badge,
};
use idle_theme_icons::IconId;

use crate::state::{AppProfileId, DualProfileRecord, StudioState};
use crate::views::settings_preview_meta::{
    SandboxSignals, SettingsPreviewInit, SettingsSyncMode, apply_profile_swap,
    apply_profile_switch, handle_cfg_change, handle_delete_custom, handle_save_custom,
    profile_key_values, profile_notes, profile_tagline, store_dual_record,
};

/// Default route component for View 6 (`Settings Panel Preview`).
#[component]
pub fn SettingsPreviewView(state: Signal<StudioState>) -> Element {
    rsx! { SettingsPreviewPanel { state, init: SettingsPreviewInit::default() } }
}

/// Interactive 4-app simulator hosting the real drop-in `ItAppearanceSettingsPanel`.
#[component]
pub fn SettingsPreviewPanel(state: Signal<StudioState>, init: SettingsPreviewInit) -> Element {
    let sync_mode = use_signal(|| init.sync_mode);
    let sb = SandboxSignals {
        profile: use_signal(|| init.profile.unwrap_or_else(|| state.peek().simulated_app)),
        config: use_signal(|| {
            init.profile
                .map(|p| ThemeConfig::default_for(p.defaults()))
                .unwrap_or_else(|| state.peek().config.clone())
        }),
        registry: use_signal(|| state.peek().registry.clone()),
        dual: use_signal(|| state.peek().dual_profile.clone()),
        os_dark: use_signal(|| {
            init.os_prefers_dark
                .unwrap_or_else(|| state.peek().os_prefers_dark_sim)
        }),
    };

    let mode = *sync_mode.read();
    let is_synced = mode == SettingsSyncMode::SyncShell;
    let snap = state.read().clone();
    let active_profile = if is_synced {
        snap.simulated_app
    } else {
        *sb.profile.read()
    };
    let active_config = if is_synced {
        snap.config.clone()
    } else {
        sb.config.read().clone()
    };
    let active_registry = if is_synced {
        snap.registry.clone()
    } else {
        sb.registry.read().clone()
    };
    let active_dual = if is_synced {
        snap.dual_profile.clone()
    } else {
        sb.dual.read().clone()
    };
    let active_os_dark = if is_synced {
        snap.os_prefers_dark_sim
    } else {
        *sb.os_dark.read()
    };
    let resolved = resolve_theme(
        &active_config,
        &active_registry,
        active_profile.defaults(),
        active_os_dark,
    );
    let min_ratio = resolved.wcag_report().min_ratio();
    let (wcag_tone, wcag_icon, wcag_grade) = wcag_headline_badge(min_ratio);

    rsx! {
        div { class: "studio-view-stack",
            ItPanel {
                heading: "Settings Panel Preview".to_string(),
                description: "Live host simulator running the real drop-in ItAppearanceSettingsPanel across all 4 consuming app profiles.".to_string(),
                actions: rsx! {
                    ItBadge { tone: ItTone::Accent, "{active_profile.as_str()}" }
                    ItBadge { tone: if is_synced { ItTone::Safe } else { ItTone::Info }, "{mode.label()}" }
                    ItBadge { tone: wcag_tone, leading_icon: wcag_icon,
                        span { class: "it-num", "{wcag_grade} {round2(min_ratio):.2}:1" }
                    }
                    if snap.inspect_spacing {
                        span { class: "studio-inspect-chip", "data-it-inspect=\"spacing\"" }
                    }
                },
                SimulatorHeaderCard {
                    state,
                    sync_mode,
                    sb,
                    active_profile,
                    active_config: active_config.clone(),
                    active_os_dark,
                    is_synced,
                }
            }
            LiveSettingsHost {
                state,
                sync_mode,
                sb,
                active_profile,
                active_config,
                active_dual,
                active_os_dark,
                supports_dual: active_profile.defaults().supports_dual_profile,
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
    active_profile: AppProfileId,
    active_config: ThemeConfig,
    active_os_dark: bool,
    is_synced: bool,
) -> Element {
    let mode = *sync_mode.read();
    let app_opts: Vec<ItSegmentedOption> = AppProfileId::ALL
        .into_iter()
        .map(|p| seg(p.as_str(), p.as_str()))
        .collect();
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
    let kv_items = profile_key_values(active_profile, &active_config);
    let notes = profile_notes(active_profile);

    rsx! {
        ItCard {
            div { class: "studio-sim-header",
                div { class: "studio-sim-controls",
                    ItSegmented {
                        options: app_opts,
                        value: active_profile.as_str().to_string(),
                        aria_label: "Simulated app profile".to_string(),
                        on_change: move |val: String| {
                            let next = parse_profile_id(&val);
                            let next_cfg = ThemeConfig::default_for(next.defaults());
                            if *sync_mode.peek() == SettingsSyncMode::SyncShell {
                                let mut w = state.write();
                                w.simulated_app = next;
                                w.config = next_cfg;
                                w.dual_profile = DualProfileRecord::default();
                                w.persist_now();
                                w.push_toast(
                                    ItAlertTone::Info,
                                    format!("Simulating {}", next.as_str()),
                                    Some("Applied locked AppThemeDefaults.".to_string()),
                                );
                            } else {
                                sb.profile.set(next);
                                sb.config.set(next_cfg);
                                sb.dual.set(DualProfileRecord::default());
                                state.write().push_toast(
                                    ItAlertTone::Info,
                                    format!("Sandbox profile: {}", next.as_str()),
                                    Some("Studio shell remains unchanged.".to_string()),
                                );
                            }
                        },
                    }
                    ItSegmented {
                        options: mode_opts,
                        value: mode.as_str().to_string(),
                        aria_label: "Settings panel sync mode".to_string(),
                        on_change: move |val: String| {
                            let next_mode = SettingsSyncMode::from_str_id(&val);
                            if next_mode == SettingsSyncMode::IsolatedSandbox
                                && *sync_mode.peek() != SettingsSyncMode::IsolatedSandbox
                            {
                                let cur = state.peek().clone();
                                sb.profile.set(cur.simulated_app);
                                sb.config.set(cur.config);
                                sb.registry.set(cur.registry);
                                sb.dual.set(cur.dual_profile);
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
                }
                div { class: "studio-sim-controls",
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
                            let reset_cfg = ThemeConfig::default_for(active_profile.defaults());
                            reset_active_profile(state, sync_mode, sb, active_profile, reset_cfg, "Simulated profile reset");
                        },
                        "Reset Simulated Profile"
                    }
                }
                if !is_synced {
                    ItBanner {
                        tone: ItAlertTone::Info,
                        heading: "Isolated Sandbox active".to_string(),
                        "Edits below stay inside this simulator and do not modify the Studio shell theme, density, or persisted state."
                    }
                }
                p { class: "it-panel-desc", "{profile_tagline(active_profile)}" }
                ItKeyValueStrip { items: kv_items }
                ul { class: "studio-rule-list",
                    for note in notes {
                        li { key: "{note}", "{note}" }
                    }
                }
            }
        }
    }
}

#[component]
fn LiveSettingsHost(
    mut state: Signal<StudioState>,
    sync_mode: Signal<SettingsSyncMode>,
    mut sb: SandboxSignals,
    active_profile: AppProfileId,
    active_config: ThemeConfig,
    active_dual: DualProfileRecord,
    active_os_dark: bool,
    supports_dual: bool,
    active_kind: ThemeKind,
) -> Element {
    let active_registry = if *sync_mode.read() == SettingsSyncMode::SyncShell {
        state.read().registry.clone()
    } else {
        sb.registry.read().clone()
    };
    let dual_prop = supports_dual.then(|| active_dual.to_dual_profile_state());
    rsx! {
        ItAppearanceSettingsPanel {
            config: active_config,
            registry: active_registry,
            defaults: active_profile.defaults(),
            os_prefers_dark: active_os_dark,
            series_namespace: active_profile.series_namespace(),
            theme_label_overrides: active_profile.theme_label_overrides(),
            dual_profile: dual_prop,
            on_change: move |next: ThemeConfig| {
                let synced = *sync_mode.peek() == SettingsSyncMode::SyncShell;
                handle_cfg_change(state, synced, sb, next, supports_dual, active_kind);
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
                reset_active_profile(state, sync_mode, sb, active_profile, reset_cfg, "Reset to app defaults");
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

fn reset_active_profile(
    mut state: Signal<StudioState>,
    sync_mode: Signal<SettingsSyncMode>,
    mut sb: SandboxSignals,
    active_profile: AppProfileId,
    reset_cfg: ThemeConfig,
    heading: &str,
) {
    let msg = format!("Restored {} defaults.", active_profile.as_str());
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

fn parse_profile_id(value: &str) -> AppProfileId {
    AppProfileId::ALL
        .into_iter()
        .find(|p| p.as_str() == value)
        .unwrap_or_default()
}
