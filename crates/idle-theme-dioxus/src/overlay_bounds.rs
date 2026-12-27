//! Optional bounding container context and component for Dioxus overlay clamping.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::overlay_geom::ViewportRect;
use crate::util::join_classes;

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
