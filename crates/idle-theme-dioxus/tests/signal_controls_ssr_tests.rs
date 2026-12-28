//! Headless `dioxus-ssr` tests for `ItLevelMeter`, slider detent, `ItAvatar`, `ItChip`,
//! `ItBadge` audio states, `ItPopover` Escape hook, and `ItHotkeyInput`.

use dioxus::prelude::*;
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn level_meter_clamps_resolves_state_and_renders_meter_aria() {
    assert_eq!(normalize_unit_level(-0.5), 0.0);
    assert_eq!(normalize_unit_level(1.8), 1.0);
    assert_eq!(normalize_unit_level(f64::NAN), 0.0);
    assert_eq!(
        resolve_level_meter_state(0.0, None),
        ItLevelMeterState::Idle
    );
    assert_eq!(
        resolve_level_meter_state(0.15, Some(0.25)),
        ItLevelMeterState::Idle
    );
    assert_eq!(
        resolve_level_meter_state(0.5, Some(0.25)),
        ItLevelMeterState::Active
    );
    assert_eq!(
        resolve_level_meter_state(0.82, Some(0.25)),
        ItLevelMeterState::Warn
    );
    assert_eq!(
        resolve_level_meter_state(0.95, Some(0.25)),
        ItLevelMeterState::Hot
    );

    fn app() -> Element {
        rsx! {
            div {
                ItLevelMeter {
                    level: 0.62,
                    threshold: 0.25,
                    size: ItLevelMeterSize::Lg,
                    aria_label: "Mic input level",
                }
                ItLevelMeter {
                    level: 0.96,
                    size: ItLevelMeterSize::Sm,
                }
                ItLevelMeter {
                    level: 0.1,
                    state: ItLevelMeterState::Warn,
                }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("class=\"it-level-meter is-lg is-active\""));
    assert!(html.contains("style=\"--it-level-scale: 0.62; --it-level-threshold-pct: 25%;\""));
    assert!(html.contains("role=\"meter\""));
    assert!(html.contains("aria-label=\"Mic input level\""));
    assert!(html.contains("aria-valuemin=\"0\" aria-valuemax=\"100\" aria-valuenow=\"62\""));
    assert!(html.contains("class=\"it-level-meter-fill\""));
    assert!(html.contains("class=\"it-level-meter-threshold\""));
    assert!(html.contains("class=\"it-level-meter is-sm is-hot\""));
    assert!(html.contains("class=\"it-level-meter is-md is-warn\""));
    assert!(!html.contains("px"));
}

#[test]
fn slider_detent_preserves_legacy_markup_and_highlights_at_detent() {
    fn plain() -> Element {
        rsx! { ItSlider { min: 0.0, max: 100.0, value: 40.0 } }
    }
    let plain_html = render_ssr(plain);
    assert!(!plain_html.contains("it-slider-track-wrap"));
    assert!(!plain_html.contains("it-slider-detent"));

    fn detent_app() -> Element {
        rsx! {
            div {
                ItSlider { min: 0.0, max: 200.0, value: 100.0, detent_pct: 50.0, unit_label: "%" }
                ItSlider { min: 0.0, max: 200.0, value: 140.0, detent_pct: 50.0, unit_label: "%" }
            }
        }
    }
    let html = render_ssr(detent_app);
    assert_eq!(html.matches("it-slider-track-wrap").count(), 2);
    assert!(html.contains("class=\"it-slider-detent is-at-detent\""));
    assert!(html.contains("style=\"--it-slider-detent-pct: 50%;\""));
    assert!(html.contains("class=\"it-slider-detent\""));
    assert!(!html.contains("px"));
}

#[test]
fn avatar_chip_and_badge_audio_state_modifiers_render_cleanly() {
    fn app() -> Element {
        rsx! {
            div {
                ItAvatar { initials: "AB", size: ItAvatarSize::Lg, signal_active: true, aria_label: "Alice speaking" }
                ItAvatar { icon: IconId::MicOff, size: ItAvatarSize::Sm, muted: true }
                ItChip {
                    label: "Guest One",
                    avatar: rsx! { ItAvatar { initials: "G1", size: ItAvatarSize::Sm, deafened: true } },
                    trailing: rsx! { ItIcon { id: IconId::HeadphonesOff, size: IconSize::Xs } },
                    deafened: true,
                    interactive: true,
                    aria_label: "Guest One deafened",
                }
                ItChip {
                    label: "Host",
                    leading_icon: IconId::Mic,
                    signal_active: true,
                }
                ItBadge { tone: ItTone::Safe, signal_active: true, "Speaking" }
                ItBadge { tone: ItTone::Danger, deafened: true, "Deafened" }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("class=\"it-avatar is-lg is-signal-active\""));
    assert!(html.contains("role=\"img\" aria-label=\"Alice speaking\""));
    assert!(html.contains("class=\"it-avatar is-sm is-muted\""));
    assert!(html.contains("class=\"it-avatar is-sm is-deafened\""));
    assert!(html.contains("type=\"button\" class=\"it-chip is-interactive is-deafened\""));
    assert!(html.contains("class=\"it-chip-label\""));
    assert!(html.contains("class=\"it-chip-status\""));
    assert!(html.contains("class=\"it-chip is-signal-active\""));
    assert!(html.contains("class=\"it-badge is-safe is-signal-active\""));
    assert!(html.contains("class=\"it-signal-bars\""));
    assert!(html.contains("class=\"it-badge is-danger is-deafened\""));
    assert!(!html.contains(" title="));
}

#[test]
fn hotkey_input_formatting_and_states() {
    assert_eq!(
        format_dioxus_hotkey(
            &Key::Character("m".to_string()),
            Modifiers::CONTROL | Modifiers::SHIFT
        ),
        Some("Ctrl+Shift+M".to_string())
    );
    assert_eq!(
        format_dioxus_hotkey(&Key::Character(" ".to_string()), Modifiers::ALT),
        Some("Alt+Space".to_string())
    );
    assert_eq!(
        format_dioxus_hotkey(&Key::F9, Modifiers::empty()),
        Some("F9".to_string())
    );
    assert_eq!(format_dioxus_hotkey(&Key::Escape, Modifiers::CONTROL), None);
    assert_eq!(
        format_dioxus_hotkey(&Key::Control, Modifiers::CONTROL),
        None
    );

    fn app() -> Element {
        rsx! {
            div {
                ItHotkeyInput { aria_label: "Push to talk" }
                ItHotkeyInput { value: "Ctrl+Shift+M", aria_label: "Mute toggle", clear_aria_label: "Clear mute key" }
                ItHotkeyInput { value: "Ctrl++", aria_label: "Zoom in" }
                ItHotkeyInput { recording: true, aria_label: "Deafen toggle" }
                ItHotkeyInput { value: "F8", disabled: true, aria_label: "Disabled hotkey" }
            }
        }
    }

    let html = render_ssr(app);
    assert!(html.contains("it-hotkey-value is-placeholder"));
    assert!(html.contains("Not set"));
    assert!(html.contains("aria-label=\"Mute toggle: Ctrl+Shift+M\""));
    assert!(html.contains("class=\"it-hotkey-key\""));
    assert!(html.contains(">Ctrl</kbd>"));
    assert!(html.contains(">Shift</kbd>"));
    assert!(html.contains(">M</kbd>"));
    assert!(html.contains(">+</kbd>"));
    assert!(html.contains("aria-label=\"Clear mute key\""));
    assert!(html.contains("it-hotkey-clear"));
    assert!(html.contains("data-it-icon=\"close\""));
    assert!(html.contains("it-hotkey-input is-recording"));
    assert!(html.contains("aria-pressed=\"true\""));
    assert!(html.contains("Press a key..."));
    assert!(html.contains("it-hotkey-input is-disabled"));
    assert!(!html.contains(" title="));
}

#[test]
fn popover_accepts_on_close_callback() {
    fn app() -> Element {
        rsx! {
            ItPopover {
                open: true,
                aria_label: "Audio options",
                on_close: move |_| {},
                trigger: rsx! { ItButton { "Audio" } },
                span { "Controls" }
            }
        }
    }
    let html = render_ssr(app);
    assert!(html.contains("class=\"it-popover\""));
    assert!(html.contains("aria-label=\"Audio options\""));
}
