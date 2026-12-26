//! Category E (Part 1) — Modal, drawer, tooltip, InfoTip, and popover overlays.

use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::overlay_geom::{OverlayPosition, compute_overlay_position, format_position_style};
use crate::overlay_portal::{ItOverlayContext, measure_trigger_and_viewport};
use crate::util::{bool_attr, join_classes};

pub use crate::overlay_geom::ItTooltipPlacement;
pub use crate::tooltip::{ItInfoTip, ItTooltip};

/// Standardized max-width tiers for [`ItModal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItModalSize {
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
}

impl ItModalSize {
    const fn class_name(self) -> &'static str {
        match self {
            Self::Sm => "is-sm",
            Self::Md => "is-md",
            Self::Lg => "is-lg",
            Self::Xl => "is-xl",
        }
    }
}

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

/// Plane 1 opaque modal dialog (`role="dialog"`, `aria-modal="true"`, Escape to close).
#[component]
pub fn ItModal(
    #[props(default)] open: bool,
    #[props(into)] heading: String,
    #[props(default)] size: ItModalSize,
    #[props(default = "it-modal-heading".to_string(), into)] heading_id: String,
    #[props(default = true)] dismiss_on_scrim: bool,
    #[props(optional)] on_close: Option<EventHandler<()>>,
    #[props(optional)] footer: Option<Element>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    if !open {
        return rsx! {};
    }
    let modal_cls = join_classes(&["it-modal", size.class_name()], class.as_deref());
    rsx! {
        div {
            class: "it-modal-backdrop",
            onclick: move |_| {
                if dismiss_on_scrim && let Some(handler) = &on_close {
                    handler.call(());
                }
            },
            div {
                class: "{modal_cls}",
                role: "dialog",
                aria_modal: "true",
                aria_labelledby: "{heading_id}",
                tabindex: "-1",
                onclick: move |evt| evt.stop_propagation(),
                onkeydown: move |evt| {
                    if matches!(evt.key(), Key::Escape) && let Some(handler) = &on_close {
                        handler.call(());
                    }
                },
                div { class: "it-modal-head",
                    h2 { id: "{heading_id}", class: "it-card-title", "{heading}" }
                    if on_close.is_some() {
                        ItIconButton {
                            icon: IconId::Close,
                            aria_label: "Close dialog".to_string(),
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
                div { class: "it-modal-body",
                    {children}
                }
                if let Some(foot) = footer {
                    div { class: "it-modal-foot",
                        {foot}
                    }
                }
            }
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
            onkeydown: move |evt| {
                if matches!(evt.key(), Key::Escape) && let Some(handler) = &on_close {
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
        let Some((trigger_rect, viewport)) = measure_trigger_and_viewport(t_el, l_el).await else {
            return;
        };
        let Ok(pr) = pop_el.get_client_rect().await else {
            return;
        };
        if !ItOverlayContext::seq_matches(measure_seq, seq) {
            return;
        }
        let computed = compute_overlay_position(
            trigger_rect,
            (pr.size.width, pr.size.height),
            viewport,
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
    trigger: Element,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let overlay_ctx = try_use_context::<ItOverlayContext>();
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
                                    spawn_popover_measure(ctx, wrap_el, evt.data(), measure_seq, measured_pos, placement);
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
