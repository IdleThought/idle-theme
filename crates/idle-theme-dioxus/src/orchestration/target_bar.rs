//! Unified composer target bar (`ItComposerTargetBar`) with accent-keyed segmented switcher.

use std::collections::BTreeMap;
use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::icon::ItIcon;
use crate::orchestration::dual_workspace::ItPaneAccent;
use crate::util::{RovingMove, bool_attr, focus_mounted, join_classes, roving_next_index};

/// One selectable routing target displayed inside [`ItComposerTargetBar`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItComposerTargetOption {
    /// Stable routing target identifier.
    pub id: String,
    /// Visible target label (e.g. `"Planner Chat"` or `"Autonomous Loop"`).
    pub label: String,
    /// Optional concise suffix shown on the active target pill.
    pub detail: Option<String>,
    /// Optional leading canonical icon.
    pub icon: Option<IconId>,
    /// Accent color channel matching the target pane.
    pub accent: ItPaneAccent,
    /// Disables selection when `true`.
    pub disabled: bool,
}

impl ItComposerTargetOption {
    /// Creates an enabled composer target option using the primary accent channel.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: None,
            icon: None,
            accent: ItPaneAccent::Primary,
            disabled: false,
        }
    }
}

/// Computes the next enabled target ID for Arrow/Home/End roving keyboard navigation.
#[must_use]
pub fn next_enabled_target_id(
    options: &[ItComposerTargetOption],
    current_id: &str,
    key: &Key,
) -> Option<String> {
    let mv = match key {
        Key::ArrowRight | Key::ArrowDown => RovingMove::Next,
        Key::ArrowLeft | Key::ArrowUp => RovingMove::Prev,
        Key::Home => RovingMove::First,
        Key::End => RovingMove::Last,
        _ => return None,
    };
    let current_idx = options.iter().position(|o| o.id == current_id);
    let next_idx = roving_next_index(options, current_idx, mv, |o| o.disabled)?;
    options.get(next_idx).map(|o| o.id.clone())
}

/// High-contrast bar sitting above the prompt composer showing who will receive the next message.
#[component]
pub fn ItComposerTargetBar(
    options: Vec<ItComposerTargetOption>,
    #[props(into)] active_id: String,
    #[props(default = "Sending to".to_string(), into)] prefix_label: String,
    #[props(default = "Composer target".to_string(), into)] aria_label: String,
    #[props(optional)] on_select: Option<EventHandler<String>>,
    #[props(optional)] trailing: Option<Element>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let active_opt = options
        .iter()
        .find(|o| o.id == active_id)
        .or_else(|| options.first());
    let active_accent = active_opt.map(|o| o.accent).unwrap_or_default();
    let bar_cls = join_classes(
        &["it-composer-target-bar", active_accent.class_name()],
        class.as_deref(),
    );
    let pill_cls = join_classes(&["it-target-pill", active_accent.class_name()], None);
    let tab_stop_idx = options
        .iter()
        .position(|o| o.id == active_id && !o.disabled)
        .or_else(|| options.iter().position(|o| !o.disabled));
    let nav_opts = options.clone();
    let mut mounted = use_signal(BTreeMap::<String, Rc<MountedData>>::new);

    rsx! {
        div { class: "{bar_cls}", role: "group", aria_label: "{aria_label}",
            if let Some(opt) = active_opt {
                span { class: "{pill_cls}",
                    if let Some(icon_id) = opt.icon {
                        ItIcon { id: icon_id, size: IconSize::Xs }
                    }
                    span { class: "it-target-pill-label", "{prefix_label}:" }
                    strong { "{opt.label}" }
                    if let Some(ref detail) = opt.detail {
                        span { class: "it-target-pill-detail", "{detail}" }
                    }
                }
            }
            if options.len() > 1 {
                div {
                    class: "it-segmented is-sm it-target-switcher",
                    role: "radiogroup",
                    aria_label: "Switch composer target",
                    for (idx, opt) in options.into_iter().enumerate() {
                        {
                            let is_active = opt.id == active_id;
                            let is_stop = tab_stop_idx == Some(idx);
                            let btn_cls = join_classes(
                                &[
                                    "it-segmented-btn",
                                    opt.accent.class_name(),
                                    if is_active { "is-active" } else { "" },
                                ],
                                None,
                            );
                            let id_cb = opt.id.clone();
                            let id_key = opt.id.clone();
                            let id_mount = opt.id.clone();
                            let opts_key = nav_opts.clone();
                            rsx! {
                                button {
                                    key: "{opt.id}",
                                    r#type: "button",
                                    role: "radio",
                                    class: "{btn_cls}",
                                    aria_checked: bool_attr(is_active),
                                    aria_disabled: opt.disabled.then_some("true"),
                                    tabindex: if is_stop { "0" } else { "-1" },
                                    disabled: opt.disabled,
                                    onmounted: move |evt| {
                                        if let Ok(mut map) = mounted.try_write() {
                                            map.insert(id_mount.clone(), evt.data());
                                        }
                                    },
                                    onkeydown: move |evt| {
                                        if let Some(next_id) =
                                            next_enabled_target_id(&opts_key, &id_key, &evt.key())
                                        {
                                            evt.prevent_default();
                                            if let Some(handler) = &on_select {
                                                handler.call(next_id.clone());
                                            }
                                            if let Some(el) = mounted
                                                .try_peek()
                                                .ok()
                                                .and_then(|m| m.get(&next_id).cloned())
                                            {
                                                focus_mounted(el);
                                            }
                                        }
                                    },
                                    onclick: move |_| {
                                        if !opt.disabled && let Some(handler) = &on_select {
                                            handler.call(id_cb.clone());
                                        }
                                    },
                                    if let Some(icon_id) = opt.icon {
                                        ItIcon { id: icon_id, size: IconSize::Xs }
                                    }
                                    span { "{opt.label}" }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(trail_el) = trailing {
                {trail_el}
            }
        }
    }
}
