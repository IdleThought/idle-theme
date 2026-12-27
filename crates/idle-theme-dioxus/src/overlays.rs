//! Category E (Part 1) — Modal, drawer, tooltip, InfoTip, and popover overlays.

use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::overlay_bounds::{ItOverlayBoundsContext, measure_trigger_viewport_and_bounds};
use crate::overlay_geom::{
    OverlayPosition, compute_overlay_position_in_bounds, format_position_style,
};
use crate::overlay_portal::ItOverlayContext;
use crate::util::{bool_attr, focus_mounted, join_classes};

pub use crate::context_menu::{
    ItContextMenu, ItContextMenuControlRow, ItContextMenuDivider, ItContextMenuItem,
    ItContextMenuSection, ItContextMenuSliderRow, ItSliderRange, compute_context_menu_position,
    compute_context_menu_position_in_bounds,
};
pub use crate::dialogs::{ItModal, ItModalSize};
pub use crate::infotip::ItInfoTip;
pub use crate::overlay_bounds::ItOverlayBounds;
pub use crate::overlay_geom::ItTooltipPlacement;
pub use crate::tooltip::ItTooltip;

/// Positioning behavior for [`ItDrawer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItDrawerMode {
    #[default]
    Push,
    Overlay,
}

impl ItDrawerMode {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Push => "is-push",
            Self::Overlay => "is-overlay",
        }
    }
}

/// Edge alignment for [`ItDrawer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItDrawerSide {
    #[default]
    Right,
    Left,
}

impl ItDrawerSide {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Right => "",
            Self::Left => "is-left",
        }
    }
}

/// Push or overlay slide-over drawer panel.
#[component]
pub fn ItDrawer(
    #[props(default)] open: bool,
    #[props(into)] heading: String,
    #[props(default)] mode: ItDrawerMode,
    #[props(default)] side: ItDrawerSide,
    #[props(optional)] on_close: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    if !open {
        return rsx! {};
    }
    let is_overlay = matches!(mode, ItDrawerMode::Overlay);
    let role = if is_overlay {
        "dialog"
    } else {
        "complementary"
    };
    let drawer_cls = join_classes(
        &["it-drawer", mode.class_name(), side.class_name()],
        class.as_deref(),
    );

    rsx! {
        if is_overlay {
            div {
                class: "it-drawer-backdrop",
                onclick: move |_| {
                    if let Some(handler) = &on_close {
                        handler.call(());
                    }
                },
            }
        }
        aside {
            class: "{drawer_cls}",
            role: "{role}",
            aria_label: "{heading}",
            aria_modal: is_overlay.then_some("true"),
            tabindex: is_overlay.then_some("-1"),
            onmounted: move |evt| {
                if is_overlay {
                    focus_mounted(evt.data());
                }
            },
            onkeydown: move |evt| {
                if matches!(evt.key(), Key::Escape) && let Some(handler) = &on_close {
                    evt.stop_propagation();
                    handler.call(());
                }
            },
            div { class: "it-drawer-head",
                h2 { class: "it-card-title", "{heading}" }
                if on_close.is_some() {
                    ItIconButton {
                        icon: IconId::Close,
                        aria_label: "Close drawer".to_string(),
                        size: ItButtonSize::Sm,
                        variant: ItIconButtonVariant::Ghost,
                        onclick: move |_| {
                            if let Some(handler) = &on_close {
                                handler.call(());
                            }
                        },
                    }
                }
            }
            div { class: "it-drawer-body",
                {children}
            }
        }
    }
}

fn spawn_popover_measure(
    ctx: ItOverlayContext,
    bounds_ctx: Option<ItOverlayBoundsContext>,
    wrap_el: Signal<Option<Rc<MountedData>>>,
    pop_el: Rc<MountedData>,
    measure_seq: Signal<u64>,
    mut measured_pos: Signal<Option<OverlayPosition>>,
    placement: ItTooltipPlacement,
) {
    let seq = ItOverlayContext::bump_seq(measure_seq);
    let Some(t_el) = wrap_el.try_peek().ok().and_then(|g| g.clone()) else {
        return;
    };
    let Some(l_el) = ctx.layer_el() else {
        return;
    };
    spawn(async move {
        let Some((trigger_rect, viewport, bounds)) =
            measure_trigger_viewport_and_bounds(t_el, l_el, bounds_ctx).await
        else {
            return;
        };
        let Ok(pr) = pop_el.get_client_rect().await else {
            return;
        };
        if !ItOverlayContext::seq_matches(measure_seq, seq) {
            return;
        }
        let computed = compute_overlay_position_in_bounds(
            trigger_rect,
            (pr.size.width, pr.size.height),
            viewport,
            bounds,
            placement,
            true,
        );
        if let Ok(mut g) = measured_pos.try_write() {
            *g = computed;
        }
    });
}

/// Plane 2 popover surface anchored next to a caller-supplied trigger element.
#[component]
pub fn ItPopover(
    #[props(default)] open: bool,
    #[props(default = "Popover".to_string(), into)] aria_label: String,
    #[props(default)] placement: ItTooltipPlacement,
    #[props(optional)] on_close: Option<EventHandler<()>>,
    trigger: Element,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let overlay_ctx = try_use_context::<ItOverlayContext>();
    let bounds_ctx = try_use_context::<ItOverlayBoundsContext>();
    let mut wrap_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let mut measured_pos = use_signal(|| Option::<OverlayPosition>::None);
    let measure_seq = use_signal(|| 0u64);

    if !open && measured_pos.try_peek().ok().is_some_and(|g| g.is_some()) {
        measured_pos.set(None);
    }

    let live_ctx = overlay_ctx.filter(|_| wrap_el.read().is_some());
    let pos = *measured_pos.read();
    let classes = join_classes(&["it-tooltip-wrap"], class.as_deref());

    rsx! {
        span {
            class: "{classes}",
            onmounted: move |evt| wrap_el.set(Some(evt.data())),
            onkeydown: move |evt| {
                if open && matches!(evt.key(), Key::Escape) && let Some(handler) = &on_close {
                    evt.stop_propagation();
                    handler.call(());
                }
            },
            {trigger}
            if open {
                if let Some(ctx) = live_ctx {
                    {
                        let style_str = pos
                            .map(format_position_style)
                            .unwrap_or_else(|| "left: 0%; top: 0%;".to_string());
                        rsx! {
                            div {
                                class: "it-popover",
                                role: "dialog",
                                aria_label: "{aria_label}",
                                "data-it-positioned": "true",
                                "data-it-ready": bool_attr(pos.is_some()),
                                style: "{style_str}",
                                onmounted: move |evt| {
                                    spawn_popover_measure(ctx, bounds_ctx, wrap_el, evt.data(), measure_seq, measured_pos, placement);
                                },
                                {children}
                            }
                        }
                    }
                } else {
                    div {
                        class: "it-popover",
                        role: "dialog",
                        aria_label: "{aria_label}",
                        {children}
                    }
                }
            }
        }
    }
}
