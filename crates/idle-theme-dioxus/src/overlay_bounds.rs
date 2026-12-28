//! Optional bounding container context and component for Dioxus overlay clamping.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::overlay_geom::{
    ViewportRect, compute_overlay_position_in_bounds, format_initial_portal_style,
    format_position_style,
};
use crate::overlay_portal::{ItOverlayContext, PortalOverlay};
use crate::util::{bool_attr, join_classes};

/// Context registered by [`ItOverlayBounds`] to clamp descendant overlays inside a subtree rect.
#[derive(Clone, Copy)]
pub(crate) struct ItOverlayBoundsContext {
    bounds_el: Signal<Option<Rc<MountedData>>>,
}

impl ItOverlayBoundsContext {
    pub(crate) fn new() -> Self {
        Self {
            bounds_el: Signal::new(None),
        }
    }

    pub(crate) fn set_el(&mut self, data: Rc<MountedData>) {
        if let Ok(mut slot) = self.bounds_el.try_write() {
            *slot = Some(data);
        }
    }

    pub(crate) fn element(&self) -> Option<Rc<MountedData>> {
        self.bounds_el.try_peek().ok().and_then(|g| g.clone())
    }
}

/// Wrapper component clamping descendant tooltips, InfoTips, popovers, and context menus.
#[component]
pub fn ItOverlayBounds(
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let mut ctx = use_context_provider(ItOverlayBoundsContext::new);
    let classes = join_classes(&["it-overlay-bounds"], class.as_deref());
    rsx! {
        div {
            class: "{classes}",
            "data-it-overlay-bounds": "true",
            onmounted: move |evt| ctx.set_el(evt.data()),
            {children}
        }
    }
}

/// Measures the active [`ItOverlayBounds`] element relative to `layer_el`, clipped to viewport.
pub(crate) async fn measure_overlay_bounds(
    bounds_ctx: Option<ItOverlayBoundsContext>,
    layer_el: &MountedData,
) -> Option<ViewportRect> {
    let bounds_el = bounds_ctx?.element()?;
    let br = bounds_el.get_client_rect().await.ok()?;
    let lr = layer_el.get_client_rect().await.ok()?;
    if lr.size.width <= 1.0 || lr.size.height <= 1.0 {
        return None;
    }
    let left = (br.origin.x - lr.origin.x).max(0.0);
    let top = (br.origin.y - lr.origin.y).max(0.0);
    let right = (br.origin.x - lr.origin.x + br.size.width).min(lr.size.width);
    let bottom = (br.origin.y - lr.origin.y + br.size.height).min(lr.size.height);
    if right - left <= 1.0 || bottom - top <= 1.0 {
        return None;
    }
    Some(ViewportRect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    })
}

/// Measures trigger rect, viewport size, and optional [`ItOverlayBounds`] rect together.
pub(crate) async fn measure_trigger_viewport_and_bounds(
    trigger_el: Rc<MountedData>,
    layer_el: Rc<MountedData>,
    bounds_ctx: Option<ItOverlayBoundsContext>,
) -> Option<(ViewportRect, (f64, f64), Option<ViewportRect>)> {
    let tr = trigger_el.get_client_rect().await.ok()?;
    let lr = layer_el.get_client_rect().await.ok()?;
    if lr.size.width <= 1.0 || lr.size.height <= 1.0 {
        return None;
    }
    let rect = ViewportRect {
        x: tr.origin.x - lr.origin.x,
        y: tr.origin.y - lr.origin.y,
        width: tr.size.width,
        height: tr.size.height,
    };
    let bounds = measure_overlay_bounds(bounds_ctx, &layer_el).await;
    Some((rect, (lr.size.width, lr.size.height), bounds))
}

pub(crate) fn portal_style(overlay: &PortalOverlay) -> String {
    overlay
        .pos
        .filter(|_| overlay.ready)
        .map(format_position_style)
        .unwrap_or_else(|| format_initial_portal_style(overlay.viewport, overlay.bounds))
}

pub(crate) fn spawn_finish_measure(
    overlay: PortalOverlay,
    el: Rc<MountedData>,
    seq_sig: Signal<u64>,
    active_sig: Signal<Option<PortalOverlay>>,
    prefer_below: bool,
) {
    spawn(async move {
        let pos = el.get_client_rect().await.ok().and_then(|rect| {
            compute_overlay_position_in_bounds(
                overlay.trigger_rect,
                (rect.size.width, rect.size.height),
                overlay.viewport,
                overlay.bounds,
                overlay.placement,
                prefer_below,
            )
        });
        ItOverlayContext::finish_measure(seq_sig, active_sig, overlay.seq, pos);
    });
}

/// Root-level fixed overlay layer escaping scroll containers, clipping, and stacking contexts.
#[component]
pub(crate) fn ItTooltipLayer() -> Element {
    let Some(mut ctx) = try_use_context::<ItOverlayContext>() else {
        return rsx! {};
    };
    let active_tip = ctx.active_tooltip.read().clone();
    let active_info = ctx.active_infotip.read().clone();

    rsx! {
        div {
            class: "it-tooltip-layer",
            onmounted: move |evt| ctx.set_layer_el(evt.data()),
            if let Some(tip) = active_tip {
                {
                    let style_str = portal_style(&tip);
                    let tip_cls = if tip.multiline { "it-tooltip is-multiline" } else { "it-tooltip" };
                    let tip_id = format!("it-tooltip-{}", tip.owner_id);
                    let tip_owner = tip.owner_id;
                    let tip_mount = tip.clone();
                    rsx! {
                        span {
                            key: "{tip.seq}",
                            id: "{tip_id}",
                            class: "{tip_cls}",
                            role: "tooltip",
                            "data-it-ready": bool_attr(tip.ready),
                            style: "{style_str}",
                            onmouseenter: move |_| ctx.set_tooltip_hovered(true),
                            onmouseleave: move |_| {
                                ctx.set_tooltip_hovered(false);
                                ctx.close_tooltip_if_owner(tip_owner);
                            },
                            onmounted: move |evt| {
                                spawn_finish_measure(tip_mount.clone(), evt.data(), ctx.tooltip_seq, ctx.active_tooltip, false);
                            },
                            "{tip.content}"
                        }
                    }
                }
            }
            if let Some(info) = active_info {
                {
                    let style_str = portal_style(&info);
                    let owner = info.owner_id;
                    let info_id = format!("it-infotip-{owner}");
                    let info_mount = info.clone();
                    let has_body = info.body.is_some();
                    let has_structured = info.heading.is_some() || has_body;
                    let role = if has_body { "dialog" } else { "tooltip" };
                    let dialog_label = has_body.then(|| info.heading.clone().unwrap_or_else(|| "More information".to_string()));
                    rsx! {
                        div {
                            key: "{info.seq}",
                            id: "{info_id}",
                            class: "it-infotip-popover",
                            role: "{role}",
                            aria_label: dialog_label,
                            "data-it-ready": bool_attr(info.ready),
                            style: "{style_str}",
                            onpointerdown: move |evt| evt.stop_propagation(),
                            onclick: move |evt| evt.stop_propagation(),
                            onkeydown: move |evt| {
                                if matches!(evt.key(), Key::Escape) {
                                    evt.stop_propagation();
                                    ctx.dismiss_infotip();
                                }
                            },
                            onmouseenter: move |_| ctx.set_infotip_popover_hovered(true),
                            onmouseleave: move |_| {
                                ctx.set_infotip_popover_hovered(false);
                                ctx.close_infotip_if_unpinned(owner);
                            },
                            onmounted: move |evt| {
                                spawn_finish_measure(info_mount.clone(), evt.data(), ctx.infotip_seq, ctx.active_infotip, true);
                            },
                            if let Some(title) = info.heading {
                                div { class: "it-infotip-heading", "{title}" }
                            }
                            if let Some(body_el) = info.body {
                                div { class: "it-infotip-body", {body_el} }
                            } else if has_structured && !info.content.trim().is_empty() {
                                div { class: "it-infotip-body", "{info.content}" }
                            } else {
                                "{info.content}"
                            }
                        }
                    }
                }
            }
        }
    }
}
