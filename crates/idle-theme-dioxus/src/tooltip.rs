//! Single-Tooltip wrapper (`ItTooltip`) supporting centralized timing, width, and multiline mode.

use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_core::ItTooltipConfig;

use crate::overlay_bounds::{ItOverlayBoundsContext, measure_trigger_viewport_and_bounds};
use crate::overlay_geom::ItTooltipPlacement;
use crate::overlay_portal::{ItOverlayContext, PortalOverlay, next_owner_id};
use crate::tooltip_timer::sleep_ms;
use crate::util::join_classes;

fn active_config(overlay_ctx: Option<ItOverlayContext>) -> ItTooltipConfig {
    overlay_ctx.map(|c| c.tooltip_config()).unwrap_or_default()
}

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
        ctx.force_close_tooltip_if_owner(owner_id);
    }
}

fn schedule_close_tooltip(
    owner_id: u64,
    overlay_ctx: Option<ItOverlayContext>,
    local_seq: Signal<u64>,
    mut inline_open: Signal<bool>,
) {
    // WCAG 1.4.13 hover grace delay allows pointer travel onto the tooltip bubble.
    let delay_ms = active_config(overlay_ctx).hide_delay_ms.max(120);
    let my_local = ItOverlayContext::bump_seq(local_seq);
    spawn(async move {
        sleep_ms(delay_ms).await;
        if !ItOverlayContext::seq_matches(local_seq, my_local) {
            return;
        }
        if overlay_ctx.is_some_and(|c| c.is_tooltip_hovered()) {
            return;
        }
        if inline_open.try_peek().ok().is_some_and(|g| *g)
            && let Ok(mut g) = inline_open.try_write()
        {
            *g = false;
        }
        if let Some(mut ctx) = overlay_ctx {
            ctx.close_tooltip_if_owner(owner_id);
        }
    });
}

fn spawn_auto_hide(
    overlay_ctx: Option<ItOverlayContext>,
    local_seq: Signal<u64>,
    my_local: u64,
    mut inline_open: Signal<bool>,
    auto_hide_ms: Option<u32>,
    my_seq: u64,
) {
    let Some(ms) = auto_hide_ms.filter(|&v| v > 0) else {
        return;
    };
    spawn(async move {
        sleep_ms(ms).await;
        if !ItOverlayContext::seq_matches(local_seq, my_local) {
            return;
        }
        if let Some(mut ctx) = overlay_ctx
            && ItOverlayContext::seq_matches(ctx.tooltip_seq, my_seq)
        {
            ctx.dismiss_tooltip();
        } else if inline_open.try_peek().ok().is_some_and(|g| *g)
            && let Ok(mut g) = inline_open.try_write()
        {
            *g = false;
        }
    });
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
    let cfg = active_config(overlay_ctx);
    if !cfg.enabled || text.trim().is_empty() {
        return;
    }
    let my_local = ItOverlayContext::bump_seq(local_seq);
    let trigger_opt = wrap_el.try_peek().ok().and_then(|g| g.clone());
    if let (Some(mut ctx), Some(t_el)) = (overlay_ctx, trigger_opt)
        && let Some(l_el) = ctx.layer_el()
    {
        let my_seq = ctx.next_tooltip_seq();
        spawn(async move {
            if cfg.show_delay_ms > 0 {
                sleep_ms(cfg.show_delay_ms).await;
                if !ItOverlayContext::seq_matches(local_seq, my_local)
                    || !ItOverlayContext::seq_matches(ctx.tooltip_seq, my_seq)
                {
                    return;
                }
            }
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
                spawn_auto_hide(
                    Some(ctx),
                    local_seq,
                    my_local,
                    inline_open,
                    cfg.auto_hide_ms,
                    my_seq,
                );
            } else if let Ok(mut g) = inline_open.try_write() {
                *g = true;
            }
        });
        return;
    }
    if let Some(mut ctx) = overlay_ctx {
        ctx.dismiss_tooltip();
    }
    if cfg.show_delay_ms > 0 {
        spawn(async move {
            sleep_ms(cfg.show_delay_ms).await;
            if ItOverlayContext::seq_matches(local_seq, my_local) {
                let opened = if let Ok(mut g) = inline_open.try_write() {
                    *g = true;
                    true
                } else {
                    false
                };
                if opened {
                    spawn_auto_hide(None, local_seq, my_local, inline_open, cfg.auto_hide_ms, 0);
                }
            }
        });
    } else {
        let opened = if let Ok(mut g) = inline_open.try_write() {
            *g = true;
            true
        } else {
            false
        };
        if opened {
            spawn_auto_hide(None, local_seq, my_local, inline_open, cfg.auto_hide_ms, 0);
        }
    }
}

/// Wraps `child` in [`ItTooltip`] only when `content` is non-empty.
pub(crate) fn wrap_optional_tooltip(
    content: Option<String>,
    placement: ItTooltipPlacement,
    multiline: bool,
    block: bool,
    child: Element,
) -> Element {
    let Some(tip) = content.filter(|s| !s.trim().is_empty()) else {
        return child;
    };
    rsx! {
        ItTooltip { content: tip, placement: placement, multiline: multiline, block: block,
            {child}
        }
    }
}

/// Single-Tooltip wrapper emitting `.it-tooltip` without any native HTML `title` attribute.
#[component]
pub fn ItTooltip(
    #[props(into)] content: String,
    #[props(default)] open: bool,
    #[props(default)] placement: ItTooltipPlacement,
    #[props(default)] multiline: bool,
    #[props(default)] block: bool,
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
    let mut last_escape = use_signal(|| {
        overlay_ctx
            .and_then(|c| c.escape_seq.try_peek().ok().map(|g| *g))
            .unwrap_or(0)
    });

    if let Some(mut ctx) = overlay_ctx {
        ctx.sync_tooltip_content(owner_id, &content, multiline);
        if let Ok(cur) = ctx.escape_seq.try_read()
            && *cur != *last_escape.peek()
        {
            last_escape.set(*cur);
            close_tooltip(owner_id, overlay_ctx, local_seq, inline_open);
        }
    }
    use_drop(move || {
        if let Some(mut ctx) = overlay_ctx {
            ctx.force_close_tooltip_if_owner(owner_id);
        }
    });

    let cfg = active_config(overlay_ctx);
    let enter_text = content.clone();
    let focus_text = content.clone();
    let show_inline = cfg.enabled && (open || *inline_open.read()) && !content.trim().is_empty();
    let portal_active = overlay_ctx.is_some_and(|c| {
        c.active_tooltip
            .try_read()
            .ok()
            .is_some_and(|g| g.as_ref().is_some_and(|t| t.owner_id == owner_id))
    });
    let tip_id = format!("it-tooltip-{owner_id}");
    let described_by = (show_inline || portal_active).then_some(tip_id.clone());
    let block_cls = if block { "is-block" } else { "" };
    let classes = join_classes(&["it-tooltip-wrap", block_cls], class.as_deref());
    let tip_cls = if multiline {
        "it-tooltip is-multiline"
    } else {
        "it-tooltip"
    };

    rsx! {
        span {
            class: "{classes}",
            aria_describedby: described_by,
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
                schedule_close_tooltip(owner_id, overlay_ctx, local_seq, inline_open);
            },
            onfocusin: move |_| {
                if !*pointer_down.read() && !*suppressed.read() {
                    open_tooltip_portal(owner_id, overlay_ctx, bounds_ctx, wrap_el, local_seq, inline_open, placement, focus_text.clone(), multiline);
                }
            },
            onfocusout: move |_| {
                suppressed.set(false);
                pointer_down.set(false);
                schedule_close_tooltip(owner_id, overlay_ctx, local_seq, inline_open);
            },
            onkeydown: move |evt| {
                if matches!(evt.key(), Key::Escape) {
                    suppressed.set(true);
                    close_tooltip(owner_id, overlay_ctx, local_seq, inline_open);
                }
            },
            {children}
            if show_inline {
                span { id: "{tip_id}", class: "{tip_cls}", role: "tooltip", "data-it-placement": placement.data_attr(), "{content}" }
            }
        }
    }
}
