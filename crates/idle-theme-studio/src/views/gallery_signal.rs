//! View 3 specimens for audio, signal, participant state, detent slider, and hotkey input.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItAvatar, ItAvatarSize, ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItCard, ItChip,
    ItContextMenu, ItContextMenuDivider, ItContextMenuItem, ItContextMenuSection,
    ItContextMenuSliderRow, ItHotkeyInput, ItIcon, ItLevelMeter, ItLevelMeterSize,
    ItLevelMeterState, ItSlider, ItSliderRange, ItTone,
};
use idle_theme_icons::{IconId, IconSize};

use crate::views::gallery::GalleryControls;

/// Interactive showcase for reusable voice, audio, call icon, and context-menu primitives.
#[component]
pub fn SignalAudioCard(
    controls: GalleryControls,
    #[props(default)] init_context_menu_open: bool,
) -> Element {
    let mut gain_pct = use_signal(|| 100.0_f64);
    let mut meter_level = use_signal(|| 0.62_f64);
    let mut mute_key = use_signal(|| Some("Ctrl+Shift+M".to_string()));
    let mut ptt_key = use_signal(|| None::<String>);
    let mut menu_open = use_signal(|| init_context_menu_open);
    let mut user_vol = use_signal(|| 100.0_f64);
    let mut local_muted = use_signal(|| false);
    let mut speaker_active = use_signal(|| true);

    let audio_icons = [
        (IconId::Mic, "mic"),
        (IconId::MicOff, "mic-off"),
        (IconId::Headphones, "headphones"),
        (IconId::HeadphonesOff, "headphones-off"),
        (IconId::Volume, "volume"),
        (IconId::VolumeMute, "volume-mute"),
        (IconId::VolumeLow, "volume-low"),
        (IconId::Phone, "phone"),
        (IconId::PhoneCall, "phone-call"),
        (IconId::PhoneOff, "phone-off"),
        (IconId::PhoneIncoming, "phone-incoming"),
        (IconId::PhoneMissed, "phone-missed"),
        (IconId::UserPlus, "user-plus"),
    ];

    rsx! {
        ItCard { heading: "Audio, Signal & Hotkey Primitives".to_string(),
            div { class: "studio-stack-md",
                div { class: "studio-stack-sm",
                    ItLevelMeter {
                        level: *meter_level.read(),
                        threshold: 0.25,
                        size: ItLevelMeterSize::Lg,
                        aria_label: "Live signal level".to_string(),
                    }
                    div { class: "studio-gallery-row",
                        ItLevelMeter {
                            level: 0.14,
                            threshold: 0.25,
                            state: ItLevelMeterState::Idle,
                            size: ItLevelMeterSize::Sm,
                            aria_label: "Idle signal level".to_string(),
                        }
                        ItLevelMeter {
                            level: 0.56,
                            threshold: 0.25,
                            state: ItLevelMeterState::Active,
                            size: ItLevelMeterSize::Md,
                            aria_label: "Active signal level".to_string(),
                        }
                        ItLevelMeter {
                            level: 0.84,
                            threshold: 0.25,
                            state: ItLevelMeterState::Warn,
                            size: ItLevelMeterSize::Md,
                            aria_label: "Warning signal level".to_string(),
                        }
                        ItLevelMeter {
                            level: 0.96,
                            threshold: 0.25,
                            state: ItLevelMeterState::Hot,
                            size: ItLevelMeterSize::Md,
                            aria_label: "Hot signal level".to_string(),
                        }
                    }
                    ItSlider {
                        min: 0.0,
                        max: 1.0,
                        step: 0.02,
                        value: *meter_level.read(),
                        aria_label: "Adjust live signal level".to_string(),
                        disabled: controls.disabled,
                        oninput: move |evt: FormEvent| {
                            if let Ok(parsed) = evt.value().parse::<f64>() {
                                meter_level.set(parsed);
                            }
                        },
                    }
                    ItSlider {
                        min: 0.0,
                        max: 200.0,
                        step: 5.0,
                        value: *gain_pct.read(),
                        detent_pct: 50.0,
                        unit_label: "%".to_string(),
                        aria_label: "Output gain with unity detent".to_string(),
                        disabled: controls.disabled,
                        oninput: move |evt: FormEvent| {
                            if let Ok(parsed) = evt.value().parse::<f64>() {
                                gain_pct.set(parsed);
                            }
                        },
                    }
                }
                div { class: "studio-gallery-row",
                    ItAvatar { initials: "A1".to_string(), size: ItAvatarSize::Lg, signal_active: true, aria_label: "Speaking avatar".to_string() }
                    ItAvatar { initials: "M2".to_string(), size: ItAvatarSize::Md, muted: true, aria_label: "Muted avatar".to_string() }
                    ItAvatar { icon: IconId::HeadphonesOff, size: ItAvatarSize::Sm, deafened: true, aria_label: "Deafened avatar".to_string() }
                    ItChip {
                        label: "Speaker One".to_string(),
                        avatar: rsx! { ItAvatar { initials: "S1".to_string(), size: ItAvatarSize::Sm } },
                        trailing: rsx! { ItIcon { id: IconId::Mic, size: IconSize::Xs } },
                        signal_active: *speaker_active.read(),
                        interactive: true,
                        disabled: controls.disabled,
                        onclick: move |_| {
                            let next = !*speaker_active.read();
                            speaker_active.set(next);
                        },
                    }
                    ItChip {
                        label: "Quiet Peer".to_string(),
                        avatar: rsx! { ItAvatar { initials: "Q2".to_string(), size: ItAvatarSize::Sm } },
                        trailing: rsx! { ItIcon { id: IconId::Mic, size: IconSize::Xs } },
                        disabled: controls.disabled,
                    }
                    ItChip {
                        label: "Muted Peer".to_string(),
                        leading_icon: IconId::MicOff,
                        muted: true,
                        disabled: controls.disabled,
                    }
                    ItChip {
                        label: "Deafened Peer".to_string(),
                        leading_icon: IconId::HeadphonesOff,
                        deafened: true,
                        disabled: controls.disabled,
                    }
                    ItBadge { tone: ItTone::Safe, signal_active: true, "Live Signal" }
                    ItBadge { tone: ItTone::Danger, deafened: true, "Deafened" }
                }
                div { class: "studio-gallery-row",
                    ItHotkeyInput {
                        value: mute_key.read().clone(),
                        size: controls.btn_size,
                        aria_label: "Mute shortcut".to_string(),
                        clear_aria_label: "Clear mute shortcut".to_string(),
                        disabled: controls.disabled,
                        on_change: move |next| mute_key.set(next),
                    }
                    ItHotkeyInput {
                        value: ptt_key.read().clone(),
                        size: controls.btn_size,
                        aria_label: "Push-to-talk shortcut".to_string(),
                        clear_aria_label: "Clear push-to-talk shortcut".to_string(),
                        disabled: controls.disabled,
                        on_change: move |next| ptt_key.set(next),
                    }
                }
                div { class: "studio-gallery-row",
                    for (icon_id, slug) in audio_icons {
                        ItBadge {
                            key: "{slug}",
                            tone: ItTone::Neutral,
                            leading_icon: icon_id,
                            "{slug}"
                        }
                    }
                }
                div { class: "studio-gallery-row",
                    div {
                        oncontextmenu: move |evt| {
                            evt.prevent_default();
                            menu_open.set(true);
                        },
                        ItChip {
                            label: "Right-click Speaker One".to_string(),
                            avatar: rsx! { ItAvatar { initials: "S1".to_string(), size: ItAvatarSize::Sm } },
                            trailing: rsx! { ItIcon { id: IconId::PhoneCall, size: IconSize::Xs } },
                            signal_active: true,
                            muted: *local_muted.read(),
                            interactive: true,
                            disabled: controls.disabled,
                        }
                    }
                    ItButton {
                        variant: ItButtonVariant::Default,
                        size: ItButtonSize::Sm,
                        leading_icon: IconId::Volume,
                        disabled: controls.disabled,
                        onclick: move |_| menu_open.set(true),
                        "Open User Menu"
                    }
                    ItBadge { tone: ItTone::Neutral, numeric: true,
                        {format!("{:.0}%", *user_vol.read())}
                    }
                    if *local_muted.read() {
                        ItBadge { tone: ItTone::Warn, leading_icon: IconId::VolumeMute, "Muted" }
                    }
                }
                ItContextMenu {
                    open: *menu_open.read(),
                    anchor_x_pct: 48.0,
                    anchor_y_pct: 52.0,
                    aria_label: "Speaker One voice actions".to_string(),
                    on_close: move |_| menu_open.set(false),
                    ItContextMenuSection {
                        title: "Speaker One".to_string(),
                        subtitle: "In Voice - Active".to_string(),
                    }
                    ItContextMenuSliderRow {
                        label: "User Volume".to_string(),
                        value: *user_vol.read(),
                        range: ItSliderRange::percent_200(),
                        readout: format!("{:.0}%", *user_vol.read()),
                        disabled: controls.disabled,
                        oninput: move |evt: FormEvent| {
                            if let Ok(parsed) = evt.value().parse::<f64>() {
                                user_vol.set(parsed);
                            }
                        },
                    }
                    ItContextMenuDivider {}
                    ItContextMenuItem {
                        label: "Local Mute".to_string(),
                        icon: IconId::VolumeMute,
                        checked: Some(*local_muted.read()),
                        disabled: controls.disabled,
                        onclick: move |_| {
                            let next = !*local_muted.read();
                            local_muted.set(next);
                        },
                    }
                    ItContextMenuItem {
                        label: "Invite to Call".to_string(),
                        icon: IconId::UserPlus,
                        disabled: controls.disabled,
                        onclick: move |_| menu_open.set(false),
                    }
                    ItContextMenuDivider {}
                    ItContextMenuItem {
                        label: "Disconnect Call".to_string(),
                        icon: IconId::PhoneOff,
                        tone: ItTone::Danger,
                        disabled: controls.disabled,
                        onclick: move |_| menu_open.set(false),
                    }
                }
            }
        }
    }
}
