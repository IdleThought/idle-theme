//! Category C (Part 1B) — Toggle switch, checkbox, radio group, and radio card controls.

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::icon::ItIcon;
use crate::overlays::ItTooltipPlacement;
use crate::tooltip::wrap_optional_tooltip;
use crate::util::{bool_attr, join_classes};

/// Accessible pill toggle switch (`role="switch"`).
#[component]
pub fn ItSwitch(
    #[props(default)] checked: bool,
    #[props(into)] label: String,
    #[props(optional, into)] description: Option<String>,
    #[props(default)] disabled: bool,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional)] on_toggle: Option<EventHandler<bool>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let checked_cls = if checked { "is-checked" } else { "" };
    let classes = join_classes(&["it-switch", checked_cls], class.as_deref());
    let control = rsx! {
        button {
            r#type: "button",
            role: "switch",
            class: "{classes}",
            aria_checked: bool_attr(checked),
            aria_disabled: disabled.then_some("true"),
            disabled: disabled,
            onclick: move |_| {
                if !disabled && let Some(handler) = &on_toggle {
                    handler.call(!checked);
                }
            },
            span { class: "it-switch-track",
                span { class: "it-switch-thumb" }
            }
            span {
                span { class: "it-switch-label", "{label}" }
                if let Some(desc) = description {
                    span { class: "it-switch-desc", "{desc}" }
                }
            }
        }
    };
    wrap_optional_tooltip(
        tooltip,
        tooltip_placement,
        tooltip_multiline,
        false,
        control,
    )
}

/// Skinned native checkbox with checked and indeterminate visual states.
#[component]
pub fn ItCheckbox(
    #[props(into)] label: String,
    #[props(default)] checked: bool,
    #[props(default)] indeterminate: bool,
    #[props(default)] disabled: bool,
    #[props(optional, into)] tooltip: Option<String>,
    #[props(default)] tooltip_placement: ItTooltipPlacement,
    #[props(default)] tooltip_multiline: bool,
    #[props(optional)] onchange: Option<EventHandler<FormEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let disabled_cls = if disabled { "is-disabled" } else { "" };
    let classes = join_classes(&["it-checkbox", disabled_cls], class.as_deref());
    let aria_checked = if indeterminate {
        "mixed"
    } else {
        bool_attr(checked)
    };
    let control = rsx! {
        label { class: "{classes}",
            input {
                r#type: "checkbox",
                class: "it-checkbox-input",
                checked: checked,
                disabled: disabled,
                aria_checked: aria_checked,
                onchange: move |evt| {
                    if let Some(handler) = &onchange {
                        handler.call(evt);
                    }
                },
            }
            span { class: "it-checkbox-box", aria_hidden: "true",
                if indeterminate {
                    ItIcon { id: IconId::Minus, size: IconSize::Xs }
                } else if checked {
                    ItIcon { id: IconId::Check, size: IconSize::Xs }
                }
            }
            span { "{label}" }
        }
    };
    wrap_optional_tooltip(
        tooltip,
        tooltip_placement,
        tooltip_multiline,
        false,
        control,
    )
}

/// Vertical radiogroup container for [`ItRadioCard`] choices.
#[component]
pub fn ItRadioGroup(
    #[props(default = "Options".to_string(), into)] aria_label: String,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let classes = join_classes(&["it-radio-group"], class.as_deref());
    let _rg_ctx = use_context_provider(ItRadioGroupCtx::new);
    rsx! {
        div {
            class: "{classes}",
            role: "radiogroup",
            aria_label: "{aria_label}",
            {children}
        }
    }
}

#[derive(Clone, Copy)]
struct ItRadioGroupCtx {
    items: Signal<Vec<(u64, std::rc::Rc<MountedData>, bool)>>,
    active_id: Signal<Option<u64>>,
}

impl ItRadioGroupCtx {
    fn new() -> Self {
        Self {
            items: Signal::new(Vec::new()),
            active_id: Signal::new(None),
        }
    }
    fn register(&mut self, id: u64, el: std::rc::Rc<MountedData>, disabled: bool, selected: bool) {
        if let Ok(mut list) = self.items.try_write() {
            if let Some(e) = list.iter_mut().find(|x| x.0 == id) {
                *e = (id, el, disabled);
            } else {
                list.push((id, el, disabled));
            }
        }
        if selected
            && !disabled
            && let Ok(mut a) = self.active_id.try_write()
        {
            *a = Some(id);
        }
    }
    fn unregister(&mut self, id: u64) {
        if let Ok(mut list) = self.items.try_write() {
            list.retain(|x| x.0 != id);
        }
    }
    fn move_focus(&mut self, current: u64, mv: crate::util::RovingMove) {
        let next = self.items.try_peek().ok().and_then(|list| {
            let idx = list.iter().position(|x| x.0 == current);
            let n = crate::util::roving_next_index(&list, idx, mv, |x| x.2)?;
            list.get(n).map(|x| (x.0, x.1.clone()))
        });
        if let Some((nid, el)) = next {
            if let Ok(mut a) = self.active_id.try_write() {
                *a = Some(nid);
            }
            crate::util::focus_mounted(el);
        }
    }
    fn is_tab_stop(&self, id: u64, selected: bool, disabled: bool) -> bool {
        if disabled {
            return false;
        }
        if selected {
            return true;
        }
        let active = self.active_id.try_peek().ok().and_then(|g| *g);
        if let Some(aid) = active {
            return aid == id;
        }
        self.items
            .try_peek()
            .ok()
            .and_then(|l| l.iter().find(|x| !x.2).map(|x| x.0))
            .unwrap_or(id)
            == id
    }
}

/// Selectable radio card option used inside [`ItRadioGroup`] with roving tabindex navigation.
#[component]
pub fn ItRadioCard(
    #[props(default)] selected: bool,
    #[props(into)] heading: String,
    #[props(optional, into)] description: Option<String>,
    #[props(optional)] badge: Option<Element>,
    #[props(default)] disabled: bool,
    #[props(optional)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let radio_id = use_hook(|| {
        static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    });
    let rg_ctx = try_use_context::<ItRadioGroupCtx>();
    use_drop(move || {
        if let Some(mut ctx) = rg_ctx {
            ctx.unregister(radio_id);
        }
    });
    let tab_stop = rg_ctx.is_none_or(|c| c.is_tab_stop(radio_id, selected, disabled));
    let selected_cls = if selected { "is-selected" } else { "" };
    let locked_cls = if disabled { "is-locked" } else { "" };
    let classes = join_classes(
        &["it-radio-card", selected_cls, locked_cls],
        class.as_deref(),
    );
    rsx! {
        button {
            r#type: "button",
            role: "radio",
            class: "{classes}",
            aria_checked: bool_attr(selected),
            aria_disabled: disabled.then_some("true"),
            tabindex: if tab_stop { "0" } else { "-1" },
            disabled: disabled,
            onmounted: move |evt| {
                if let Some(mut ctx) = rg_ctx { ctx.register(radio_id, evt.data(), disabled, selected); }
            },
            onkeydown: move |evt| {
                let mv = match evt.key() {
                    Key::ArrowDown | Key::ArrowRight => Some(crate::util::RovingMove::Next),
                    Key::ArrowUp | Key::ArrowLeft => Some(crate::util::RovingMove::Prev),
                    Key::Home => Some(crate::util::RovingMove::First),
                    Key::End => Some(crate::util::RovingMove::Last),
                    _ => None,
                };
                if let (Some(m), Some(mut ctx)) = (mv, rg_ctx) {
                    evt.prevent_default();
                    ctx.move_focus(radio_id, m);
                }
            },
            onclick: move |evt| {
                if !disabled && let Some(handler) = &onclick {
                    handler.call(evt);
                }
            },
            div { class: "it-card-head",
                span { class: "it-card-title", "{heading}" }
                if let Some(badge_el) = badge {
                    {badge_el}
                }
            }
            if let Some(desc) = description {
                span { class: "it-panel-desc", "{desc}" }
            }
        }
    }
}
