//! Zero-blur QA video clip or PNG storyboard preview card (`ItVideoClipPreview`).

use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::data::{ItBadge, ItTone};
use crate::data_media::ItMediaFrame;
use crate::util::join_classes;

/// Upload status badge for a recorded QA artifact previewed in [`ItVideoClipPreview`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ItClipUploadState {
    #[default]
    LocalOnly,
    Uploading,
    Uploaded,
    UploadFailed,
}

impl ItClipUploadState {
    const fn label(self) -> &'static str {
        match self {
            Self::LocalOnly => "Local",
            Self::Uploading => "Uploading",
            Self::Uploaded => "Uploaded",
            Self::UploadFailed => "Upload failed",
        }
    }

    const fn tone(self) -> ItTone {
        match self {
            Self::LocalOnly => ItTone::Neutral,
            Self::Uploading => ItTone::Info,
            Self::Uploaded => ItTone::Safe,
            Self::UploadFailed => ItTone::Danger,
        }
    }
}

/// Zero-blur media card previewing a recorded `.mp4` QA clip, PNG storyboard fallback,
/// or custom zero-network `preview` element.
#[component]
pub fn ItVideoClipPreview(
    #[props(into)] heading: String,
    #[props(default, into)] media_src: String,
    #[props(default)] is_image_fallback: bool,
    #[props(optional)] preview: Option<Element>,
    #[props(optional, into)] poster_src: Option<String>,
    #[props(optional, into)] duration_label: Option<String>,
    #[props(optional, into)] resolution_label: Option<String>,
    #[props(optional, into)] file_size_label: Option<String>,
    #[props(default)] upload_state: ItClipUploadState,
    #[props(optional)] on_expand: Option<EventHandler<()>>,
    #[props(optional)] on_upload: Option<EventHandler<()>>,
    #[props(optional)] on_open_external: Option<EventHandler<()>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-clip-preview"], class.as_deref());
    let trimmed_src = media_src.trim();
    let has_custom_preview = preview.is_some();
    let show_png_fallback = is_image_fallback && !has_custom_preview && !trimmed_src.is_empty();
    let has_meta = duration_label.is_some()
        || resolution_label.is_some()
        || file_size_label.is_some()
        || show_png_fallback;
    let has_actions = on_upload.is_some() || on_open_external.is_some() || on_expand.is_some();

    let actions_el = has_actions.then(|| {
        rsx! {
            div { class: "it-clip-actions",
                if on_upload.is_some() {
                    ItIconButton {
                        icon: IconId::Upload,
                        aria_label: "Upload clip".to_string(),
                        size: ItButtonSize::Sm,
                        variant: ItIconButtonVariant::Ghost,
                        onclick: move |_| {
                            if let Some(handler) = &on_upload {
                                handler.call(());
                            }
                        },
                    }
                }
                if on_open_external.is_some() {
                    ItIconButton {
                        icon: IconId::ExternalLink,
                        aria_label: "Open clip externally".to_string(),
                        size: ItButtonSize::Sm,
                        variant: ItIconButtonVariant::Ghost,
                        onclick: move |_| {
                            if let Some(handler) = &on_open_external {
                                handler.call(());
                            }
                        },
                    }
                }
                if on_expand.is_some() {
                    ItIconButton {
                        icon: IconId::Maximize,
                        aria_label: "Expand clip".to_string(),
                        size: ItButtonSize::Sm,
                        variant: ItIconButtonVariant::Ghost,
                        onclick: move |_| {
                            if let Some(handler) = &on_expand {
                                handler.call(());
                            }
                        },
                    }
                }
            }
        }
    });

    rsx! {
        ItMediaFrame {
            heading: heading.clone(),
            class: classes,
            status: rsx! {
                ItBadge { tone: upload_state.tone(), leading_icon: IconId::Video,
                    "{upload_state.label()}"
                }
            },
            actions: actions_el,
            div { class: "it-clip-stage",
                if let Some(preview_el) = preview {
                    {preview_el}
                } else if trimmed_src.is_empty() {
                    ItBadge { tone: ItTone::Muted, leading_icon: IconId::Video,
                        "No media attached"
                    }
                } else if is_image_fallback {
                    img { src: "{trimmed_src}", alt: "{heading}" }
                } else {
                    video {
                        src: "{trimmed_src}",
                        poster: poster_src,
                        controls: true,
                        preload: "metadata",
                        aria_label: "{heading}",
                    }
                }
            }
            if has_meta {
                div { class: "it-clip-meta",
                    if show_png_fallback {
                        ItBadge { tone: ItTone::Warn, "PNG fallback" }
                    }
                    if let Some(ref dur) = duration_label {
                        ItBadge { tone: ItTone::Neutral, leading_icon: IconId::Clock, numeric: true,
                            "{dur}"
                        }
                    }
                    if let Some(ref res) = resolution_label {
                        ItBadge { tone: ItTone::Neutral, numeric: true, "{res}" }
                    }
                    if let Some(ref sz) = file_size_label {
                        ItBadge { tone: ItTone::Neutral, numeric: true, "{sz}" }
                    }
                }
            }
        }
    }
}
