//! Interactive Studio showcase for grouped tool activity, expandable Markdown previews,
//! attachment dropzone/chips, and spellcheck-enabled editable inputs.

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItAttachmentChip, ItAttachmentDropZone, ItBadge, ItButton, ItButtonSize, ItButtonVariant,
    ItCard, ItExpandablePreview, ItMarkdownView, ItSwitch, ItTextarea, ItTone, ItToolActivityGroup,
    ItToolActivityRow, ItToolStatus,
};
use idle_theme_icons::IconId;

use crate::clipboard::{ClipboardResult, copy_text_to_clipboard};
use crate::views::gallery::GalleryControls;

const TINY_PNG_DATA_URI: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";

const LONG_MARKDOWN_SPEC: &str = "\
# Release Readiness Plan

## Scope Summary
### Component Architecture
#### Strict Token Compliance

This preview demonstrates **bold**, *italic*, ~~deprecated~~, `inline_code`, snake_case_token, and a [safe anchor](#release-checklist).

> All colors, spacing, radii, and motion derive strictly from canonical `--it-*` tokens.

---

- Collapsible tool activity groups with reduced-motion-safe shimmer
- XSS-safe Dioxus Markdown renderer without raw HTML injection
- Attachment dropzone overlay and compact staged chip strip

1. Run formatting and Clippy with zero warnings
2. Regenerate `ai/` and `ts/` artifacts deterministically
3. Verify WCAG 2.2 AA contrast across all 16 themes

```rust
pub fn verify_status(passed: usize, total: usize) -> bool {
    passed == total && total > 0
}
```

| Gate | Status | Count |
| :--- | :---: | ---: |
| Format | PASS | 1 |
| Clippy | PASS | 2 |
| Tests | PASS | 2 |
| WCAG | PASS | 16 |
";

const SHORT_MARKDOWN_NOTE: &str = "\
Short response fits inside `max_collapsed_height_px` cleanly with **no gradient fade** and **no toggle button**.";

/// Renders interactive showcases for the Wave 4 orchestration & editor primitives.
#[component]
pub fn OrchestrationRichShowcase(controls: GalleryControls) -> Element {
    rsx! {
        div { class: "studio-stack-md",
            ToolActivityGroupShowcaseCard { controls }
            MarkdownPreviewShowcaseCard {}
            DropzoneAndSpellcheckCard { controls }
        }
    }
}

#[component]
fn ToolActivityGroupShowcaseCard(controls: GalleryControls) -> Element {
    let mut group_running = use_signal(|| true);
    let running = *group_running.read() && !controls.error;

    rsx! {
        ItCard {
            heading: "ItToolActivityGroup (Collapsed, Running & Expanded)".to_string(),
            actions: rsx! {
                ItSwitch {
                    checked: *group_running.read(),
                    label: "Running shimmer".to_string(),
                    disabled: controls.disabled,
                    on_toggle: move |val| group_running.set(val),
                }
            },
            div { class: "studio-stack-sm",
                ItToolActivityGroup {
                    summary: "Explored 15 files".to_string(),
                    active_subtitle: if running {
                        Some("Reading lint_advisory_suppress.rs".to_string())
                    } else {
                        Some("Completed scan".to_string())
                    },
                    item_count: 15,
                    is_running: running,
                    default_expanded: false,
                    ItToolActivityRow {
                        tool_name: "read_file".to_string(),
                        summary: "src/lint_advisory_suppress.rs".to_string(),
                        status: if running {
                            ItToolStatus::Running
                        } else {
                            ItToolStatus::Done
                        },
                        elapsed_label: "12ms".to_string(),
                    }
                    ItToolActivityRow {
                        tool_name: "search".to_string(),
                        summary: "DEFINED_IT_CLASSES".to_string(),
                        status: ItToolStatus::Done,
                        elapsed_label: "8ms".to_string(),
                    }
                }
                ItToolActivityGroup {
                    summary: "Verified 4 checks".to_string(),
                    active_subtitle: "All checks green".to_string(),
                    item_count: 4,
                    is_running: false,
                    default_expanded: true,
                    ItToolActivityRow {
                        tool_name: "run_command".to_string(),
                        summary: "cargo fmt --all -- --check".to_string(),
                        status: ItToolStatus::Done,
                        elapsed_label: "1s".to_string(),
                    }
                    ItToolActivityRow {
                        tool_name: "mcp_verify".to_string(),
                        summary: "wcag 16x11 matrix".to_string(),
                        status: if controls.error {
                            ItToolStatus::Failed
                        } else {
                            ItToolStatus::Done
                        },
                        elapsed_label: "2s".to_string(),
                    }
                }
            }
        }
    }
}

#[component]
fn MarkdownPreviewShowcaseCard() -> Element {
    let mut copy_status = use_signal(|| Option::<String>::None);

    rsx! {
        ItCard {
            heading: "ItMarkdownView & ItExpandablePreview".to_string(),
            actions: rsx! {
                if let Some(ref status) = *copy_status.read() {
                    ItBadge { tone: ItTone::Safe, leading_icon: IconId::Check, "{status}" }
                }
            },
            div { class: "studio-stack-md",
                ItExpandablePreview {
                    title: "Implementation Plan".to_string(),
                    badge: rsx! { ItBadge { tone: ItTone::Accent, "Markdown" } },
                    max_collapsed_height_px: 260,
                    default_expanded: false,
                    ItMarkdownView {
                        content: LONG_MARKDOWN_SPEC.to_string(),
                        on_copy_code: move |code: String| {
                            let label = match copy_text_to_clipboard(&code) {
                                ClipboardResult::Copied => "Copied snippet",
                                ClipboardResult::FallbackInline => "Copy requested",
                            };
                            copy_status.set(Some(label.to_string()));
                        },
                    }
                }
                ItExpandablePreview {
                    title: "Short Response".to_string(),
                    badge: rsx! { ItBadge { tone: ItTone::Neutral, "Fits" } },
                    max_collapsed_height_px: 260,
                    ItMarkdownView {
                        content: SHORT_MARKDOWN_NOTE.to_string(),
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DemoChip {
    id: &'static str,
    filename: &'static str,
    size_label: &'static str,
    src: Option<&'static str>,
}

fn default_demo_chips() -> Vec<DemoChip> {
    vec![
        DemoChip {
            id: "img-1",
            filename: "capture-dark.png",
            size_label: "148 KiB",
            src: Some(TINY_PNG_DATA_URI),
        },
        DemoChip {
            id: "vid-1",
            filename: "smoke-walkthrough.mp4",
            size_label: "2.4 MiB",
            src: None,
        },
        DemoChip {
            id: "doc-1",
            filename: "release-notes-long-filename.md",
            size_label: "18 KiB",
            src: None,
        },
    ]
}

#[component]
fn DropzoneAndSpellcheckCard(controls: GalleryControls) -> Element {
    let mut drag_over = use_signal(|| false);
    let mut chips = use_signal(default_demo_chips);
    let mut draft = use_signal(|| {
        "Right-click any misspelled word like teh or speling to verify native suggestions."
            .to_string()
    });
    let has_removed = chips.read().len() < 3;

    rsx! {
        ItCard {
            heading: "ItAttachmentDropZone, ItAttachmentChip & Spellcheck ItTextarea".to_string(),
            actions: rsx! {
                div { class: "studio-gallery-row",
                    ItSwitch {
                        checked: *drag_over.read(),
                        label: "Simulate drag-over".to_string(),
                        disabled: controls.disabled,
                        on_toggle: move |val| drag_over.set(val),
                    }
                    if has_removed {
                        ItButton {
                            variant: ItButtonVariant::Ghost,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Refresh,
                            disabled: controls.disabled,
                            onclick: move |_| chips.set(default_demo_chips()),
                            "Restore Chips"
                        }
                    }
                }
            },
            ItAttachmentDropZone {
                is_drag_over: *drag_over.read(),
                overlay_hint: "PNG, MP4, or Markdown files".to_string(),
                disabled: controls.disabled,
                on_drag_over_change: move |next| drag_over.set(next),
                div { class: "studio-stack-sm",
                    if !chips.read().is_empty() {
                        div { class: "it-attachment-strip",
                            for chip in chips.read().clone() {
                                {
                                    let chip_id = chip.id;
                                    rsx! {
                                        ItAttachmentChip {
                                            key: "{chip.id}",
                                            filename: chip.filename.to_string(),
                                            src: chip.src.map(str::to_string),
                                            size_label: chip.size_label.to_string(),
                                            disabled: controls.disabled,
                                            on_remove: move |_| {
                                                chips.write().retain(|item| item.id != chip_id);
                                            },
                                        }
                                    }
                                }
                            }
                        }
                    }
                    ItTextarea {
                        id: "gallery-spellcheck-textarea".to_string(),
                        value: draft.read().clone(),
                        aria_label: "Spellcheck composer textarea".to_string(),
                        rows: 3,
                        spellcheck: true,
                        disabled: controls.disabled,
                        oninput: move |evt: FormEvent| draft.set(evt.value()),
                    }
                    p { class: "it-settings-meta",
                        "ItAppShell mounts ItSmartContextMenuGuard automatically; desktop hosts set with_disable_context_menu(false) for native Cut/Copy/Paste and spellcheck."
                    }
                }
            }
        }
    }
}
