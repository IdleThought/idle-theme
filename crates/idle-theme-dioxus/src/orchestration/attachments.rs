//! Composer attachment dropzone (`ItAttachmentDropZone`) and staged chip (`ItAttachmentChip`).

use dioxus::prelude::*;
use idle_theme_icons::{IconId, IconSize};

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::feedback::{ItSpinner, ItSpinnerSize};
use crate::icon::ItIcon;
use crate::overlay_portal::set_bool_if_changed;
use crate::util::{bool_attr, join_classes};

/// Semantic media category selecting the fallback icon on [`ItAttachmentChip`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItAttachmentKind {
    Image,
    Video,
    #[default]
    File,
}

impl ItAttachmentKind {
    /// Returns the canonical monochrome [`IconId`] for this attachment category.
    #[must_use]
    pub const fn icon(self) -> IconId {
        match self {
            Self::Image => IconId::Image,
            Self::Video => IconId::Video,
            Self::File => IconId::File,
        }
    }

    /// Returns a concise accessible category label.
    #[must_use]
    pub const fn kind_label(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Video => "video",
            Self::File => "file",
        }
    }

    /// Infers attachment kind from a filename extension (case-insensitive).
    #[must_use]
    pub fn from_filename(filename: &str) -> Self {
        let Some((_, ext)) = filename.rsplit_once('.') else {
            return Self::File;
        };
        match ext.trim().to_ascii_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "avif" | "ico" => Self::Image,
            "mp4" | "webm" | "mov" | "mkv" | "avi" | "m4v" => Self::Video,
            _ => Self::File,
        }
    }
}

/// Validates that an attachment thumbnail source is safe (allows `data:image/`, `blob:`, `asset:`,
/// `http`, `https`, or relative paths; rejects `javascript:`, `vbscript:`, and `data:text/html`).
#[must_use]
pub fn is_safe_thumbnail_src(src: &str) -> bool {
    let trimmed = src.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
        return false;
    }
    if trimmed.starts_with('/') || trimmed.starts_with("./") || trimmed.starts_with("../") {
        return true;
    }
    let compact: String = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    let lower = compact.to_ascii_lowercase();
    if lower.starts_with("javascript:") || lower.starts_with("vbscript:") {
        return false;
    }
    if lower.starts_with("data:") {
        return lower.starts_with("data:image/");
    }
    if let Some((scheme, _)) = lower.split_once(':') {
        let has_path = scheme.contains('/') || scheme.contains('.') || scheme.contains('\\');
        if !has_path {
            return matches!(scheme, "http" | "https" | "blob" | "asset");
        }
    }
    true
}

/// Drag-and-drop wrapper around a composer/input surface with translucent dashed overlay highlight.
#[component]
pub fn ItAttachmentDropZone(
    #[props(default)] is_drag_over: bool,
    #[props(default = "Drop images, videos, or files to attach".to_string(), into)]
    overlay_label: String,
    #[props(optional, into)] overlay_hint: Option<String>,
    #[props(default)] disabled: bool,
    #[props(optional)] on_drag_over_change: Option<EventHandler<bool>>,
    #[props(optional)] on_drop: Option<EventHandler<DragEvent>>,
    #[props(optional, into)] class: Option<String>,
    children: Element,
) -> Element {
    let mut drag_depth = use_signal(|| 0usize);
    let mut drag_active = use_signal(|| false);
    let active = !disabled && (is_drag_over || *drag_active.read());
    let classes = join_classes(
        &[
            "it-dropzone",
            if active { "is-drag-over" } else { "" },
            if disabled { "is-disabled" } else { "" },
        ],
        class.as_deref(),
    );

    rsx! {
        div {
            class: "{classes}",
            "data-it-drag-over": bool_attr(active),
            ondragenter: move |evt| {
                if disabled {
                    return;
                }
                evt.prevent_default();
                let prev = *drag_depth.peek();
                drag_depth.set(prev.saturating_add(1));
                if prev == 0 {
                    set_bool_if_changed(&mut drag_active, true);
                    if let Some(handler) = &on_drag_over_change {
                        handler.call(true);
                    }
                }
            },
            ondragover: move |evt| {
                if !disabled {
                    evt.prevent_default();
                }
            },
            ondragleave: move |_| {
                if disabled {
                    return;
                }
                let prev = *drag_depth.peek();
                if prev == 0 {
                    return;
                }
                let next = prev.saturating_sub(1);
                drag_depth.set(next);
                if next == 0 {
                    set_bool_if_changed(&mut drag_active, false);
                    if let Some(handler) = &on_drag_over_change {
                        handler.call(false);
                    }
                }
            },
            ondrop: move |evt| {
                if disabled {
                    return;
                }
                evt.prevent_default();
                let was_active = *drag_depth.peek() > 0;
                if was_active {
                    drag_depth.set(0);
                    set_bool_if_changed(&mut drag_active, false);
                    if let Some(handler) = &on_drag_over_change {
                        handler.call(false);
                    }
                }
                if let Some(handler) = &on_drop {
                    handler.call(evt);
                }
            },
            {children}
            if active {
                div {
                    class: "it-dropzone-overlay",
                    role: "status",
                    aria_live: "polite",
                    div { class: "it-dropzone-pill",
                        ItIcon { id: IconId::Upload, size: IconSize::Md }
                        span { class: "it-dropzone-label", "{overlay_label}" }
                        if let Some(ref hint) = overlay_hint {
                            span { class: "it-dropzone-hint", "{hint}" }
                        }
                    }
                }
            }
        }
    }
}

/// Compact staged attachment pill supporting image thumbnail preview, media icon, size, and remove.
#[component]
pub fn ItAttachmentChip(
    #[props(into)] filename: String,
    #[props(optional)] kind: Option<ItAttachmentKind>,
    #[props(optional, into)] src: Option<String>,
    #[props(optional, into)] size_label: Option<String>,
    #[props(default)] uploading: bool,
    #[props(default)] disabled: bool,
    #[props(optional)] on_remove: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let resolved_kind = kind.unwrap_or_else(|| ItAttachmentKind::from_filename(&filename));
    let safe_src = src.filter(|s| is_safe_thumbnail_src(s));
    let classes = join_classes(
        &[
            "it-attachment-chip",
            if disabled { "is-disabled" } else { "" },
        ],
        class.as_deref(),
    );
    let remove_label = format!("Remove {filename}");

    rsx! {
        div {
            class: "{classes}",
            role: "group",
            aria_label: "{filename} ({resolved_kind.kind_label()})",
            span { class: "it-attachment-chip-media",
                if let Some(ref thumb) = safe_src {
                    img {
                        class: "it-attachment-chip-thumb",
                        src: "{thumb}",
                        alt: "{filename}",
                    }
                } else if uploading {
                    ItSpinner { size: ItSpinnerSize::Sm, aria_label: "Uploading attachment".to_string() }
                } else {
                    ItIcon { id: resolved_kind.icon(), size: IconSize::Sm }
                }
            }
            span { class: "it-attachment-chip-copy",
                span { class: "it-attachment-chip-name", "{filename}" }
                if let Some(ref sz) = size_label {
                    span { class: "it-attachment-chip-size it-num", "{sz}" }
                }
            }
            if on_remove.is_some() {
                ItIconButton {
                    icon: IconId::Close,
                    aria_label: remove_label,
                    size: ItButtonSize::Sm,
                    variant: ItIconButtonVariant::Ghost,
                    disabled: disabled,
                    class: "it-attachment-chip-remove".to_string(),
                    onclick: move |_| {
                        if !disabled && let Some(handler) = &on_remove {
                            handler.call(());
                        }
                    },
                }
            }
        }
    }
}
