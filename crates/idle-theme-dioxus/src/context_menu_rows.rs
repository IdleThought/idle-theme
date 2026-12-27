//! Helper types, position math, and roving-focus state for [`ItContextMenu`].

use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::data::ItTone;
use crate::icon::ItIcon;
use crate::overlay_bounds::{ItOverlayBoundsContext, measure_overlay_bounds};
use crate::overlay_geom::OverlayPosition;
use crate::overlay_portal::ItOverlayContext;
use crate::slider::ItSlider;
use crate::util::{RovingMove, bool_attr, focus_mounted, join_classes, roving_next_index};

const MENU_MARGIN: f64 = 8.0;
static NEXT_MENU_ITEM_ID: AtomicU64 = AtomicU64::new(1);

fn next_menu_item_id() -> u64 {
    NEXT_MENU_ITEM_ID.fetch_add(1, Ordering::Relaxed)
}

/// Computes viewport-clamped context menu coordinates in percentages (`0..=100`, zero `px`).
///
/// Flips the menu left/up when opening from `(anchor_x_pct, anchor_y_pct)` would clip the
/// right or bottom viewport edge, then clamps strictly inside [`MENU_MARGIN`] of each edge.
#[must_use]
pub fn compute_context_menu_position(
    anchor_x_pct: f32,
    anchor_y_pct: f32,
    menu_size: (f64, f64),
    viewport: (f64, f64),
) -> Option<(f64, f64)> {
    compute_context_menu_position_in_bounds(anchor_x_pct, anchor_y_pct, menu_size, viewport, None)
}

/// Computes context menu coordinates clamped inside optional `(left, top, width, height)` bounds.
#[must_use]
pub fn compute_context_menu_position_in_bounds(
    anchor_x_pct: f32,
    anchor_y_pct: f32,
    menu_size: (f64, f64),
    viewport: (f64, f64),
    bounds: Option<(f64, f64, f64, f64)>,
) -> Option<(f64, f64)> {
    let (vw, vh) = viewport;
    if !vw.is_finite() || !vh.is_finite() || vw <= 1.0 || vh <= 1.0 {
        return None;
    }
    let (bx, by, bw, bh) = bounds
        .and_then(|(x, y, w, h)| {
            if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite() {
                return None;
            }
            let left = x.max(0.0);
            let top = y.max(0.0);
            let right = (x + w).min(vw);
            let bottom = (y + h).min(vh);
            (right - left > 1.0 && bottom - top > 1.0).then_some((
                left,
                top,
                right - left,
                bottom - top,
            ))
        })
        .unwrap_or((0.0, 0.0, vw, vh));
    let ax = (clamp_pct_f64(f64::from(anchor_x_pct)) / 100.0) * vw;
    let ay = (clamp_pct_f64(f64::from(anchor_y_pct)) / 100.0) * vh;
    let mw = if menu_size.0.is_finite() {
        menu_size.0.max(0.0)
    } else {
        0.0
    };
    let mh = if menu_size.1.is_finite() {
        menu_size.1.max(0.0)
    } else {
        0.0
    };
    let mx = ((bw - mw) * 0.5).clamp(0.0, MENU_MARGIN);
    let my = ((bh - mh) * 0.5).clamp(0.0, MENU_MARGIN);
    let (min_x, min_y) = (bx + mx, by + my);
    let max_x = (bx + bw - mw - mx).max(min_x);
    let max_y = (by + bh - mh - my).max(min_y);
    let raw_x = if ax + mw > bx + bw - mx && ax - mw >= min_x {
        ax - mw
    } else {
        ax
    };
    let raw_y = if ay + mh > by + bh - my && ay - mh >= min_y {
        ay - mh
    } else {
        ay
    };
    Some((
        (raw_x.clamp(min_x, max_x) / vw * 100.0).clamp(0.0, 100.0),
        (raw_y.clamp(min_y, max_y) / vh * 100.0).clamp(0.0, 100.0),
    ))
}

pub(crate) fn clamp_pct_f64(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 100.0)
    } else {
        0.0
    }
}

/// Numeric range and optional detent configuration for [`ItContextMenuSliderRow`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItSliderRange {
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub detent: Option<f64>,
}

impl Default for ItSliderRange {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: 100.0,
            step: 1.0,
            detent: None,
        }
    }
}

impl ItSliderRange {
    /// Creates a new slider range with no detent mark.
    #[must_use]
    pub const fn new(min: f64, max: f64, step: f64) -> Self {
        Self {
            min,
            max,
            step,
            detent: None,
        }
    }

    /// Attaches a value-space detent reference mark.
    #[must_use]
    pub const fn with_detent(mut self, value: f64) -> Self {
        self.detent = Some(value);
        self
    }

    /// Standard `0..=200` volume range (step `5`) with unity detent at `100`.
    #[must_use]
    pub const fn percent_200() -> Self {
        Self {
            min: 0.0,
            max: 200.0,
            step: 5.0,
            detent: Some(100.0),
        }
    }

    /// Returns the detent position as a clamped `0..=100` percentage, if configured.
    #[must_use]
    pub fn detent_pct(self) -> Option<f64> {
        let detent = self.detent?;
        let span = self.max - self.min;
        if !span.is_finite() || span <= 0.0 || !detent.is_finite() {
            return None;
        }
        Some(((detent - self.min) / span * 100.0).clamp(0.0, 100.0))
    }
}

#[derive(Clone)]
struct MenuItemEntry {
    id: u64,
    el: Rc<MountedData>,
    disabled: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct ItContextMenuState {
    items: Signal<Vec<MenuItemEntry>>,
    focused_id: Signal<Option<u64>>,
}

impl ItContextMenuState {
    pub(crate) fn new() -> Self {
        Self {
            items: Signal::new(Vec::new()),
            focused_id: Signal::new(None),
        }
    }

    pub(crate) fn register(&mut self, id: u64, el: Rc<MountedData>, disabled: bool) {
        if let Ok(mut list) = self.items.try_write() {
            if let Some(existing) = list.iter_mut().find(|entry| entry.id == id) {
                existing.el = el;
                existing.disabled = disabled;
            } else {
                list.push(MenuItemEntry { id, el, disabled });
            }
        }
    }

    pub(crate) fn sync_disabled(&mut self, id: u64, disabled: bool) {
        let differs = self.items.try_peek().ok().is_some_and(|list| {
            list.iter()
                .find(|entry| entry.id == id)
                .is_some_and(|entry| entry.disabled != disabled)
        });
        if differs
            && let Ok(mut list) = self.items.try_write()
            && let Some(entry) = list.iter_mut().find(|e| e.id == id)
        {
            entry.disabled = disabled;
        }
    }

    pub(crate) fn unregister(&mut self, id: u64) {
        if let Ok(mut list) = self.items.try_write() {
            list.retain(|entry| entry.id != id);
        }
    }

    pub(crate) fn set_focused(&mut self, id: u64) {
        if let Ok(mut focused) = self.focused_id.try_write() {
            *focused = Some(id);
        }
    }

    pub(crate) fn move_focus(&mut self, mv: RovingMove) {
        let target = self.items.try_peek().ok().and_then(|list| {
            let current_id = self.focused_id.try_peek().ok().and_then(|g| *g);
            let current_idx = current_id.and_then(|cid| list.iter().position(|e| e.id == cid));
            let next_idx = roving_next_index(&list, current_idx, mv, |entry| entry.disabled)?;
            list.get(next_idx).map(|entry| (entry.id, entry.el.clone()))
        });
        if let Some((next_id, el)) = target {
            self.set_focused(next_id);
            focus_mounted(el);
        }
    }
}

pub(crate) fn spawn_menu_measure(
    overlay_ctx: Option<ItOverlayContext>,
    bounds_ctx: Option<ItOverlayBoundsContext>,
    menu_el: Rc<MountedData>,
    anchor_x_pct: f32,
    anchor_y_pct: f32,
    measure_seq: Signal<u64>,
    mut measured_pos: Signal<Option<OverlayPosition>>,
) {
    let seq = ItOverlayContext::bump_seq(measure_seq);
    let Some(layer_el) = overlay_ctx.and_then(|ctx| ctx.layer_el()) else {
        return;
    };
    spawn(async move {
        let Ok(mr) = menu_el.get_client_rect().await else {
            return;
        };
        let Ok(lr) = layer_el.get_client_rect().await else {
            return;
        };
        let bounds = measure_overlay_bounds(bounds_ctx, &layer_el).await;
        if !ItOverlayContext::seq_matches(measure_seq, seq) {
            return;
        }
        let b_tuple = bounds.map(|b| (b.x, b.y, b.width, b.height));
        let (vw, vh) = (lr.size.width, lr.size.height);
        let max_width_pct = bounds.and_then(|b| {
            let avail_w = (b.width - 2.0 * MENU_MARGIN).max(0.0);
            (avail_w < vw - 2.0 * MENU_MARGIN - 0.5)
                .then(|| (avail_w / vw * 100.0).clamp(0.0, 100.0))
        });
        let max_height_pct = bounds.and_then(|b| {
            let avail_h = (b.height - 2.0 * MENU_MARGIN).max(0.0);
            (avail_h < vh - 2.0 * MENU_MARGIN - 0.5)
                .then(|| (avail_h / vh * 100.0).clamp(0.0, 100.0))
        });
        if let Some((left_pct, top_pct)) = compute_context_menu_position_in_bounds(
            anchor_x_pct,
            anchor_y_pct,
            (mr.size.width, mr.size.height),
            (vw, vh),
            b_tuple,
        ) && let Ok(mut slot) = measured_pos.try_write()
        {
            *slot = Some(OverlayPosition {
                left_pct,
                top_pct,
                max_width_pct,
                max_height_pct,
            });
        }
    });
}

fn menu_item_tone_class(tone: ItTone) -> &'static str {
    match tone {
        ItTone::Danger => "is-danger",
        ItTone::Warn => "is-warn",
        ItTone::Safe => "is-safe",
        ItTone::Accent | ItTone::Info => "is-accent",
        ItTone::Neutral | ItTone::Muted => "",
    }
}

/// Canonical `.it-menu-item` action or checkbox item inside `ItContextMenu`.
#[component]
pub fn ItContextMenuItem(
    #[props(into)] label: String,
    #[props(optional)] icon: Option<IconId>,
    #[props(default)] tone: ItTone,
    #[props(optional)] checked: Option<bool>,
    #[props(default)] disabled: bool,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    let item_id = use_hook(next_menu_item_id);
    let menu_ctx = try_use_context::<ItContextMenuState>();

    if let Some(mut ctx) = menu_ctx {
        ctx.sync_disabled(item_id, disabled);
    }

    use_drop(move || {
        if let Some(mut ctx) = menu_ctx {
            ctx.unregister(item_id);
        }
    });

    let role = if checked.is_some() {
        "menuitemcheckbox"
    } else {
        "menuitem"
    };
    let classes = join_classes(&["it-menu-item", menu_item_tone_class(tone)], None);

    rsx! {
        button {
            r#type: "button",
            class: "{classes}",
            role: "{role}",
            aria_checked: checked.map(bool_attr),
            aria_disabled: disabled.then_some("true"),
            disabled: disabled,
            tabindex: "-1",
            onmounted: move |evt| {
                if let Some(mut ctx) = menu_ctx {
                    ctx.register(item_id, evt.data(), disabled);
                }
            },
            onfocus: move |_| {
                if let Some(mut ctx) = menu_ctx {
                    ctx.set_focused(item_id);
                }
            },
            onclick: move |evt| {
                if !disabled && let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            if let Some(icon_id) = icon {
                ItIcon { id: icon_id, size: IconSize::Xs }
            }
            span { class: "it-menu-item-label", "{label}" }
            if let Some(is_checked) = checked {
                span { class: "it-menu-item-check", aria_hidden: "true",
                    if is_checked {
                        ItIcon { id: IconId::Check, size: IconSize::Xs }
                    }
                }
            }
        }
    }
}

/// Renders the inner `ItSlider` for `ItContextMenuSliderRow`.
pub(crate) fn slider_row_inner(
    label: String,
    value: f64,
    range: ItSliderRange,
    disabled: bool,
    oninput: Option<EventHandler<FormEvent>>,
) -> Element {
    rsx! {
        ItSlider {
            min: range.min,
            max: range.max,
            step: range.step,
            value,
            detent_pct: range.detent_pct(),
            aria_label: label,
            disabled,
            oninput,
        }
    }
}
