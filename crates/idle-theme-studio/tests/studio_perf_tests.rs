//! Performance, caching, and no-op guard regression tests for `idle-theme-studio`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::core::{AttributeValue, ElementId, Template, WriteMutations};
use dioxus::prelude::*;
use idle_theme_core::{Density, ThemeConfig, ThemeRegistry};
use idle_theme_dioxus::{ItAlertTone, ItAppShell, ItThemeProvider};
use idle_theme_icons::{IconCategory, IconGroup};
use idle_theme_studio::chrome::{StudioOverlays, StudioSidebar, StudioStatusFooter, StudioTopBar};
use idle_theme_studio::views::contract_data::{artifact_excerpt, build_live_contract_snapshot};
use idle_theme_studio::views::contract_rules::{RuleSeverityFilter, filter_rules};
use idle_theme_studio::views::icons_detail::filter_icons;
use idle_theme_studio::{
    STUDIO_CSS, StudioBootContext, StudioPersistedState, StudioState, save_persisted_state,
};

#[derive(Default)]
struct StudioStyleTracker {
    style_writes: usize,
    replacements: usize,
    saw_toast_text: bool,
}

impl StudioStyleTracker {
    fn clear(&mut self) {
        self.style_writes = 0;
        self.replacements = 0;
        self.saw_toast_text = false;
    }
}

impl WriteMutations for StudioStyleTracker {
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
        if value.contains("--it-bg-canvas:")
            || value.contains(".studio-workspace")
            || value.len() > 10_000
        {
            self.style_writes += 1;
        }
        if value.contains("Perf toast") {
            self.saw_toast_text = true;
        }
    }
    fn create_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_node(&mut self, _: ElementId) {}
    fn push_root(&mut self, _: ElementId) {}
}

#[derive(Props, Clone)]
struct StudioHarnessProps {
    capture: Rc<RefCell<Option<Signal<StudioState>>>>,
}

impl PartialEq for StudioHarnessProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.capture, &other.capture)
    }
}

#[derive(Clone)]
struct Slice(ThemeConfig, ThemeRegistry);

impl PartialEq for Slice {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0 && self.1.custom_themes() == other.1.custom_themes()
    }
}

#[component]
fn StudioHarness(props: StudioHarnessProps) -> Element {
    let state = use_signal(|| StudioState::from_boot(StudioBootContext::default()));
    use_hook(|| {
        if let Ok(mut slot) = props.capture.try_borrow_mut() {
            *slot = Some(state);
        }
    });
    let slice = use_memo(move || {
        let st = state.read();
        Slice(st.config.clone(), st.registry.clone())
    });
    let Slice(cfg, reg) = slice.read().clone();

    rsx! {
        ItThemeProvider {
            config: cfg,
            registry: reg,
            theme_label_overrides: BTreeMap::new(),
            div { class: "studio-workspace",
                style { id: "studio-ui", "{STUDIO_CSS}" }
                ItAppShell {
                    topbar: rsx! { StudioTopBar { state } },
                    sidebar: rsx! { StudioSidebar { state } },
                    footer: rsx! { StudioStatusFooter { state } },
                    div { "content" }
                }
                StudioOverlays { state }
            }
        }
    }
}

fn temp_file(label: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("idle-theme-studio-perf-{label}-{n}.json"))
}

#[test]
fn studio_workbench_toast_update_does_not_rewrite_stylesheets() {
    let capture = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        StudioHarness,
        StudioHarnessProps {
            capture: Rc::clone(&capture),
        },
    );
    let mut tracker = StudioStyleTracker::default();
    dom.rebuild(&mut tracker);

    let mut state = capture.borrow().expect("state signal captured");
    tracker.clear();
    dom.in_runtime(|| {
        state
            .write()
            .push_toast(ItAlertTone::Info, "Perf toast", Some("Body".to_string()));
    });
    dom.render_immediate(&mut tracker);
    assert_eq!(
        tracker.style_writes, 0,
        "toast must not rewrite stylesheets"
    );
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("Perf toast"));
}

#[test]
fn filter_icons_rules_and_artifact_excerpt_match_edge_cases() {
    let all = filter_icons("", None, None);
    assert!(!all.is_empty());
    let upper = filter_icons("SETTINGS", Some(IconCategory::Nav), None);
    let lower = filter_icons("settings", Some(IconCategory::Nav), None);
    assert_eq!(upper.len(), lower.len());
    assert!(!upper.is_empty());
    let by_group = filter_icons("", None, Some(IconGroup::ALL[0]));
    assert!(!by_group.is_empty());

    let rules_all = filter_rules("", RuleSeverityFilter::All);
    assert_eq!(rules_all.len(), 23);
    let rules_upper = filter_rules("TOOLTIP", RuleSeverityFilter::All);
    let rules_lower = filter_rules("tooltip", RuleSeverityFilter::All);
    assert_eq!(rules_upper, rules_lower);
    assert!(!rules_upper.is_empty());

    let short = "line1\nline2";
    assert_eq!(artifact_excerpt(short, 5), short);
    assert_eq!(artifact_excerpt(short, 2), short);
    let long = "a\nb\nc\nd\ne";
    let exc = artifact_excerpt(long, 2);
    assert!(exc.starts_with("a\nb\n... (3 more lines;"));

    let snap = build_live_contract_snapshot();
    assert!(!snap.artifacts.is_empty());
    assert!(snap.wcag.failures.is_empty());
}

#[test]
fn studio_state_noop_setters_skip_disk_writes() {
    let path = temp_file("noop");
    let initial = StudioPersistedState::default();
    save_persisted_state(&path, &initial).expect("seed state");

    let mut state = StudioState::from_boot(StudioBootContext {
        initial,
        state_path: Some(path.clone()),
        persist_enabled: true,
        startup_notice: None,
    });
    fs::remove_file(&path).expect("remove seed");

    let cur_view = state.active_view;
    let cur_density = state.config.density;
    let cur_glass = state.config.glass;
    let cur_motion = state.simulate_reduced_motion;
    let cur_trans = state.simulate_reduced_transparency;
    let cur_swatch = state.config.accent_swatch_id.clone();
    let cur_override = state.config.vibe.accent_override;

    state.set_active_view(cur_view);
    state.set_density(cur_density);
    state.set_glass(cur_glass);
    state.set_reduced_motion(cur_motion);
    state.set_reduced_transparency(cur_trans);
    if cur_override.is_none() {
        state.set_accent_swatch(cur_swatch);
    }
    state.set_accent_override(cur_override);
    assert!(!path.exists(), "no-op setters must not trigger disk writes");

    let next_density = if cur_density == Density::Compact {
        Density::Comfortable
    } else {
        Density::Compact
    };
    state.set_density(next_density);
    assert!(path.exists(), "real change must persist to disk");
    let _ = fs::remove_file(&path);
}
