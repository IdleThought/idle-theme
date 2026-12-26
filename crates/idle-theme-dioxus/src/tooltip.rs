//! Single-Tooltip wrapper (`ItTooltip`) and click-triggered InfoTip (`ItInfoTip`).

use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::icon::ItIcon;
use crate::overlay_geom::ItTooltipPlacement;
use crate::overlay_portal::{
    ItOverlayContext, PortalOverlay, measure_trigger_and_viewport, next_owner_id,
};
use crate::util::{bool_attr, join_classes};

fn close_tooltip(
    owner_id: u64,
    overlay_ctx: Option<ItOverlayContext>,
    local_seq: Signal<u64>,
    mut inline_open: Signal<bool>,
) {
    let _ = ItOverlayContext::bump_seq(local_seq);
    if inline_open.try_peek().ok().is_some_and(|g| *g)
        && let Ok(mut g) = inline_open.try_write()
    {
        *g = false;
    }
    if let Some(mut ctx) = overlay_ctx {
        ctx.close_tooltip_if_owner(owner_id);
    }
}

fn open_tooltip_portal(
    owner_id: u64,
    overlay_ctx: Option<ItOverlayContext>,
    wrap_el: Signal<Option<Rc<MountedData>>>,
    local_seq: Signal<u64>,
    mut inline_open: Signal<bool>,
    placement: ItTooltipPlacement,
    text: String,
) {
    if text.trim().is_empty() {
        return;
    }
    let my_local = ItOverlayContext::bump_seq(local_seq);
    let trigger_opt = wrap_el.try_peek().ok().and_then(|g| g.clone());
    if let (Some(mut ctx), Some(t_el)) = (overlay_ctx, trigger_opt)
        && let Some(l_el) = ctx.layer_el()
    {
        let my_seq = ctx.next_tooltip_seq();
        spawn(async move {
            let measured = measure_trigger_and_viewport(t_el, l_el).await;
            if !ItOverlayContext::seq_matches(local_seq, my_local)
                || !ItOverlayContext::seq_matches(ctx.tooltip_seq, my_seq)
            {
                return;
            }
            if let Some((trigger_rect, viewport)) = measured {
                ctx.set_tooltip_if_seq(PortalOverlay {
                    owner_id,
                    seq: my_seq,
                    content: text,
                    placement,
                    trigger_rect,
                    viewport,
                    pos: None,
                    ready: false,
                });
            } else if let Ok(mut g) = inline_open.try_write() {
                *g = true;
            }
        });
        return;
    }
    if let Some(mut ctx) = overlay_ctx {
        ctx.dismiss_tooltip();
    }
    if let Ok(mut g) = inline_open.try_write() {
        *g = true;
    }
}

fn toggle_infotip_portal(
    owner_id: u64,
    overlay_ctx: Option<ItOverlayContext>,
    wrap_el: Signal<Option<Rc<MountedData>>>,
    mut inline_toggled: Signal<bool>,
    placement: ItTooltipPlacement,
    text: String,
) {
    let trigger_opt = wrap_el.try_peek().ok().and_then(|g| g.clone());
    if let Some(mut ctx) = overlay_ctx {
        if ctx.is_infotip_active(owner_id) {
            ctx.dismiss_infotip();
            return;
        }
        if let (Some(t_el), Some(l_el)) = (trigger_opt, ctx.layer_el()) {
            let my_seq = ctx.next_infotip_seq();
            spawn(async move {
                if !ItOverlayContext::seq_matches(ctx.infotip_seq, my_seq) {
                    return;
                }
                if let Some((trigger_rect, viewport)) =
                    measure_trigger_and_viewport(t_el, l_el).await
                {
                    ctx.set_infotip_if_seq(PortalOverlay {
                        owner_id,
                        seq: my_seq,
                        content: text,
                        placement,
                        trigger_rect,
                        viewport,
                        pos: None,
                        ready: false,
                    });
                } else if let Ok(mut g) = inline_toggled.try_write() {
                    *g = true;
                }
            });
            return;
        }
    }
    let next = !inline_toggled.try_peek().ok().is_some_and(|g| *g);
    inline_toggled.set(next);
}

/// Single-Tooltip wrapper emitting `.it-tooltip` without any native HTML `title` attribute.
#[component]
pub fn ItTooltip(
    #[props(into)] content: String,
    #[props(default)] open: bool,
    #[props(default)] placement: ItTooltipPlacement,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let owner_id = use_hook(next_owner_id);
    let overlay_ctx = try_use_context::<ItOverlayContext>();
    let mut wrap_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let mut pointer_down = use_signal(|| false);
    let mut suppressed = use_signal(|| false);
    let inline_open = use_signal(|| false);
    let local_seq = use_signal(|| 0u64);

    if let Some(mut ctx) = overlay_ctx {
        ctx.sync_tooltip_content(owner_id, &content);
    }

    use_drop(move || {
        if let Some(mut ctx) = overlay_ctx {
            ctx.close_tooltip_if_owner(owner_id);
        }
    });

    let enter_text = content.clone();
    let focus_text = content.clone();
    let show_inline = (open || *inline_open.read()) && !content.trim().is_empty();
    let classes = join_classes(&["it-tooltip-wrap"], class.as_deref());

    rsx! {
        span {
            class: "{classes}",
            onmounted: move |evt| wrap_el.set(Some(evt.data())),
            onpointerdown: move |_| {
                pointer_down.set(true);
                suppressed.set(true);
                close_tooltip(owner_id, overlay_ctx, local_seq, inline_open);
            },
            onpointerup: move |_| pointer_down.set(false),
            onpointercancel: move |_| pointer_down.set(false),
            onclick: move |_| {
                suppressed.set(true);
                close_tooltip(owner_id, overlay_ctx, local_seq, inline_open);
            },
            onmouseenter: move |_| {
                suppressed.set(false);
                open_tooltip_portal(owner_id, overlay_ctx, wrap_el, local_seq, inline_open, placement, enter_text.clone());
            },
            onmouseleave: move |_| {
                suppressed.set(false);
                pointer_down.set(false);
                close_tooltip(owner_id, overlay_ctx, local_seq, inline_open);
            },
            onfocusin: move |_| {
                if !*pointer_down.read() && !*suppressed.read() {
                    open_tooltip_portal(owner_id, overlay_ctx, wrap_el, local_seq, inline_open, placement, focus_text.clone());
                }
            },
            onfocusout: move |_| {
                suppressed.set(false);
                pointer_down.set(false);
                close_tooltip(owner_id, overlay_ctx, local_seq, inline_open);
            },
            onkeydown: move |evt| {
                if matches!(evt.key(), Key::Escape) {
                    suppressed.set(true);
                    close_tooltip(owner_id, overlay_ctx, local_seq, inline_open);
                }
            },
            {children}
            if show_inline {
                span {
                    class: "it-tooltip",
                    role: "tooltip",
                    "data-it-placement": placement.data_attr(),
                    "{content}"
                }
            }
        }
    }
}

/// Inline informational trigger button paired with a Plane 2 `.it-infotip-popover`.
#[component]
pub fn ItInfoTip(
    #[props(into)] content: String,
    #[props(default = "More information".to_string(), into)] aria_label: String,
    #[props(default)] open: bool,
    #[props(default)] placement: ItTooltipPlacement,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let owner_id = use_hook(next_owner_id);
    let overlay_ctx = try_use_context::<ItOverlayContext>();
    let mut wrap_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let mut inline_toggled = use_signal(|| false);

    use_drop(move || {
        if let Some(mut ctx) = overlay_ctx {
            ctx.close_infotip_if_owner(owner_id);
        }
    });

    let portal_active = overlay_ctx.is_some_and(|ctx| ctx.is_infotip_active(owner_id));
    let expanded = open || portal_active || *inline_toggled.read();
    let show_inline = open || *inline_toggled.read();
    let classes = join_classes(&["it-tooltip-wrap"], class.as_deref());
    let click_text = content.clone();

    rsx! {
        span {
            class: "{classes}",
            onmounted: move |evt| wrap_el.set(Some(evt.data())),
            button {
                r#type: "button",
                class: "it-infotip-btn",
                aria_label: "{aria_label}",
                aria_expanded: bool_attr(expanded),
                onpointerdown: move |evt| evt.stop_propagation(),
                onclick: move |evt| {
                    evt.stop_propagation();
                    if !open {
                        toggle_infotip_portal(owner_id, overlay_ctx, wrap_el, inline_toggled, placement, click_text.clone());
                    }
                },
                onkeydown: move |evt| {
                    if matches!(evt.key(), Key::Escape) {
                        inline_toggled.set(false);
                        if let Some(mut ctx) = overlay_ctx {
                            ctx.close_infotip_if_owner(owner_id);
                        }
                    }
                },
                ItIcon { id: IconId::Info, size: IconSize::Xs }
            }
            if show_inline {
                div { class: "it-infotip-popover", role: "tooltip", "{content}" }
            }
        }
    }
}
