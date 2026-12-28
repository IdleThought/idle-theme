//! Plane 2 right-click context menu (`ItContextMenu`) and composable row primitives.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::context_menu_rows::{
    ItContextMenuState, clamp_pct_f64, slider_row_inner, spawn_menu_measure,
};
use crate::overlay_bounds::ItOverlayBoundsContext;
use crate::overlay_geom::{OverlayPosition, format_position_style};
use crate::overlay_portal::ItOverlayContext;
use crate::util::{RovingMove, focus_mounted, join_classes, use_overlay_escape_and_focus_return};

pub use crate::context_menu_rows::{
    ItContextMenuItem, ItSliderRange, compute_context_menu_position,
    compute_context_menu_position_in_bounds,
};

/// Plane 2 right-click context menu anchored by viewport percentages inside `.it-tooltip-layer`.
#[component]
pub fn ItContextMenu(
    #[props(default)] open: bool,
    #[props(default = 50.0)] anchor_x_pct: f32,
    #[props(default = 50.0)] anchor_y_pct: f32,
    #[props(default = "Context menu".to_string(), into)] aria_label: String,
    on_close: EventHandler<()>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let overlay_ctx = try_use_context::<ItOverlayContext>();
    let bounds_ctx = try_use_context::<ItOverlayBoundsContext>();
    let mut menu_state = use_context_provider(ItContextMenuState::new);
    let mut measured_pos = use_signal(|| Option::<OverlayPosition>::None);
    let mut menu_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let mut last_anchor = use_signal(|| Option::<(u32, u32)>::None);
    let measure_seq = use_signal(|| 0u64);
    let _saved_focus = use_overlay_escape_and_focus_return(open, None, Some(on_close));

    if !open {
        if measured_pos.try_peek().ok().is_some_and(|g| g.is_some()) {
            measured_pos.set(None);
        }
        if last_anchor.try_peek().ok().is_some_and(|g| g.is_some()) {
            last_anchor.set(None);
        }
        if menu_el.try_peek().ok().is_some_and(|g| g.is_some()) {
            menu_el.set(None);
        }
        return rsx! {};
    }

    let anchor_key = (anchor_x_pct.to_bits(), anchor_y_pct.to_bits());
    let prev_anchor = last_anchor.try_peek().ok().and_then(|g| *g);
    if prev_anchor.is_some() && prev_anchor != Some(anchor_key) {
        last_anchor.set(Some(anchor_key));
        measured_pos.set(None);
        if let Some(el) = menu_el.try_peek().ok().and_then(|g| g.clone()) {
            spawn_menu_measure(
                overlay_ctx,
                bounds_ctx,
                el,
                anchor_x_pct,
                anchor_y_pct,
                measure_seq,
                measured_pos,
            );
        }
    }

    let pos = (*measured_pos.read()).unwrap_or(OverlayPosition {
        left_pct: clamp_pct_f64(f64::from(anchor_x_pct)),
        top_pct: clamp_pct_f64(f64::from(anchor_y_pct)),
        max_width_pct: None,
        max_height_pct: None,
    });
    let style_str = format_position_style(pos);
    let menu_cls = join_classes(&["it-context-menu"], class.as_deref());

    rsx! {
        div { class: "it-tooltip-layer",
            div {
                class: "it-context-menu-backdrop",
                aria_hidden: "true",
                onpointerdown: move |evt| {
                    evt.stop_propagation();
                    on_close.call(());
                },
                oncontextmenu: move |evt| {
                    evt.prevent_default();
                    evt.stop_propagation();
                    on_close.call(());
                },
            }
            div {
                class: "{menu_cls}",
                role: "menu",
                aria_label: "{aria_label}",
                tabindex: "-1",
                style: "{style_str}",
                onmounted: move |evt| {
                    let el = evt.data();
                    menu_el.set(Some(el.clone()));
                    last_anchor.set(Some(anchor_key));
                    if !menu_state.focus_first_enabled() {
                        focus_mounted(el.clone());
                    }
                    spawn_menu_measure(
                        overlay_ctx,
                        bounds_ctx,
                        el,
                        anchor_x_pct,
                        anchor_y_pct,
                        measure_seq,
                        measured_pos,
                    );
                },
                onpointerdown: move |evt| evt.stop_propagation(),
                onclick: move |evt| evt.stop_propagation(),
                oncontextmenu: move |evt| {
                    evt.prevent_default();
                    evt.stop_propagation();
                },
                onkeydown: move |evt| match evt.key() {
                    Key::Escape | Key::Tab => {
                        evt.prevent_default();
                        evt.stop_propagation();
                        on_close.call(());
                    }
                    Key::ArrowDown => {
                        evt.prevent_default();
                        evt.stop_propagation();
                        menu_state.move_focus(RovingMove::Next);
                    }
                    Key::ArrowUp => {
                        evt.prevent_default();
                        evt.stop_propagation();
                        menu_state.move_focus(RovingMove::Prev);
                    }
                    Key::Home => {
                        evt.prevent_default();
                        evt.stop_propagation();
                        menu_state.move_focus(RovingMove::First);
                    }
                    Key::End => {
                        evt.prevent_default();
                        evt.stop_propagation();
                        menu_state.move_focus(RovingMove::Last);
                    }
                    _ => {}
                },
                {children}
            }
        }
    }
}

/// Optional section label or participant identity header inside [`ItContextMenu`].
#[component]
pub fn ItContextMenuSection(
    #[props(into)] title: String,
    #[props(optional, into)] subtitle: Option<String>,
    #[props(default)] uppercase: bool,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let upper_cls = if uppercase { "is-uppercase" } else { "" };
    let classes = join_classes(&["it-context-menu-section", upper_cls], class.as_deref());
    rsx! {
        div { class: "{classes}", role: "presentation",
            span { class: "it-context-menu-section-title", "{title}" }
            if let Some(sub) = subtitle {
                span { class: "it-context-menu-section-sub", "{sub}" }
            }
        }
    }
}

/// Horizontal separator rule inside [`ItContextMenu`].
#[component]
pub fn ItContextMenuDivider(#[props(optional, into)] class: Option<String>) -> Element {
    let classes = join_classes(&["it-context-menu-divider"], class.as_deref());
    rsx! { div { class: "{classes}", role: "separator" } }
}

/// Interactive control slot inside [`ItContextMenu`] that does not dismiss while interacting.
#[component]
pub fn ItContextMenuControlRow(
    #[props(optional, into)] label: Option<String>,
    #[props(optional, into)] readout: Option<String>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-context-menu-control"], class.as_deref());
    let has_head = label.is_some() || readout.is_some();

    rsx! {
        div {
            class: "{classes}",
            role: "none",
            onpointerdown: move |evt| evt.stop_propagation(),
            onclick: move |evt| evt.stop_propagation(),
            onkeydown: move |evt| {
                if matches!(
                    evt.key(),
                    Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight | Key::Home | Key::End
                ) {
                    evt.stop_propagation();
                }
            },
            if has_head {
                div { class: "it-context-menu-control-head",
                    if let Some(text) = label {
                        span { class: "it-context-menu-control-label", "{text}" }
                    }
                    if let Some(val_text) = readout {
                        span { class: "it-num", "{val_text}" }
                    }
                }
            }
            {children}
        }
    }
}

/// Embedded detented slider row inside [`ItContextMenu`] (stays open while dragging).
#[component]
pub fn ItContextMenuSliderRow(
    #[props(into)] label: String,
    value: f64,
    #[props(default)] range: ItSliderRange,
    #[props(optional, into)] readout: Option<String>,
    #[props(default)] disabled: bool,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
) -> Element {
    let display_readout = readout.unwrap_or_else(|| format!("{value:.0}"));
    rsx! {
        ItContextMenuControlRow { label: label.clone(), readout: display_readout,
            {slider_row_inner(label, value, range, disabled, oninput)}
        }
    }
}
