//! Hover, focus, and click rich InfoTip (`ItInfoTip` v2) supporting slotted triggers and bodies.

use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::icon::ItIcon;
use crate::overlay_bounds::{ItOverlayBoundsContext, measure_trigger_viewport_and_bounds};
use crate::overlay_geom::ItTooltipPlacement;
use crate::overlay_portal::{ItOverlayContext, PortalOverlay, next_owner_id};
use crate::util::{bool_attr, join_classes};

#[derive(Clone)]
struct InfoTipPayload {
    content: String,
    heading: Option<String>,
    body: Option<Element>,
    placement: ItTooltipPlacement,
}

impl InfoTipPayload {
    fn has_content(&self) -> bool {
        self.heading.is_some() || self.body.is_some() || !self.content.trim().is_empty()
    }
}

fn open_infotip_portal(
    owner_id: u64,
    overlay_ctx: Option<ItOverlayContext>,
    bounds_ctx: Option<ItOverlayBoundsContext>,
    wrap_el: Signal<Option<Rc<MountedData>>>,
    mut inline_open: Signal<bool>,
    payload: InfoTipPayload,
    pinned: bool,
) {
    if !payload.has_content() {
        return;
    }
    let trigger_opt = wrap_el.try_peek().ok().and_then(|g| g.clone());
    if let Some(mut ctx) = overlay_ctx {
        if ctx.is_infotip_active(owner_id) {
            if pinned {
                ctx.set_infotip_pinned(owner_id, true);
            }
            return;
        }
        if let (Some(t_el), Some(l_el)) = (trigger_opt, ctx.layer_el()) {
            let my_seq = ctx.next_infotip_seq();
            spawn(async move {
                if !ItOverlayContext::seq_matches(ctx.infotip_seq, my_seq) {
                    return;
                }
                if let Some((trigger_rect, viewport, bounds)) =
                    measure_trigger_viewport_and_bounds(t_el, l_el, bounds_ctx).await
                {
                    ctx.set_infotip_if_seq(PortalOverlay {
                        owner_id,
                        seq: my_seq,
                        content: payload.content,
                        heading: payload.heading,
                        body: payload.body,
                        multiline: false,
                        pinned,
                        placement: payload.placement,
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
    }
    if let Ok(mut g) = inline_open.try_write() {
        *g = true;
    }
}

fn toggle_infotip(
    owner_id: u64,
    overlay_ctx: Option<ItOverlayContext>,
    bounds_ctx: Option<ItOverlayBoundsContext>,
    wrap_el: Signal<Option<Rc<MountedData>>>,
    mut inline_open: Signal<bool>,
    mut inline_pinned: Signal<bool>,
    payload: InfoTipPayload,
) {
    if !payload.has_content() {
        return;
    }
    if let Some(mut ctx) = overlay_ctx
        && ctx.is_infotip_active(owner_id)
    {
        if ctx.is_infotip_pinned(owner_id) {
            ctx.dismiss_infotip();
        } else {
            ctx.set_infotip_pinned(owner_id, true);
        }
        return;
    }
    if inline_open.try_peek().ok().is_some_and(|g| *g) {
        if inline_pinned.try_peek().ok().is_some_and(|g| *g) {
            inline_pinned.set(false);
            inline_open.set(false);
        } else {
            inline_pinned.set(true);
        }
        return;
    }
    inline_pinned.set(true);
    open_infotip_portal(
        owner_id,
        overlay_ctx,
        bounds_ctx,
        wrap_el,
        inline_open,
        payload,
        true,
    );
}

fn close_infotip(
    owner_id: u64,
    overlay_ctx: Option<ItOverlayContext>,
    mut inline_open: Signal<bool>,
    mut inline_pinned: Signal<bool>,
    force: bool,
) {
    if force {
        inline_pinned.set(false);
        inline_open.set(false);
        if let Some(mut ctx) = overlay_ctx {
            ctx.close_infotip_if_owner(owner_id);
        }
        return;
    }
    let pinned_local = inline_pinned.try_peek().ok().is_some_and(|g| *g);
    if !pinned_local {
        inline_open.set(false);
    }
    if let Some(mut ctx) = overlay_ctx {
        ctx.close_infotip_if_unpinned(owner_id);
    }
}

/// Hover, focus, and click InfoTip supporting optional heading, custom trigger, and rich body.
#[component]
pub fn ItInfoTip(
    #[props(default, into)] content: String,
    #[props(optional, into)] heading: Option<String>,
    #[props(optional)] trigger: Option<Element>,
    #[props(optional)] body: Option<Element>,
    #[props(default = "More information".to_string(), into)] aria_label: String,
    #[props(default)] open: bool,
    #[props(default)] placement: ItTooltipPlacement,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let owner_id = use_hook(next_owner_id);
    let overlay_ctx = try_use_context::<ItOverlayContext>();
    let bounds_ctx = try_use_context::<ItOverlayBoundsContext>();
    let mut wrap_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let mut pointer_down = use_signal(|| false);
    let inline_open = use_signal(|| false);
    let inline_pinned = use_signal(|| false);

    use_drop(move || {
        if let Some(mut ctx) = overlay_ctx {
            ctx.close_infotip_if_owner(owner_id);
        }
    });

    let payload = InfoTipPayload {
        content: content.clone(),
        heading: heading.clone(),
        body: body.clone(),
        placement,
    };
    let has_content = payload.has_content();
    let has_body = body.is_some();
    let has_structured = heading.is_some() || has_body;
    let inline_role = if has_body { "dialog" } else { "tooltip" };
    let inline_label = has_body.then(|| heading.clone().unwrap_or_else(|| aria_label.clone()));
    let portal_active = overlay_ctx.is_some_and(|ctx| ctx.is_infotip_active(owner_id));
    let expanded = has_content && (open || portal_active || *inline_open.read());
    let show_inline = has_content && (open || *inline_open.read());
    let info_id = format!("it-infotip-{owner_id}");
    let controls_id = expanded.then_some(info_id.clone());
    let classes = join_classes(&["it-tooltip-wrap"], class.as_deref());
    let p_enter = payload.clone();
    let p_focus = payload.clone();
    let p_click = payload.clone();
    let p_key = payload;

    rsx! {
        span {
            class: "{classes}",
            onmounted: move |evt| wrap_el.set(Some(evt.data())),
            onmouseenter: move |_| {
                open_infotip_portal(owner_id, overlay_ctx, bounds_ctx, wrap_el, inline_open, p_enter.clone(), false);
            },
            onmouseleave: move |_| {
                pointer_down.set(false);
                close_infotip(owner_id, overlay_ctx, inline_open, inline_pinned, false);
            },
            onfocusin: move |_| {
                if !*pointer_down.read() {
                    open_infotip_portal(owner_id, overlay_ctx, bounds_ctx, wrap_el, inline_open, p_focus.clone(), false);
                }
            },
            onfocusout: move |_| {
                pointer_down.set(false);
                close_infotip(owner_id, overlay_ctx, inline_open, inline_pinned, false);
            },
            if let Some(custom_trigger) = trigger {
                span {
                    class: "it-infotip-trigger",
                    role: "button",
                    tabindex: "0",
                    aria_label: "{aria_label}",
                    aria_expanded: bool_attr(expanded),
                    aria_controls: controls_id.clone(),
                    onpointerdown: move |evt| {
                        pointer_down.set(true);
                        evt.stop_propagation();
                    },
                    onclick: move |evt| {
                        evt.stop_propagation();
                        pointer_down.set(false);
                        if !open {
                            toggle_infotip(owner_id, overlay_ctx, bounds_ctx, wrap_el, inline_open, inline_pinned, p_click.clone());
                        }
                    },
                    onkeydown: move |evt| match evt.key() {
                        Key::Escape => close_infotip(owner_id, overlay_ctx, inline_open, inline_pinned, true),
                        Key::Enter => {
                            evt.prevent_default();
                            if !open {
                                toggle_infotip(owner_id, overlay_ctx, bounds_ctx, wrap_el, inline_open, inline_pinned, p_key.clone());
                            }
                        }
                        Key::Character(ref s) if s == " " => {
                            evt.prevent_default();
                            if !open {
                                toggle_infotip(owner_id, overlay_ctx, bounds_ctx, wrap_el, inline_open, inline_pinned, p_key.clone());
                            }
                        }
                        _ => {}
                    },
                    {custom_trigger}
                }
            } else {
                button {
                    r#type: "button",
                    class: "it-infotip-btn",
                    aria_label: "{aria_label}",
                    aria_expanded: bool_attr(expanded),
                    aria_controls: controls_id.clone(),
                    onpointerdown: move |evt| {
                        pointer_down.set(true);
                        evt.stop_propagation();
                    },
                    onclick: move |evt| {
                        evt.stop_propagation();
                        pointer_down.set(false);
                        if !open {
                            toggle_infotip(owner_id, overlay_ctx, bounds_ctx, wrap_el, inline_open, inline_pinned, p_click.clone());
                        }
                    },
                    onkeydown: move |evt| {
                        if matches!(evt.key(), Key::Escape) {
                            close_infotip(owner_id, overlay_ctx, inline_open, inline_pinned, true);
                        }
                    },
                    ItIcon { id: IconId::Info, size: IconSize::Xs }
                }
            }
            if show_inline {
                div {
                    id: "{info_id}",
                    class: "it-infotip-popover",
                    role: "{inline_role}",
                    aria_label: inline_label,
                    onkeydown: move |evt| {
                        if matches!(evt.key(), Key::Escape) {
                            evt.stop_propagation();
                            close_infotip(owner_id, overlay_ctx, inline_open, inline_pinned, true);
                        }
                    },
                    if let Some(title) = heading {
                        div { class: "it-infotip-heading", "{title}" }
                    }
                    if let Some(body_el) = body {
                        div { class: "it-infotip-body", {body_el} }
                    } else if has_structured && !content.trim().is_empty() {
                        div { class: "it-infotip-body", "{content}" }
                    } else {
                        "{content}"
                    }
                }
            }
        }
    }
}
