//! Multiline textarea primitive with optional generation-synced uncontrolled DOM mode.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::forms::ItFieldContext;
use crate::util::{bool_attr, focus_mounted, join_classes};

/// Tracks generation-synced uncontrolled state for `ItTextarea` and `ItInput`.
///
/// When `reset_gen` is `Some(gen)`, the DOM owns its live text and cursor across sibling
/// re-renders and only resets when `gen` changes. Focus is restored after a keyed remount
/// if the control held focus immediately before `reset_gen` changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GenerationSyncState {
    last_gen: Option<u64>,
    synced_value: String,
    focused: bool,
    restore_focus_on_mount: bool,
}

impl GenerationSyncState {
    /// Initializes sync state from the initial `reset_gen` and value.
    pub(crate) fn new(reset_gen: Option<u64>, initial_value: String) -> Self {
        Self {
            last_gen: reset_gen,
            synced_value: initial_value,
            focused: false,
            restore_focus_on_mount: false,
        }
    }

    /// Synchronizes state with the latest props, returning `Some((gen, value))` in
    /// generation-synced mode or `None` for backwards-compatible controlled mode.
    pub(crate) fn sync(
        &mut self,
        reset_gen: Option<u64>,
        incoming_value: &str,
    ) -> Option<(u64, String)> {
        let Some(gen_id) = reset_gen else {
            self.last_gen = None;
            self.restore_focus_on_mount = false;
            return None;
        };
        if self.last_gen != Some(gen_id) {
            self.restore_focus_on_mount = self.last_gen.is_some() && self.focused;
            self.last_gen = Some(gen_id);
            self.synced_value.clear();
            self.synced_value.push_str(incoming_value);
        }
        Some((gen_id, self.synced_value.clone()))
    }

    /// Records whether the underlying DOM control currently holds focus.
    pub(crate) fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }

    /// Consumes a pending post-remount focus restoration flag.
    pub(crate) fn take_restore_focus(&mut self) -> bool {
        let pending = self.restore_focus_on_mount;
        self.restore_focus_on_mount = false;
        pending
    }
}

/// Hook managing [`GenerationSyncState`] without adding extra signal subscriptions.
pub(crate) fn use_generation_sync(
    reset_gen: Option<u64>,
    value: &str,
) -> (Rc<RefCell<GenerationSyncState>>, Option<(u64, String)>) {
    let state = use_hook(|| {
        Rc::new(RefCell::new(GenerationSyncState::new(
            reset_gen,
            value.to_string(),
        )))
    });
    let synced = match state.try_borrow_mut() {
        Ok(mut guard) => guard.sync(reset_gen, value),
        Err(_) => reset_gen.map(|gen_id| (gen_id, value.to_string())),
    };
    (state, synced)
}

pub(crate) fn on_synced_mount(
    state: &Rc<RefCell<GenerationSyncState>>,
    evt: MountedEvent,
    on_mount: &Option<EventHandler<MountedEvent>>,
) {
    if let Ok(mut st) = state.try_borrow_mut()
        && st.take_restore_focus()
    {
        focus_mounted(evt.data());
    }
    if let Some(handler) = on_mount {
        handler.call(evt);
    }
}

pub(crate) fn on_synced_focus(state: &Rc<RefCell<GenerationSyncState>>, focused: bool) {
    if let Ok(mut st) = state.try_borrow_mut() {
        st.set_focused(focused);
    }
}

/// Canonical multiline textarea control matching `.it-input` borders and error states.
///
/// Pass `reset_gen: Some(gen)` to enable uncontrolled, generation-synced mode so WebView2
/// keeps ownership of the live DOM text and cursor during typing and sibling re-renders,
/// only pushing `value` back into the DOM when `reset_gen` changes. Omit `reset_gen` for
/// backwards-compatible controlled mode.
#[component]
pub fn ItTextarea(
    #[props(default, into)] value: String,
    #[props(optional)] reset_gen: Option<u64>,
    #[props(optional, into)] placeholder: Option<String>,
    #[props(optional, into)] id: Option<String>,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional, into)] aria_describedby: Option<String>,
    #[props(default)] required: bool,
    #[props(optional, into)] error: Option<String>,
    #[props(optional)] rows: Option<usize>,
    #[props(default = Some(true), into)] spellcheck: Option<bool>,
    #[props(default)] disabled: bool,
    #[props(default)] readonly: bool,
    #[props(optional)] oninput: Option<EventHandler<FormEvent>>,
    #[props(optional)] onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(optional)] on_mount: Option<EventHandler<MountedEvent>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let field_ctx = try_use_context::<ItFieldContext>();
    let resolved_id = id.or_else(|| field_ctx.as_ref().map(|c| c.control_id.clone()));
    let is_invalid = error.is_some() || field_ctx.as_ref().is_some_and(|c| c.invalid);
    let is_required = required || field_ctx.as_ref().is_some_and(|c| c.required);
    let err_cls = if is_invalid { "is-error" } else { "" };
    let classes = join_classes(&["it-textarea", err_cls], class.as_deref());
    let err_id = resolved_id
        .as_deref()
        .filter(|_| error.is_some())
        .map(|s| format!("{s}-error"));
    let described_by = aria_describedby
        .or_else(|| err_id.clone())
        .or_else(|| field_ctx.as_ref().and_then(|c| c.described_by.clone()));
    let aria_invalid = is_invalid.then_some("true");
    let (sync_state, synced) = use_generation_sync(reset_gen, &value);

    let field = if let Some((sync_gen, synced_value)) = synced {
        rsx! {
            for gen_key in [sync_gen] {
                {
                    let sync_mount = Rc::clone(&sync_state);
                    let sync_focus = Rc::clone(&sync_state);
                    let sync_blur = Rc::clone(&sync_state);
                    rsx! {
                        textarea {
                            key: "it-textarea-{gen_key}",
                            id: resolved_id.clone(),
                            class: "{classes}",
                            "data-it-reset-gen": "{gen_key}",
                            placeholder: placeholder.clone(),
                            required: is_required,
                            aria_label: aria_label.clone(),
                            aria_required: is_required.then_some("true"),
                            aria_invalid: aria_invalid,
                            aria_describedby: described_by.clone(),
                            rows: rows,
                            spellcheck: spellcheck.map(bool_attr),
                            disabled: disabled,
                            readonly: readonly,
                            onmounted: move |evt| on_synced_mount(&sync_mount, evt, &on_mount),
                            onfocus: move |_| on_synced_focus(&sync_focus, true),
                            onblur: move |_| on_synced_focus(&sync_blur, false),
                            oninput: move |evt| {
                                if let Some(handler) = &oninput {
                                    handler.call(evt);
                                }
                            },
                            onkeydown: move |evt| {
                                if let Some(handler) = &onkeydown {
                                    handler.call(evt);
                                }
                            },
                            "{synced_value}"
                        }
                    }
                }
            }
        }
    } else {
        rsx! {
            textarea {
                id: resolved_id,
                class: "{classes}",
                value: "{value}",
                placeholder: placeholder,
                required: is_required,
                aria_label: aria_label,
                aria_required: is_required.then_some("true"),
                aria_invalid: aria_invalid,
                aria_describedby: described_by,
                rows: rows,
                spellcheck: spellcheck.map(bool_attr),
                disabled: disabled,
                readonly: readonly,
                onmounted: move |evt| {
                    if let Some(handler) = &on_mount {
                        handler.call(evt);
                    }
                },
                oninput: move |evt| {
                    if let Some(handler) = &oninput {
                        handler.call(evt);
                    }
                },
                onkeydown: move |evt| {
                    if let Some(handler) = &onkeydown {
                        handler.call(evt);
                    }
                },
            }
        }
    };

    if error.is_none() {
        return field;
    }

    rsx! {
        div {
            {field}
            if let Some(err_msg) = error {
                p { id: err_id, class: "it-input-error", "{err_msg}" }
            }
        }
    }
}
