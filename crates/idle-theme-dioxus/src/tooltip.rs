//! Single-Tooltip wrapper (`ItTooltip`) supporting optional multiline line breaks.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::overlay_bounds::{ItOverlayBoundsContext, measure_trigger_viewport_and_bounds};
use crate::overlay_geom::ItTooltipPlacement;
use crate::overlay_portal::{ItOverlayContext, PortalOverlay, next_owner_id};
use crate::util::join_classes;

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

#[allow(clippy::too_many_arguments)]
fn open_tooltip_portal(
    owner_id: u64,
    overlay_ctx: Option<ItOverlayContext>,
    bounds_ctx: Option<ItOverlayBoundsContext>,
    wrap_el: Signal<Option<Rc<MountedData>>>,
    local_seq: Signal<u64>,
    mut inline_open: Signal<bool>,
    placement: ItTooltipPlacement,
    text: String,
    multiline: bool,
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
            let measured = measure_trigger_viewport_and_bounds(t_el, l_el, bounds_ctx).await;
            if !ItOverlayContext::seq_matches(local_seq, my_local)
                || !ItOverlayContext::seq_matches(ctx.tooltip_seq, my_seq)
            {
                return;
            }
            if let Some((trigger_rect, viewport, bounds)) = measured {
                ctx.set_tooltip_if_seq(PortalOverlay {
                    owner_id,
                    seq: my_seq,
                    content: text,
                    heading: None,
                    body: None,
                    multiline,
                    pinned: false,
                    placement,
                    trigger_rect,
                    viewport,
                    bounds,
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

/// Single-Tooltip wrapper emitting `.it-tooltip` without any native HTML `title` attribute.
#[component]
pub fn ItTooltip(
    #[props(into)] content: String,
    #[props(default)] open: bool,
    #[props(default)] placement: ItTooltipPlacement,
    #[props(default)] multiline: bool,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let owner_id = use_hook(next_owner_id);
    let overlay_ctx = try_use_context::<ItOverlayContext>();
    let bounds_ctx = try_use_context::<ItOverlayBoundsContext>();
    let mut wrap_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let mut pointer_down = use_signal(|| false);
    let mut suppressed = use_signal(|| false);
    let inline_open = use_signal(|| false);
    let local_seq = use_signal(|| 0u64);

    if let Some(mut ctx) = overlay_ctx {
        ctx.sync_tooltip_content(owner_id, &content, multiline);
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
    let tip_cls = if multiline {
        "it-tooltip is-multiline"
    } else {
        "it-tooltip"
    };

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
                open_tooltip_portal(owner_id, overlay_ctx, bounds_ctx, wrap_el, local_seq, inline_open, placement, enter_text.clone(), multiline);
            },
            onmouseleave: move |_| {
                suppressed.set(false);
                pointer_down.set(false);
                close_tooltip(owner_id, overlay_ctx, local_seq, inline_open);
            },
            onfocusin: move |_| {
                if !*pointer_down.read() && !*suppressed.read() {
                    open_tooltip_portal(owner_id, overlay_ctx, bounds_ctx, wrap_el, local_seq, inline_open, placement, focus_text.clone(), multiline);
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
                span { class: "{tip_cls}", role: "tooltip", "data-it-placement": placement.data_attr(), "{content}" }
            }
        }
    }
}
