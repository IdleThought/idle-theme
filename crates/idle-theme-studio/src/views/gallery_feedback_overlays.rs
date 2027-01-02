//! View 3 Category E companion card: right-click `ItContextMenu` and all composable menu rows.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItAvatar, ItAvatarSize, ItBadge, ItButton, ItButtonSize, ItButtonVariant, ItCard, ItChip,
    ItContextMenu, ItContextMenuControlRow, ItContextMenuDivider, ItContextMenuItem,
    ItContextMenuSection, ItContextMenuSliderRow, ItIcon, ItSliderRange, ItSwitch, ItTone,
};
use idle_theme_icons::{IconId, IconSize};

use crate::views::gallery::GalleryControls;

/// Interactive context-menu showcase demonstrating section, control row, slider row, divider, and items.
#[component]
pub fn ContextMenuShowcaseCard(
    controls: GalleryControls,
    #[props(default)] init_context_menu_open: bool,
) -> Element {
    let mut menu_open = use_signal(|| init_context_menu_open);
    let mut user_vol = use_signal(|| 100.0_f64);
    let mut local_muted = use_signal(|| false);
    let mut suppress_noise = use_signal(|| true);

    rsx! {
        ItCard { heading: "ItContextMenu (Section, Control Row, Slider Row & Items)".to_string(),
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
                ItContextMenuControlRow {
                    label: "Noise Suppression".to_string(),
                    ItSwitch {
                        checked: *suppress_noise.read(),
                        label: "Active".to_string(),
                        disabled: controls.disabled,
                        on_toggle: move |v| suppress_noise.set(v),
                    }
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
