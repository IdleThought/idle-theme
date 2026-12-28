//! Root-scoped portal coordinator and fixed overlay layer for tooltips and InfoTips.

use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use idle_theme_core::ItTooltipConfig;

use crate::overlay_geom::{ItTooltipPlacement, OverlayPosition, ViewportRect};

pub(crate) use crate::overlay_bounds::ItTooltipLayer;

static NEXT_OVERLAY_ID: AtomicU64 = AtomicU64::new(1);

pub(crate) fn next_owner_id() -> u64 {
    NEXT_OVERLAY_ID.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, PartialEq)]
pub(crate) struct PortalOverlay {
    pub(crate) owner_id: u64,
    pub(crate) seq: u64,
    pub(crate) content: String,
    pub(crate) heading: Option<String>,
    pub(crate) body: Option<Element>,
    pub(crate) multiline: bool,
    pub(crate) pinned: bool,
    pub(crate) placement: ItTooltipPlacement,
    pub(crate) trigger_rect: ViewportRect,
    pub(crate) viewport: (f64, f64),
    pub(crate) bounds: Option<ViewportRect>,
    pub(crate) pos: Option<OverlayPosition>,
    pub(crate) ready: bool,
}

/// Root-scoped coordinator ensuring at most one tooltip and one InfoTip render at once.
#[derive(Clone, Copy)]
pub(crate) struct ItOverlayContext {
    layer_el: Signal<Option<Rc<MountedData>>>,
    pub(crate) active_tooltip: Signal<Option<PortalOverlay>>,
    pub(crate) tooltip_seq: Signal<u64>,
    pub(crate) tooltip_hovered: Signal<bool>,
    pub(crate) active_infotip: Signal<Option<PortalOverlay>>,
    pub(crate) infotip_seq: Signal<u64>,
    pub(crate) infotip_popover_hovered: Signal<bool>,
    pub(crate) escape_seq: Signal<u64>,
    pub(crate) pointer_down_seq: Signal<u64>,
    last_focus_el: Signal<Option<Rc<MountedData>>>,
    tooltip_config: Signal<ItTooltipConfig>,
}

impl ItOverlayContext {
    pub(crate) fn new() -> Self {
        Self {
            layer_el: Signal::new(None),
            active_tooltip: Signal::new(None),
            tooltip_seq: Signal::new(0),
            tooltip_hovered: Signal::new(false),
            active_infotip: Signal::new(None),
            infotip_seq: Signal::new(0),
            infotip_popover_hovered: Signal::new(false),
            escape_seq: Signal::new(0),
            pointer_down_seq: Signal::new(0),
            last_focus_el: Signal::new(None),
            tooltip_config: Signal::new(ItTooltipConfig::default()),
        }
    }

    pub(crate) fn record_focus_el(&mut self, el: Rc<MountedData>) {
        if let Ok(mut slot) = self.last_focus_el.try_write() {
            *slot = Some(el);
        }
    }

    pub(crate) fn peek_focus_return(&self) -> Option<Rc<MountedData>> {
        self.last_focus_el.try_peek().ok().and_then(|g| g.clone())
    }

    pub(crate) fn set_tooltip_hovered(&mut self, hovered: bool) {
        if let Ok(mut g) = self.tooltip_hovered.try_write() {
            *g = hovered;
        }
    }
    pub(crate) fn is_tooltip_hovered(&self) -> bool {
        self.tooltip_hovered.try_peek().ok().is_some_and(|g| *g)
    }
    pub(crate) fn notify_escape(&mut self) {
        let _ = Self::bump_seq(self.escape_seq);
        self.dismiss_all();
    }
    pub(crate) fn notify_pointer_down(&mut self) {
        let _ = Self::bump_seq(self.pointer_down_seq);
        self.dismiss_all();
    }
    pub(crate) fn tooltip_config(&self) -> ItTooltipConfig {
        self.tooltip_config
            .try_peek()
            .ok()
            .map(|g| *g)
            .unwrap_or_default()
    }
    pub(crate) fn set_tooltip_config(&mut self, cfg: ItTooltipConfig) {
        if self
            .tooltip_config
            .try_peek()
            .ok()
            .is_some_and(|cur| *cur != cfg)
            && let Ok(mut slot) = self.tooltip_config.try_write()
        {
            *slot = cfg;
        }
        if !cfg.enabled {
            self.dismiss_tooltip();
        }
    }
    pub(crate) fn set_layer_el(&mut self, data: Rc<MountedData>) {
        if let Ok(mut slot) = self.layer_el.try_write() {
            *slot = Some(data);
        }
    }
    pub(crate) fn layer_el(&self) -> Option<Rc<MountedData>> {
        self.layer_el.try_peek().ok().and_then(|g| g.clone())
    }
    pub(crate) fn bump_seq(mut seq_sig: Signal<u64>) -> u64 {
        seq_sig
            .try_write()
            .ok()
            .map(|mut g| {
                *g = g.wrapping_add(1);
                *g
            })
            .unwrap_or(0)
    }
    pub(crate) fn seq_matches(seq_sig: Signal<u64>, expected: u64) -> bool {
        expected != 0 && seq_sig.try_peek().ok().is_some_and(|g| *g == expected)
    }
    pub(crate) fn next_tooltip_seq(&mut self) -> u64 {
        let next = Self::bump_seq(self.tooltip_seq);
        if let Ok(mut active) = self.active_tooltip.try_write() {
            *active = None;
        }
        next
    }
    pub(crate) fn next_infotip_seq(&mut self) -> u64 {
        let next = Self::bump_seq(self.infotip_seq);
        if let Ok(mut active) = self.active_infotip.try_write() {
            *active = None;
        }
        self.set_infotip_popover_hovered(false);
        next
    }
    pub(crate) fn set_tooltip_if_seq(&mut self, overlay: PortalOverlay) {
        if Self::seq_matches(self.tooltip_seq, overlay.seq)
            && let Ok(mut active) = self.active_tooltip.try_write()
        {
            *active = Some(overlay);
        }
    }
    pub(crate) fn set_infotip_if_seq(&mut self, overlay: PortalOverlay) {
        if Self::seq_matches(self.infotip_seq, overlay.seq)
            && let Ok(mut active) = self.active_infotip.try_write()
        {
            *active = Some(overlay);
        }
    }
    pub(crate) fn set_infotip_popover_hovered(&mut self, hovered: bool) {
        if let Ok(mut g) = self.infotip_popover_hovered.try_write() {
            *g = hovered;
        }
    }
    pub(crate) fn set_infotip_pinned(&mut self, owner_id: u64, pinned: bool) {
        if let Ok(mut active) = self.active_infotip.try_write()
            && let Some(item) = active.as_mut()
            && item.owner_id == owner_id
        {
            item.pinned = pinned;
        }
    }
    pub(crate) fn finish_measure(
        seq_sig: Signal<u64>,
        mut active_sig: Signal<Option<PortalOverlay>>,
        seq: u64,
        pos: Option<OverlayPosition>,
    ) {
        if !Self::seq_matches(seq_sig, seq) {
            return;
        }
        if let Ok(mut active) = active_sig.try_write()
            && let Some(item) = active.as_mut()
            && item.seq == seq
        {
            if pos.is_some() {
                item.pos = pos;
                item.ready = true;
            } else {
                *active = None;
            }
        }
    }
    pub(crate) fn dismiss_tooltip(&mut self) {
        let _ = Self::bump_seq(self.tooltip_seq);
        self.set_tooltip_hovered(false);
        if let Ok(mut active) = self.active_tooltip.try_write()
            && active.is_some()
        {
            *active = None;
        }
    }
    pub(crate) fn close_tooltip_if_owner(&mut self, owner_id: u64) {
        if !self.is_tooltip_hovered() {
            self.force_close_tooltip_if_owner(owner_id);
        }
    }
    pub(crate) fn force_close_tooltip_if_owner(&mut self, owner_id: u64) {
        if self
            .active_tooltip
            .try_peek()
            .ok()
            .is_some_and(|g| g.as_ref().is_some_and(|i| i.owner_id == owner_id))
        {
            self.dismiss_tooltip();
        }
    }
    pub(crate) fn sync_tooltip_content(&mut self, owner_id: u64, content: &str, multiline: bool) {
        let needs_update = self.active_tooltip.try_peek().ok().is_some_and(|g| {
            g.as_ref().is_some_and(|item| {
                item.owner_id == owner_id
                    && (item.content != content || item.multiline != multiline)
            })
        });
        if !needs_update {
            return;
        }
        if content.trim().is_empty() {
            self.dismiss_tooltip();
        } else if let Ok(mut active) = self.active_tooltip.try_write()
            && let Some(item) = active.as_mut()
            && item.owner_id == owner_id
        {
            item.content = content.to_string();
            item.multiline = multiline;
        }
    }

    pub(crate) fn dismiss_infotip(&mut self) {
        let _ = Self::bump_seq(self.infotip_seq);
        self.set_infotip_popover_hovered(false);
        if let Ok(mut active) = self.active_infotip.try_write()
            && active.is_some()
        {
            *active = None;
        }
    }

    pub(crate) fn close_infotip_if_owner(&mut self, owner_id: u64) {
        let owns = self
            .active_infotip
            .try_peek()
            .ok()
            .is_some_and(|g| g.as_ref().is_some_and(|item| item.owner_id == owner_id));
        if owns {
            self.dismiss_infotip();
        }
    }

    pub(crate) fn close_infotip_if_unpinned(&mut self, owner_id: u64) {
        let hovered = self
            .infotip_popover_hovered
            .try_peek()
            .ok()
            .is_some_and(|g| *g);
        if hovered {
            return;
        }
        let should_close = self.active_infotip.try_peek().ok().is_some_and(|g| {
            g.as_ref()
                .is_some_and(|item| item.owner_id == owner_id && !item.pinned)
        });
        if should_close {
            self.dismiss_infotip();
        }
    }

    pub(crate) fn dismiss_all(&mut self) {
        self.dismiss_tooltip();
        self.dismiss_infotip();
    }

    pub(crate) fn is_infotip_active(&self, owner_id: u64) -> bool {
        self.active_infotip
            .try_read()
            .ok()
            .is_some_and(|g| g.as_ref().is_some_and(|item| item.owner_id == owner_id))
    }

    pub(crate) fn is_infotip_pinned(&self, owner_id: u64) -> bool {
        self.active_infotip.try_peek().ok().is_some_and(|g| {
            g.as_ref()
                .is_some_and(|item| item.owner_id == owner_id && item.pinned)
        })
    }
}
