//! SSR and mutation-level tests for generation-synced inputs, `ItThinkingBlock`,
//! compact workspace status bar, and `ItDeliveryReceipt`.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use dioxus::core::{AttributeValue, ElementId, Template, WriteMutations};
use dioxus::prelude::*;
use idle_theme_core::{AppearanceMode, Density, GlassIntensity, ThemeConfig};
use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES};
use idle_theme_dioxus::*;

#[derive(Default)]
struct MutationLog {
    set_value_attrs: Vec<String>,
    set_initial_values: Vec<String>,
    set_reset_gens: Vec<String>,
    set_texts: Vec<String>,
    replacements: usize,
}

impl MutationLog {
    fn clear(&mut self) {
        self.set_value_attrs.clear();
        self.set_initial_values.clear();
        self.set_reset_gens.clear();
        self.set_texts.clear();
        self.replacements = 0;
    }

    fn fmt_attr(value: &AttributeValue) -> String {
        match value {
            AttributeValue::Text(s) => s.clone(),
            AttributeValue::Float(f) => f.to_string(),
            AttributeValue::Int(i) => i.to_string(),
            AttributeValue::Bool(b) => b.to_string(),
            _ => "<other>".to_string(),
        }
    }
}

impl WriteMutations for MutationLog {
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
        name: &'static str,
        _: Option<&'static str>,
        value: &AttributeValue,
        _: ElementId,
    ) {
        match name {
            "value" => self.set_value_attrs.push(Self::fmt_attr(value)),
            "initial_value" => self.set_initial_values.push(Self::fmt_attr(value)),
            "data-it-reset-gen" => self.set_reset_gens.push(Self::fmt_attr(value)),
            _ => {}
        }
    }
    fn set_node_text(&mut self, value: &str, _: ElementId) {
        self.set_texts.push(value.to_string());
    }
    fn create_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_event_listener(&mut self, _: &'static str, _: ElementId) {}
    fn remove_node(&mut self, _: ElementId) {}
    fn push_root(&mut self, _: ElementId) {}
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HarnessKind {
    TextareaSynced,
    TextareaControlled,
    InputSynced,
    InputControlled,
    ComposerSynced,
}

#[derive(Clone)]
struct HarnessSignals {
    draft: Signal<String>,
    reset_gen: Signal<u64>,
    tick: Signal<u64>,
}

impl PartialEq for HarnessSignals {
    fn eq(&self, other: &Self) -> bool {
        self.draft == other.draft && self.reset_gen == other.reset_gen && self.tick == other.tick
    }
}

#[derive(Props, Clone)]
struct SyncHarnessProps {
    control: Rc<RefCell<Option<HarnessSignals>>>,
    kind: HarnessKind,
    initial: String,
}

impl PartialEq for SyncHarnessProps {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.control, &other.control)
            && self.kind == other.kind
            && self.initial == other.initial
    }
}

#[component]
fn SyncHarness(props: SyncHarnessProps) -> Element {
    let initial = props.initial.clone();
    let draft = use_signal(move || initial);
    let reset_gen = use_signal(|| 0u64);
    let tick = use_signal(|| 0u64);
    use_hook(|| {
        if let Ok(mut slot) = props.control.try_borrow_mut() {
            *slot = Some(HarnessSignals {
                draft,
                reset_gen,
                tick,
            });
        }
    });
    let current_draft = draft.read().clone();
    let current_gen = *reset_gen.read();
    let current_tick = *tick.read();

    rsx! {
        div {
            span { class: "it-num", "tick-{current_tick}" }
            match props.kind {
                HarnessKind::TextareaSynced => rsx! {
                    ItTextarea {
                        id: "ta-sync".to_string(),
                        value: current_draft,
                        reset_gen: current_gen,
                        aria_label: "Synced textarea".to_string(),
                    }
                },
                HarnessKind::TextareaControlled => rsx! {
                    ItTextarea {
                        id: "ta-ctrl".to_string(),
                        value: current_draft,
                        aria_label: "Controlled textarea".to_string(),
                    }
                },
                HarnessKind::InputSynced => rsx! {
                    ItInput {
                        id: "in-sync".to_string(),
                        value: current_draft,
                        reset_gen: current_gen,
                        aria_label: "Synced input".to_string(),
                    }
                },
                HarnessKind::InputControlled => rsx! {
                    ItInput {
                        id: "in-ctrl".to_string(),
                        value: current_draft,
                        aria_label: "Controlled input".to_string(),
                    }
                },
                HarnessKind::ComposerSynced => rsx! {
                    ItPromptComposer {
                        value: current_draft,
                        reset_gen: current_gen,
                    }
                },
            }
        }
    }
}

fn new_harness(
    kind: HarnessKind,
    initial: &str,
) -> (VirtualDom, Rc<RefCell<Option<HarnessSignals>>>, MutationLog) {
    let control = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new_with_props(
        SyncHarness,
        SyncHarnessProps {
            control: Rc::clone(&control),
            kind,
            initial: initial.to_string(),
        },
    );
    let mut log = MutationLog::default();
    dom.rebuild(&mut log);
    (dom, control, log)
}

fn strip_style_blocks(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<style") {
        out.push_str(&rest[..start]);
        if let Some(end_rel) = rest[start..].find("</style>") {
            rest = &rest[start + end_rel + "</style>".len()..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn assert_html_contract(label: &str, html: &str) {
    let body = strip_style_blocks(html);
    assert!(!body.contains(" title="), "{label}: native title= found");
    assert!(!body.contains("<title"), "{label}: native <title> found");
    assert!(
        !body.contains("backdrop-filter"),
        "{label}: Plane 1 primitives must not emit backdrop-filter"
    );
    let defined: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    let mut rest = body.as_str();
    while let Some(pos) = rest.find("class=\"") {
        let after = &rest[pos + "class=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        for tok in after[..end].split_whitespace() {
            if tok.starts_with("it-") {
                assert!(
                    defined.contains(tok),
                    "{label}: unregistered class '.{tok}'"
                );
                let sel = format!(".{tok}");
                assert!(
                    BASE_BUNDLE_CSS.contains(&sel),
                    "{label}: class '.{tok}' missing from BASE_BUNDLE_CSS"
                );
            }
        }
        rest = &after[end + 1..];
    }
    let mut srest = body.as_str();
    while let Some(pos) = srest.find("style=\"") {
        let after = &srest[pos + "style=\"".len()..];
        let Some(end) = after.find('"') else {
            break;
        };
        assert!(
            !after[..end].to_ascii_lowercase().contains("px"),
            "{label}: inline px style found: {}",
            &after[..end]
        );
        srest = &after[end + 1..];
    }
}

#[test]
fn textarea_reset_gen_avoids_dom_overwrite_until_generation_changes() {
    let (mut dom, control, _) = new_harness(HarnessKind::TextareaSynced, "Initial");
    let initial_html = dioxus_ssr::render(&dom);
    assert!(initial_html.contains("data-it-reset-gen=\"0\""));
    assert!(initial_html.contains(">Initial</textarea>"));
    assert!(!initial_html.contains(" value=\"Initial\""));
    assert!(!initial_html.contains("<div><textarea"));

    let mut signals = control.borrow().clone().expect("signals initialized");
    dom.in_runtime(|| {
        signals.draft.set("Initial typed".to_string());
        signals.tick.set(1);
    });
    let mut log = MutationLog::default();
    dom.render_immediate(&mut log);
    assert!(log.set_value_attrs.is_empty(), "must not set value attr");
    assert_eq!(log.replacements, 0, "must not remount textarea on tick");
    assert!(
        !log.set_texts.iter().any(|t| t.contains("Initial typed")),
        "must not push typed draft back to DOM text: {:?}",
        log.set_texts
    );
    assert!(
        log.set_texts.iter().any(|t| t == "tick-1"),
        "sibling tick should still update"
    );

    // Incrementing reset_gen with empty draft cleanly resets DOM even after typing.
    dom.in_runtime(|| {
        signals.draft.set(String::new());
        signals.reset_gen.set(1);
    });
    log.clear();
    dom.render_immediate(&mut log);
    assert!(log.replacements > 0, "reset_gen bump must remount textarea");
    let cleared_html = dioxus_ssr::render(&dom);
    assert!(cleared_html.contains("data-it-reset-gen=\"1\""));
    assert!(cleared_html.contains("></textarea>"));

    // Incrementing reset_gen again inserts a programmatic template value.
    dom.in_runtime(|| {
        signals.draft.set("Inserted template".to_string());
        signals.reset_gen.set(2);
    });
    log.clear();
    dom.render_immediate(&mut log);
    assert!(log.replacements > 0);
    let inserted_html = dioxus_ssr::render(&dom);
    assert!(inserted_html.contains("data-it-reset-gen=\"2\""));
    assert!(inserted_html.contains(">Inserted template</textarea>"));
}

#[test]
fn textarea_controlled_mode_remains_backwards_compatible() {
    let (mut dom, control, _) = new_harness(HarnessKind::TextareaControlled, "Start");
    let initial_html = dioxus_ssr::render(&dom);
    assert!(initial_html.contains("value=\"Start\""));
    assert!(!initial_html.contains("data-it-reset-gen"));

    let mut signals = control.borrow().clone().expect("signals initialized");
    dom.in_runtime(|| {
        signals.draft.set("Updated".to_string());
    });
    let mut log = MutationLog::default();
    dom.render_immediate(&mut log);
    assert!(
        log.set_value_attrs.iter().any(|v| v == "Updated"),
        "controlled ItTextarea must keep pushing value attr: {:?}",
        log.set_value_attrs
    );
}

#[test]
fn input_and_composer_reset_gen_modes_preserve_dom_and_backwards_compat() {
    // Synced ItInput: zero volatile value overwrites on sibling tick / draft edits.
    let (mut dom, control, _) = new_harness(HarnessKind::InputSynced, "Seed");
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("data-it-reset-gen=\"0\""));
    assert!(!html.contains(" value=\"Seed\""));

    let mut signals = control.borrow().clone().expect("signals initialized");
    dom.in_runtime(|| {
        signals.draft.set("Seed typed".to_string());
        signals.tick.set(1);
    });
    let mut log = MutationLog::default();
    dom.render_immediate(&mut log);
    assert!(log.set_value_attrs.is_empty());
    assert!(log.set_initial_values.is_empty());
    assert_eq!(log.replacements, 0);

    dom.in_runtime(|| {
        signals.draft.set(String::new());
        signals.reset_gen.set(1);
    });
    log.clear();
    dom.render_immediate(&mut log);
    assert!(log.replacements > 0);
    assert!(dioxus_ssr::render(&dom).contains("data-it-reset-gen=\"1\""));

    // Controlled ItInput: backwards-compatible value attr updates.
    let (mut cdom, ccontrol, _) = new_harness(HarnessKind::InputControlled, "One");
    let mut csignals = ccontrol.borrow().clone().expect("signals initialized");
    cdom.in_runtime(|| {
        csignals.draft.set("Two".to_string());
    });
    log.clear();
    cdom.render_immediate(&mut log);
    assert!(log.set_value_attrs.iter().any(|v| v == "Two"));

    // Synced ItPromptComposer forwards reset_gen cleanly to ItTextarea.
    let (mut pdom, pcontrol, _) = new_harness(HarnessKind::ComposerSynced, "Prompt draft");
    let phtml = dioxus_ssr::render(&pdom);
    assert!(phtml.contains("data-it-reset-gen=\"0\""));
    assert!(phtml.contains(">Prompt draft</textarea>"));

    let mut psignals = pcontrol.borrow().clone().expect("signals initialized");
    dom_tick_composer(&mut pdom, &mut psignals, &mut log);
}

fn dom_tick_composer(dom: &mut VirtualDom, signals: &mut HarnessSignals, log: &mut MutationLog) {
    dom.in_runtime(|| {
        signals.draft.set("Prompt draft + typing".to_string());
        signals.tick.set(2);
    });
    log.clear();
    dom.render_immediate(log);
    assert!(log.set_value_attrs.is_empty());
    assert_eq!(log.replacements, 0);

    dom.in_runtime(|| {
        signals.draft.set(String::new());
        signals.reset_gen.set(1);
    });
    log.clear();
    dom.render_immediate(log);
    assert!(log.replacements > 0);
    assert!(dioxus_ssr::render(dom).contains("data-it-reset-gen=\"1\""));
}

#[test]
fn thinking_block_uses_calm_sparkles_icon_across_liquid_oled_aurora_and_light() {
    fn render_thinking(
        theme_id: &str,
        appearance: AppearanceMode,
        glass: GlassIntensity,
    ) -> String {
        let mut cfg = ThemeConfig {
            appearance,
            glass,
            density: Density::Comfortable,
            ..ThemeConfig::default()
        };
        match appearance {
            AppearanceMode::Dark => cfg.active_dark_theme_id = theme_id.to_string(),
            AppearanceMode::Light => cfg.active_light_theme_id = theme_id.to_string(),
            AppearanceMode::FollowWindows => {}
        }
        cfg.vibe.oled_pure_black = theme_id == "oled-stealth";
        let mut dom =
            VirtualDom::new_with_props(ThinkingHarness, ThinkingHarnessProps { config: cfg });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[derive(Props, Clone, PartialEq)]
    struct ThinkingHarnessProps {
        config: ThemeConfig,
    }

    #[component]
    fn ThinkingHarness(props: ThinkingHarnessProps) -> Element {
        rsx! {
            ItThemeProvider { config: props.config,
                ItThinkingBlock {
                    streaming: true,
                    open: true,
                    elapsed_label: "4s".to_string(),
                    token_label: "120 tok".to_string(),
                    p { "Active reasoning step." }
                }
                ItThinkingBlock {
                    streaming: false,
                    elapsed_label: "9s".to_string(),
                    token_label: "310 tok".to_string(),
                    p { "Completed reasoning step." }
                }
            }
        }
    }

    for (label, theme_id, mode, glass) in [
        (
            "liquid-oled",
            "oled-stealth",
            AppearanceMode::Dark,
            GlassIntensity::Liquid,
        ),
        (
            "aurora-liquid",
            "aurora-rose",
            AppearanceMode::Dark,
            GlassIntensity::Liquid,
        ),
        (
            "light-daylight",
            "idle-daylight",
            AppearanceMode::Light,
            GlassIntensity::Crisp,
        ),
    ] {
        let html = render_thinking(theme_id, mode, glass);
        let body = strip_style_blocks(&html);
        assert!(
            body.contains("it-disclosure is-card it-thinking"),
            "{label}: ItThinkingBlock must compose ItDisclosure"
        );
        assert!(
            body.contains("data-it-icon=\"sparkles\""),
            "{label}: missing sparkles icon"
        );
        assert!(
            body.contains("data-it-icon=\"chevron-right\""),
            "{label}: missing chevron-right"
        );
        for banned in [
            "data-it-icon=\"brain\"",
            "data-it-icon=\"info\"",
            "data-it-icon=\"alert-circle\"",
            "data-it-icon=\"alert-triangle\"",
            "is-danger",
            "is-warn",
            "is-error",
        ] {
            assert!(
                !body.contains(banned),
                "{label}: unexpected '{banned}' in ItThinkingBlock"
            );
        }
        assert_eq!(
            body.matches("is-pulse").count(),
            1,
            "{label}: only streaming dot may pulse"
        );
        assert_eq!(
            body.matches("it-badge is-muted").count(),
            2,
            "{label}: token badges stay muted"
        );
        assert_html_contract(label, &html);
    }
}

#[test]
fn compact_status_bar_delivery_receipt_and_badge_pill_contract() {
    fn app() -> Element {
        rsx! {
            ItThemeProvider {
                ItDualAgentWorkspace {
                    status_bar: rsx! {
                        div { class: "it-workspace-status-group",
                            ItDeliveryReceipt {
                                label: "Sent to Cloud Gemini".to_string(),
                                detail: "5/10 media".to_string(),
                                count: "2 turns".to_string(),
                                icon: IconId::Send,
                                tone: ItTone::Safe,
                                tooltip: "Delivered to active endpoint".to_string(),
                            }
                            ItDeliveryReceipt {
                                label: "Brave Mode".to_string(),
                                icon: IconId::Zap,
                                tone: ItTone::Accent,
                                pill: false,
                                live: true,
                            }
                            ItBadge { tone: ItTone::Info, pill: true, numeric: true, "4/8" }
                            ItBadge { tone: ItTone::Accent, pill: true, size: ItBadgeSize::Sm, numeric: true, "1" }
                        }
                        span { class: "it-workspace-status-text", "Single-line status" }
                    },
                    left_header: rsx! {
                        ItAgentPaneHeader {
                            icon: IconId::Sparkles,
                            title: "Planner".to_string(),
                            compact: true,
                        }
                    },
                    left_pane: rsx! { p { "Left" } },
                    right_pane: rsx! {
                        ItTurnStatusBar {
                            status_label: "Streaming response".to_string(),
                            compact: true,
                        }
                    },
                }
            }
        }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    let body = strip_style_blocks(&html);
    for marker in [
        "it-workspace-status-bar",
        "it-workspace-status-group",
        "it-workspace-status-text",
        "it-badge is-safe is-pill it-delivery-receipt",
        "Sent to Cloud Gemini",
        "5/10 media",
        "2 turns",
        "it-badge is-accent it-delivery-receipt",
        "Brave Mode",
        "it-badge is-info it-num is-pill",
        "class=\"it-badge is-accent is-sm it-num is-pill\"><span class=\"it-badge-text\">1</span></span>",
        "it-agent-pane-head is-accent-primary is-compact",
        "it-turn-bar is-compact",
    ] {
        assert!(body.contains(marker), "missing marker: {marker}");
    }
    assert_eq!(
        body.matches("role=\"status\"").count(),
        2,
        "only live ItDeliveryReceipt and ItTurnStatusBar status_label should expose role=status"
    );
    assert_html_contract("compact-bar-receipt", &html);
}
