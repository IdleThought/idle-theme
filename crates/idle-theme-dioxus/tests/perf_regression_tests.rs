//! Performance and reactive-stability regression tests for `idle-theme-dioxus`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::core::{AttributeValue, ElementId, Template, WriteMutations};
use dioxus::prelude::*;
use idle_theme_core::{Density, ThemeConfig};
use idle_theme_dioxus::*;

#[derive(Default)]
struct StyleMutationTracker {
    style_text_writes: usize,
    total_text_writes: Vec<String>,
    replacements: usize,
    saw_theme_vars_update: bool,
    saw_static_css_update: bool,
}

impl StyleMutationTracker {
    fn clear(&mut self) {
        self.style_text_writes = 0;
        self.total_text_writes.clear();
        self.replacements = 0;
        self.saw_theme_vars_update = false;
        self.saw_static_css_update = false;
    }
}

impl WriteMutations for StyleMutationTracker {
    fn append_children(&mut self, _: ElementId, _: usize) {}
    fn assign_node_id(&mut self, _: &'static [u8], _: ElementId) {}
    fn create_placeholder(&mut self, _: ElementId) {}
    fn create_text_node(&mut self, _: &str, _: ElementId) {}
    fn load_template(&mut self, _: Template, _: usize, _: ElementId) {}
    fn replace_node_with(&mut self, _: ElementId, _: usize) {
        self.replacements += 1;
    }
    fn replace_placeholder_with_nodes(&mut self, _: &'static [u8], _: usize) {
        self.replacements += 1;
    }
    fn insert_nodes_after(&mut self, _: ElementId, _: usize) {}
    fn insert_nodes_before(&mut self, _: ElementId, _: usize) {}
    fn set_attribute(
        &mut self,
        _: &'static str,
        _: Option<&'static str>,
        _: &AttributeValue,
        _: ElementId,
    ) {
    }
    fn set_node_text(&mut self, value: &str, _: ElementId) {
        if value.contains("--it-bg-canvas:") || value.contains("--it-control-h:") {
            self.style_text_writes += 1;
            self.saw_theme_vars_update = true;
        }
        if value.len() > 20_000 {
            self.style_text_writes += 1;
            self.saw_static_css_update = true;
        }
        self.total_text_writes
            .push(value.chars().take(48).collect());
    }
    fn create_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_node(&mut self, _: ElementId) {}
    fn push_root(&mut self, _: ElementId) {}
}

#[derive(Clone)]
struct ProviderSignals {
    tick: Signal<u64>,
    config: Signal<ThemeConfig>,
}

#[derive(Props, Clone)]
struct ProviderHarnessProps {
    capture: Rc<RefCell<Option<ProviderSignals>>>,
}

impl PartialEq for ProviderHarnessProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.capture, &other.capture)
    }
}

#[component]
fn ProviderHarness(props: ProviderHarnessProps) -> Element {
    let tick = use_signal(|| 0u64);
    let config = use_signal(ThemeConfig::default);
    use_hook(|| {
        if let Ok(mut slot) = props.capture.try_borrow_mut() {
            *slot = Some(ProviderSignals { tick, config });
        }
    });
    let current_cfg = config.read().clone();
    let current_tick = *tick.read();

    rsx! {
        ItThemeProvider {
            config: current_cfg,
            theme_label_overrides: BTreeMap::new(),
            span { class: "it-num", "tick-{current_tick}" }
        }
    }
}

#[test]
fn theme_provider_skips_static_and_unchanged_theme_css_on_child_tick() {
    let capture = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        ProviderHarness,
        ProviderHarnessProps {
            capture: Rc::clone(&capture),
        },
    );
    let mut tracker = StyleMutationTracker::default();
    dom.rebuild(&mut tracker);

    let mut signals = capture.borrow().clone().expect("signals captured");
    tracker.clear();
    dom.in_runtime(|| {
        signals.tick.set(1);
    });
    dom.render_immediate(&mut tracker);

    assert_eq!(
        tracker.style_text_writes, 0,
        "no stylesheet text writes expected on tick"
    );
    assert!(!tracker.saw_static_css_update);
    assert!(!tracker.saw_theme_vars_update);
    assert_eq!(tracker.replacements, 0);
    assert!(tracker.total_text_writes.iter().any(|t| t == "tick-1"));

    tracker.clear();
    dom.in_runtime(|| {
        let mut next = signals.config.peek().clone();
        next.density = Density::Compact;
        signals.config.set(next);
    });
    dom.render_immediate(&mut tracker);

    assert!(
        tracker.saw_theme_vars_update,
        "density change must update it-theme-vars"
    );
    assert!(
        !tracker.saw_static_css_update,
        "density change must not re-emit static base CSS bundles"
    );
}

#[test]
fn tooltip_and_infotip_preserve_aria_contract_when_idle_and_open() {
    fn app() -> Element {
        rsx! {
            ItThemeProvider {
                ItTooltip { content: "Idle tip", span { "Idle target" } }
                ItTooltip { content: "Open tip", open: true, span { "Open target" } }
                ItInfoTip { content: "Idle info" }
                ItInfoTip { content: "Open info", open: true }
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let body = html.split("</style>").last().unwrap_or(html.as_str());
    assert!(!body.contains(" title="));
    assert_eq!(body.matches("aria-describedby=\"").count(), 1);
    assert_eq!(body.matches("aria-expanded=\"true\"").count(), 1);
    assert_eq!(body.matches("aria-expanded=\"false\"").count(), 1);
}

#[test]
fn slide_confirm_idle_pointer_events_are_no_ops_and_drag_confirms_once() {
    let mut state = ItSlideConfirmState::new(0);
    assert_eq!(
        state.pointer_move(1, 200.0, false),
        SlideConfirmOutcome::Idle
    );
    assert_eq!(state.pointer_up(1, false), SlideConfirmOutcome::Idle);
    assert_eq!(state.pointer_cancel(Some(1)), SlideConfirmOutcome::Idle);
    assert_eq!(state.progress_int(), 0);

    assert_eq!(
        state.pointer_down(7, 10.0, 200.0, false),
        SlideConfirmOutcome::InProgress
    );
    assert_eq!(
        state.pointer_move(7, 200.0, false),
        SlideConfirmOutcome::InProgress
    );
    assert!(state.is_armed());
    assert_eq!(state.pointer_up(7, false), SlideConfirmOutcome::Confirmed);
    assert!(state.is_confirmed());
    assert_eq!(state.pointer_up(7, false), SlideConfirmOutcome::Idle);
}

#[test]
fn auto_scroll_runtime_scopes_window_drag_and_coalesces_doc_observer() {
    let js = AUTO_SCROLL_RUNTIME_JS;
    assert!(js.contains("bindWinDrag"));
    assert!(js.contains("unbindWinDrag"));
    assert!(js.contains("scheduleDocSync"));
    assert!(js.contains("flushFrame"));
    assert!(js.contains("isInsideReg"));
    assert!(js.contains("firstElementChild"));
    assert!(js.contains("uiJump"));
    assert_eq!(
        js.matches("window.addEventListener(\"pointermove\"")
            .count(),
        1
    );
    for forbidden in ['<', '>', '&', '#'] {
        assert!(!js.contains(forbidden), "forbidden char '{forbidden}'");
    }
}
