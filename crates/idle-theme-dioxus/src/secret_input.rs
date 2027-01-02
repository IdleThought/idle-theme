//! Masked secret, webhook URL, and token input primitive (`ItSecretInput`).

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::controls_textarea::{
    GenerationSyncState, on_synced_focus, on_synced_mount, use_generation_sync,
};
use crate::forms::ItFieldContext;
use crate::util::{bool_attr, focus_mounted, join_classes, next_uid};

/// Canonical masked input for webhook URLs, API keys, and tokens with reveal/hide and clear actions.
///
/// Pass `configured_mask` (for example `"Configured (****1234)"`) when a secret is already saved
/// in OS credential storage so callers never have to echo raw secrets into the DOM.
#[component]
pub fn ItSecretInput(
    #[props(default, into)] value: String,
    #[props(optional)] on_input: Option<EventHandler<String>>,
    #[props(optional)] on_clear: Option<EventHandler<()>>,
    #[props(optional, into)] placeholder: Option<String>,
    #[props(optional, into)] configured_mask: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] invalid: bool,
    #[props(optional, into)] error: Option<String>,
    #[props(default)] size: ItButtonSize,
    #[props(optional, into)] class: Option<String>,
    #[props(optional, into)] id: Option<String>,
    #[props(optional, into)] aria_label: Option<String>,
    #[props(optional, into)] aria_describedby: Option<String>,
    #[props(default)] required: bool,
    #[props(default)] readonly: bool,
    #[props(default)] revealed: bool,
    #[props(optional)] reset_gen: Option<u64>,
    #[props(optional)] on_mount: Option<EventHandler<MountedEvent>>,
) -> Element {
    let field_ctx = try_use_context::<ItFieldContext>();
    let fallback_err_id = use_hook(|| next_uid("it-secret-err"));
    let mut revealed_sig = use_signal(|| revealed);
    let input_el = use_signal(|| Option::<Rc<MountedData>>::None);
    let (sync_state, synced) = use_generation_sync(reset_gen, &value);

    let resolved_id = id.or_else(|| field_ctx.as_ref().map(|c| c.control_id.clone()));
    let mask = configured_mask
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let effective_placeholder = mask.map(str::to_string).or(placeholder);
    let err_text = error
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let is_invalid = invalid || err_text.is_some() || field_ctx.as_ref().is_some_and(|c| c.invalid);
    let is_required = required || field_ctx.as_ref().is_some_and(|c| c.required);
    let is_revealed = *revealed_sig.read();
    let show_clear =
        (!value.is_empty() || mask.is_some()) && on_clear.is_some() && !disabled && !readonly;
    let err_id = err_text.as_ref().map(|_| {
        resolved_id
            .as_deref()
            .map_or_else(|| fallback_err_id.clone(), |s| format!("{s}-error"))
    });
    let described_by = aria_describedby
        .or_else(|| err_id.clone())
        .or_else(|| field_ctx.as_ref().and_then(|c| c.described_by.clone()));

    let err_cls = if is_invalid { "is-error" } else { "" };
    let wrap_cls = join_classes(
        &[
            "it-secret-input",
            size.class_name(),
            if mask.is_some() { "is-configured" } else { "" },
            err_cls,
            if disabled { "is-disabled" } else { "" },
            if show_clear { "has-clear" } else { "" },
        ],
        class.as_deref(),
    );
    let input_cls = join_classes(&["it-input", size.class_name(), err_cls], None);

    let cfg = SecretInputAttrs {
        input_type: if is_revealed { "text" } else { "password" },
        id: resolved_id,
        class: input_cls,
        value,
        placeholder: effective_placeholder,
        aria_label,
        aria_describedby: described_by,
        required: is_required,
        invalid: is_invalid,
        disabled,
        readonly,
    };
    let input_node = render_secret_field(cfg, synced, sync_state, input_el, on_input, on_mount);

    let wrap = rsx! {
        div {
            class: "{wrap_cls}",
            "data-it-configured": mask.is_some().then_some("true"),
            "data-it-revealed": bool_attr(is_revealed),
            {input_node}
            div { class: "it-secret-input-actions",
                if show_clear {
                    ItIconButton {
                        icon: IconId::Close,
                        aria_label: "Clear secret".to_string(),
                        size: ItButtonSize::Sm,
                        variant: ItIconButtonVariant::Ghost,
                        onclick: move |_| {
                            if let Some(el) = input_el.try_peek().ok().and_then(|g| g.clone()) {
                                focus_mounted(el);
                            }
                            if let Some(handler) = &on_clear {
                                handler.call(());
                            }
                        },
                    }
                }
                ItIconButton {
                    icon: if is_revealed { IconId::EyeOff } else { IconId::Eye },
                    aria_label: if is_revealed {
                        "Hide secret".to_string()
                    } else {
                        "Show secret".to_string()
                    },
                    size: ItButtonSize::Sm,
                    variant: ItIconButtonVariant::Ghost,
                    pressed: Some(is_revealed),
                    disabled: disabled,
                    onclick: move |_| {
                        if !disabled {
                            let next = !*revealed_sig.read();
                            revealed_sig.set(next);
                        }
                    },
                }
            }
        }
    };

    let Some(msg) = err_text else {
        return wrap;
    };

    rsx! {
        div {
            {wrap}
            p { id: err_id, class: "it-input-error", "{msg}" }
        }
    }
}

struct SecretInputAttrs {
    input_type: &'static str,
    id: Option<String>,
    class: String,
    value: String,
    placeholder: Option<String>,
    aria_label: Option<String>,
    aria_describedby: Option<String>,
    required: bool,
    invalid: bool,
    disabled: bool,
    readonly: bool,
}

fn render_secret_field(
    cfg: SecretInputAttrs,
    synced: Option<(u64, String)>,
    sync_state: Rc<RefCell<GenerationSyncState>>,
    mut input_el: Signal<Option<Rc<MountedData>>>,
    on_input: Option<EventHandler<String>>,
    on_mount: Option<EventHandler<MountedEvent>>,
) -> Element {
    let aria_invalid = cfg.invalid.then_some("true");
    let aria_required = cfg.required.then_some("true");

    if let Some((sync_gen, synced_value)) = synced {
        return rsx! {
            for gen_key in [sync_gen] {
                {
                    let sync_mount = Rc::clone(&sync_state);
                    let sync_focus = Rc::clone(&sync_state);
                    let sync_blur = Rc::clone(&sync_state);
                    rsx! {
                        input {
                            key: "it-secret-input-{gen_key}",
                            r#type: cfg.input_type,
                            id: cfg.id.clone(),
                            class: "{cfg.class}",
                            "data-it-reset-gen": "{gen_key}",
                            initial_value: "{synced_value}",
                            placeholder: cfg.placeholder.clone(),
                            autocomplete: "off",
                            spellcheck: "false",
                            required: cfg.required,
                            aria_label: cfg.aria_label.clone(),
                            aria_required: aria_required,
                            aria_invalid: aria_invalid,
                            aria_describedby: cfg.aria_describedby.clone(),
                            disabled: cfg.disabled,
                            readonly: cfg.readonly,
                            onmounted: move |evt| {
                                input_el.set(Some(evt.data()));
                                on_synced_mount(&sync_mount, evt, &on_mount);
                            },
                            onfocus: move |_| on_synced_focus(&sync_focus, true),
                            onblur: move |_| on_synced_focus(&sync_blur, false),
                            oninput: move |evt| {
                                if let Some(handler) = &on_input {
                                    handler.call(evt.value());
                                }
                            },
                        }
                    }
                }
            }
        };
    }

    rsx! {
        input {
            r#type: cfg.input_type,
            id: cfg.id,
            class: "{cfg.class}",
            value: "{cfg.value}",
            placeholder: cfg.placeholder,
            autocomplete: "off",
            spellcheck: "false",
            required: cfg.required,
            aria_label: cfg.aria_label,
            aria_required: aria_required,
            aria_invalid: aria_invalid,
            aria_describedby: cfg.aria_describedby,
            disabled: cfg.disabled,
            readonly: cfg.readonly,
            onmounted: move |evt| {
                input_el.set(Some(evt.data()));
                if let Some(handler) = &on_mount {
                    handler.call(evt);
                }
            },
            oninput: move |evt| {
                if let Some(handler) = &on_input {
                    handler.call(evt.value());
                }
            },
        }
    }
}
