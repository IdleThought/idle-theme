//! Unit tests verifying O(1) scoped reactivity across idle tooltips and InfoTips.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;

use crate::infotip::ItInfoTip;
use crate::overlay_geom::{ItTooltipPlacement, ViewportRect};
use crate::overlay_portal::{ItOverlayContext, PortalOverlay};
use crate::provider::ItThemeProvider;
use crate::tooltip::ItTooltip;

type CapturedHandles = (ItOverlayContext, Signal<bool>, Signal<bool>);

#[derive(Clone, Default)]
struct ProbeState {
    captured: Rc<RefCell<Option<CapturedHandles>>>,
    tip_renders: Rc<Vec<Cell<usize>>>,
    info_renders: Rc<Vec<Cell<usize>>>,
}

impl PartialEq for ProbeState {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.tip_renders, &other.tip_renders)
            && Rc::ptr_eq(&self.info_renders, &other.info_renders)
    }
}

#[component]
fn TipProbe(idx: usize, counts: Rc<Vec<Cell<usize>>>) -> Element {
    let cell = &counts[idx];
    cell.set(cell.get() + 1);
    rsx! { span { "t-{idx}" } }
}

#[component]
fn InfoProbe(idx: usize, counts: Rc<Vec<Cell<usize>>>) -> Element {
    let cell = &counts[idx];
    cell.set(cell.get() + 1);
    rsx! { span { "i-{idx}" } }
}

#[component]
fn Harness(probe: ProbeState) -> Element {
    rsx! {
        ItThemeProvider {
            HarnessBody { probe }
        }
    }
}

#[component]
fn HarnessBody(probe: ProbeState) -> Element {
    let ctx = use_context::<ItOverlayContext>();
    let owner_sig = use_signal(|| false);
    let other_sig = use_signal(|| false);
    use_hook(|| {
        if let Ok(mut slot) = probe.captured.try_borrow_mut() {
            *slot = Some((ctx, owner_sig, other_sig));
        }
    });
    rsx! {
        div {
            for idx in 0..10 {
                ItTooltip { key: "tip-{idx}", content: format!("Tooltip {idx}"),
                    TipProbe { idx, counts: Rc::clone(&probe.tip_renders) }
                }
            }
            for idx in 0..5 {
                ItInfoTip { key: "info-{idx}", content: format!("Info {idx}"),
                    trigger: rsx! { InfoProbe { idx, counts: Rc::clone(&probe.info_renders) } },
                }
            }
        }
    }
}

#[test]
fn escape_pointer_down_and_portal_toggle_do_not_rerender_idle_tooltips_or_infotips() {
    let tip_counts = Rc::new((0..10).map(|_| Cell::new(0)).collect::<Vec<_>>());
    let info_counts = Rc::new((0..5).map(|_| Cell::new(0)).collect::<Vec<_>>());
    let probe = ProbeState {
        captured: Rc::new(RefCell::new(None)),
        tip_renders: Rc::clone(&tip_counts),
        info_renders: Rc::clone(&info_counts),
    };
    let mut dom = VirtualDom::new_with_props(
        Harness,
        HarnessProps {
            probe: probe.clone(),
        },
    );
    dom.rebuild_in_place();

    for c in tip_counts.iter().chain(info_counts.iter()) {
        assert_eq!(c.get(), 1);
        c.set(0);
    }

    let captured = *probe.captured.borrow();
    assert!(captured.is_some(), "overlay context and signals captured");
    let Some((mut ctx, mut owner_sig, mut other_sig)) = captured else {
        return;
    };
    dom.in_runtime(|| {
        ctx.notify_escape();
        ctx.notify_pointer_down();
    });
    dom.render_immediate(&mut dioxus_core::NoOpMutations);

    for (idx, c) in tip_counts.iter().enumerate() {
        assert_eq!(
            c.get(),
            0,
            "idle tooltip #{idx} re-rendered on escape/pointerdown"
        );
    }
    for (idx, c) in info_counts.iter().enumerate() {
        assert_eq!(
            c.get(),
            0,
            "idle infotip #{idx} re-rendered on escape/pointerdown"
        );
    }

    dom.in_runtime(|| {
        let seq = ctx.next_tooltip_seq();
        ctx.set_tooltip_if_seq(PortalOverlay {
            owner_id: 999,
            seq,
            owner_active: owner_sig,
            content: "Active".to_string(),
            heading: None,
            body: None,
            multiline: false,
            pinned: false,
            placement: ItTooltipPlacement::Auto,
            trigger_rect: ViewportRect {
                x: 10.0,
                y: 10.0,
                width: 20.0,
                height: 20.0,
            },
            viewport: (800.0, 600.0),
            bounds: None,
            pos: None,
            ready: false,
        });
        assert!(*owner_sig.peek());
        assert!(!*other_sig.peek());
        ctx.dismiss_tooltip();
        assert!(!*owner_sig.peek());
        assert!(!*other_sig.peek());
        owner_sig.set(false);
        other_sig.set(false);
    });
    dom.render_immediate(&mut dioxus_core::NoOpMutations);

    for (idx, c) in tip_counts.iter().enumerate() {
        assert_eq!(
            c.get(),
            0,
            "idle tooltip #{idx} re-rendered on portal toggle"
        );
    }
    for (idx, c) in info_counts.iter().enumerate() {
        assert_eq!(
            c.get(),
            0,
            "idle infotip #{idx} re-rendered on portal toggle"
        );
    }
}
