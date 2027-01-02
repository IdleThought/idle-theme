//! Headless SSR & state-machine tests enforcing Google M3, WCAG 2.2, APG, and Apple HIG invariants.

use dioxus::prelude::*;
use idle_theme_core::{HexColor, ThemeKind};
use idle_theme_dioxus::*;

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn skip_link_and_main_landmark_render_in_app_shell() {
    fn app() -> Element {
        rsx! {
            ItAppShell {
                topbar: rsx! { ItTopBar { "Top" } },
                p { "Body" }
            }
        }
    }
    let html = render_ssr(app);
    assert!(html.contains("class=\"it-skip-link\""));
    assert!(html.contains("href=\"#it-main-content\""));
    assert!(html.contains("id=\"it-main-content\""));
    assert!(html.contains("tabindex=\"-1\""));
}

#[test]
fn confirm_modal_drawer_and_focus_sentinels_emit_apg_semantics() {
    fn app() -> Element {
        rsx! {
            ItConfirmModal {
                open: true,
                title: "Delete workspace",
                variant: ItButtonVariant::Danger,
                on_cancel: move |_| {},
                on_confirm: move |_| {},
                "This cannot be undone."
            }
            ItDrawer {
                open: true,
                heading: "Inspector",
                mode: ItDrawerMode::Overlay,
                on_close: move |_| {},
                p { "Details" }
            }
        }
    }
    let html = render_ssr(app);
    assert!(html.contains("role=\"alertdialog\""));
    assert!(html.contains("aria-modal=\"true\""));
    assert!(html.contains("aria-describedby=\"it-confirm-modal-heading-"));
    assert!(html.contains("class=\"it-drawer-backdrop\" aria-hidden=\"true\""));
    assert!(html.contains("aria-labelledby=\"it-drawer-heading-"));
    assert!(html.contains("class=\"it-sr-only\" tabindex=\"0\" aria-hidden=\"true\""));
}

#[test]
fn field_context_tooltip_describedby_and_loading_button_focus_continuity() {
    fn app() -> Element {
        rsx! {
            ItField {
                label: "Email",
                hint: "Used for alerts",
                error: "Required",
                required: true,
                ItInput { value: "" }
            }
            ItTooltip {
                content: "Saves draft",
                open: true,
                ItButton { loading: true, "Save" }
            }
        }
    }
    let html = render_ssr(app);
    assert!(html.contains("aria-required=\"true\""));
    assert!(html.contains("aria-invalid=\"true\""));
    assert!(html.contains("-hint "));
    assert!(html.contains("-error\""));
    assert!(html.contains("aria-describedby=\"it-tooltip-"));
    assert!(html.contains("aria-busy=\"true\""));
    assert!(html.contains("aria-disabled=\"true\""));
    let btn_start = html.find("<button").expect("loading button tag");
    let btn_end = html[btn_start..].find('>').expect("loading button tag end") + btn_start;
    let btn_tag = &html[btn_start..=btn_end];
    assert!(
        !btn_tag.contains(" disabled=")
            && !btn_tag.contains(" disabled>")
            && !btn_tag.contains(" disabled/"),
        "loading button must remain focusable without native disabled attribute: {btn_tag}"
    );
}

#[test]
fn radio_roving_color_picker_slide_assist_and_live_region_discipline() {
    fn app() -> Element {
        rsx! {
            ItRadioGroup {
                ItRadioCard { selected: true, heading: "A" }
                ItRadioCard { selected: false, heading: "B" }
            }
            ItColorPicker {
                selected_swatch_id: "cyan-pulse",
                kind: ThemeKind::Dark,
                surface_bg: HexColor::from_hex_u32(0x141a24),
            }
            ItSlideToConfirm { label: "Confirm wipe", variant: ItSlideConfirmVariant::Danger }
            ItToastStack {
                ItToast { tone: ItAlertTone::Danger, heading: "Boom", body: "Failed" }
            }
            ItBanner { tone: ItAlertTone::Warn, heading: "Heads up", "Static notice" }
            ItEmptyState { variant: ItEmptyStateVariant::Error, heading: "Offline", description: "Try later" }
            ItSettingRow { label: "Muted", disabled: true, span { "val" } }
            ItChip { label: "Alice", signal_active: true }
            ItSortHeader { label: "Price", active: false }
        }
    }
    let html = render_ssr(app);
    assert!(html.contains("role=\"radiogroup\""));
    assert!(html.contains("aria-valuetext=\"0%"));
    assert!(html.contains("class=\"it-slide-label\" aria-hidden=\"true\""));
    assert!(!html.contains("it-toast-stack\" aria-live="));
    assert!(html.contains("role=\"region\" aria-label=\"Heads up\""));
    assert!(html.contains("role=\"region\" aria-label=\"Offline\""));
    assert!(!html.contains("it-setting-row is-disabled\" aria-disabled="));
    assert!(html.contains("Speaking"));
    assert!(html.contains("data-it-icon=\"chevrons-up-down\""));

    // Color picker native inputs must sit outside role="radiogroup".
    let rg_start = html
        .find("aria-label=\"Accent color swatches\"")
        .expect("color picker radiogroup");
    let color_pos = html.find("class=\"it-color-input\"").expect("color input");
    assert!(
        color_pos > rg_start && html[rg_start..color_pos].contains("</div>"),
        "native color input must sit outside role=\"radiogroup\""
    );

    // Single-pointer tap alternative for slide-to-confirm (WCAG 2.5.7).
    let mut st = ItSlideConfirmState::new(0);
    assert_eq!(
        st.pointer_down(1, 10.0, 200.0, false),
        SlideConfirmOutcome::InProgress
    );
    assert_eq!(st.pointer_up(1, false), SlideConfirmOutcome::InProgress);
    assert!(st.is_keyboard_armed(), "single tap must arm assist buttons");
}
