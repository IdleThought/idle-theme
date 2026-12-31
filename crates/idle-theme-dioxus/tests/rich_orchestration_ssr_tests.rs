//! Unit and headless `dioxus-ssr` tests for tool groups, Markdown, expandable previews,
//! attachment dropzone/chips, spellcheck attributes, and the smart context-menu guard.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use idle_theme_core::{AppearanceMode, Density, ThemeConfig};
use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES};
use idle_theme_dioxus::*;

const TINY_PNG_DATA_URI: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";

fn render_ssr(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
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

fn assert_rich_html_contract(label: &str, html: &str) {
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

fn rich_showcase_app() -> Element {
    let sample_md = "\
# Heading One
## Heading Two
### Heading Three
#### Heading Four

Paragraph with **bold**, *italic*, ~~strike~~, `inline_code`, snake_case_name, and [safe link](#section).

> Quoted note with `code`

---

- Alpha
- Beta

1. First
2. Second

```rust
fn demo() -> usize { 42 }
```

| Check | Status | Score |
| :--- | :---: | ---: |
| Lint | PASS | 100 |
| WCAG | PASS | 16 |
";
    rsx! {
        ItThemeProvider {
            ItAppShell {
                ItToolActivityGroup {
                    summary: "Explored 15 files".to_string(),
                    active_subtitle: "Reading lint_advisory_suppress.rs".to_string(),
                    item_count: 15,
                    is_running: true,
                    ItToolActivityRow {
                        tool_name: "read_file".to_string(),
                        summary: "lint_advisory_suppress.rs".to_string(),
                        status: ItToolStatus::Running,
                    }
                }
                ItToolActivityGroup {
                    summary: "Verified 2 checks".to_string(),
                    item_count: 2,
                    default_expanded: true,
                    ItToolActivityRow {
                        tool_name: "mcp_verify".to_string(),
                        summary: "wcag".to_string(),
                        status: ItToolStatus::Done,
                    }
                }
                ItExpandablePreview {
                    title: "Implementation Plan".to_string(),
                    badge: rsx! { ItBadge { tone: ItTone::Accent, "Markdown" } },
                    max_collapsed_height_px: 280,
                    force_overflow: Some(true),
                    ItMarkdownView { content: sample_md.to_string() }
                }
                ItExpandablePreview {
                    title: "Expanded Plan".to_string(),
                    default_expanded: true,
                    force_overflow: Some(true),
                    ItMarkdownView { content: "Expanded body.".to_string() }
                }
                ItExpandablePreview {
                    title: "Short Summary".to_string(),
                    force_overflow: Some(false),
                    ItMarkdownView { content: "Fits inside max height.".to_string() }
                }
                ItAttachmentDropZone {
                    is_drag_over: true,
                    overlay_hint: "PNG, MP4, or source files".to_string(),
                    div { class: "it-attachment-strip",
                        ItAttachmentChip {
                            filename: "capture.png".to_string(),
                            src: TINY_PNG_DATA_URI.to_string(),
                            size_label: "120 KiB".to_string(),
                            on_remove: move |_| {},
                        }
                        ItAttachmentChip {
                            filename: "clip.mp4".to_string(),
                            size_label: "2.4 MiB".to_string(),
                        }
                        ItAttachmentChip {
                            filename: "notes.rs".to_string(),
                            size_label: "4 KiB".to_string(),
                            on_remove: move |_| {},
                        }
                        ItAttachmentChip {
                            filename: "pending.bin".to_string(),
                            uploading: true,
                        }
                    }
                    ItTextarea {
                        value: "Draft with spellchek".to_string(),
                        aria_label: "Composer input".to_string(),
                    }
                    ItInput {
                        value: "Default input".to_string(),
                        aria_label: "Default input".to_string(),
                    }
                    ItInput {
                        value: "Spellcheck input".to_string(),
                        aria_label: "Spellcheck input".to_string(),
                        spellcheck: Some(true),
                    }
                }
            }
        }
    }
}

#[test]
fn ssr_rich_orchestration_dark_and_light_contract() {
    let dark_html = render_ssr(rich_showcase_app);
    let body = strip_style_blocks(&dark_html);
    for marker in [
        "id=\"it-smart-context-menu-guard\"",
        "it-tool-group is-running",
        "data-it-running=\"true\"",
        "data-it-expanded=\"false\"",
        "Explored 15 files",
        "Reading lint_advisory_suppress.rs",
        "it-tool-group is-expanded",
        "data-it-expanded=\"true\"",
        "aria-expanded=\"true\"",
        "it-expandable-preview has-overflow",
        "--it-preview-limit: 280;",
        "it-expandable-fade",
        "Show full response",
        "it-expandable-foot",
        "Collapse",
        "it-md-h1",
        "it-md-h2",
        "it-md-h3",
        "it-md-h4",
        "<strong><span>bold</span></strong>",
        "<em><span>italic</span></em>",
        "<del><span>strike</span></del>",
        "it-md-inline-code",
        "snake_case_name",
        "it-md-quote",
        "it-md-hr",
        "it-md-code-block",
        "it-md-code-lang",
        "rust",
        "it-md-table-wrap",
        "is-align-start",
        "is-align-center",
        "is-align-end",
        "href=\"#section\"",
        "it-dropzone is-drag-over",
        "Drop images, videos, or files to attach",
        "it-attachment-strip",
        "it-attachment-chip-thumb",
        "data-it-icon=\"video\"",
        "data-it-icon=\"file\"",
        "aria-label=\"Remove capture.png\"",
        "spellcheck=\"true\"",
    ] {
        assert!(body.contains(marker), "missing marker: {marker}");
    }
    assert!(body.contains(SMART_CONTEXT_MENU_GUARD_JS));
    assert!(!SMART_CONTEXT_MENU_GUARD_JS.contains('<'));
    assert!(!SMART_CONTEXT_MENU_GUARD_JS.contains('>'));
    assert!(!SMART_CONTEXT_MENU_GUARD_JS.contains('&'));
    // Short preview has no fade and no toggle button.
    let short_idx = body.find("Short Summary").expect("short preview present");
    let short_tail = &body[short_idx..short_idx + 320.min(body.len() - short_idx)];
    assert!(!short_tail.contains("it-expandable-fade"));
    assert!(!short_tail.contains("it-expandable-toggle"));
    assert_rich_html_contract("rich-orchestration-dark", &dark_html);

    fn light_compact_app() -> Element {
        let cfg = ThemeConfig {
            appearance: AppearanceMode::Light,
            density: Density::Compact,
            ..ThemeConfig::default()
        };
        rsx! {
            ItThemeProvider { config: cfg,
                ItAppShell { smart_context_menu_guard: false,
                    ItTextarea { value: "No spell".to_string(), spellcheck: Some(false) }
                }
            }
        }
    }
    let light_html = render_ssr(light_compact_app);
    let light_body = strip_style_blocks(&light_html);
    assert!(light_body.contains("data-it-kind=\"light\""));
    assert!(light_body.contains("data-it-density=\"compact\""));
    assert!(!light_body.contains("it-smart-context-menu-guard"));
    assert!(light_body.contains("spellcheck=\"false\""));
    assert_rich_html_contract("rich-orchestration-light", &light_html);
}

#[test]
fn markdown_parser_sanitizes_xss_and_handles_edge_cases() {
    assert_eq!(sanitize_markdown_href("javascript:alert(1)"), None);
    assert_eq!(sanitize_markdown_href("java\nscript:alert(1)"), None);
    assert_eq!(sanitize_markdown_href("vbscript:msgbox(1)"), None);
    assert_eq!(
        sanitize_markdown_href("data:text/html,<script>alert(1)</script>"),
        None
    );
    assert_eq!(
        sanitize_markdown_href("#anchor"),
        Some("#anchor".to_string())
    );
    assert_eq!(
        sanitize_markdown_href("/docs/guide"),
        Some("/docs/guide".to_string())
    );
    assert_eq!(
        sanitize_markdown_href("mailto:dev@example.com"),
        Some("mailto:dev@example.com".to_string())
    );

    let hostile = "Hello <script>alert(1)</script> and [click](javascript:alert(1))";
    let blocks = parse_markdown(hostile);
    assert_eq!(blocks.len(), 1);
    let inlines = parse_markdown_inlines(hostile);
    assert!(!inlines.iter().any(|n| matches!(n, MdInline::Link { .. })));

    fn hostile_app() -> Element {
        rsx! {
            ItMarkdownView {
                content: "<img src=x onerror=alert(1)> [bad](javascript:alert(1))".to_string(),
            }
        }
    }
    let rendered = render_ssr(hostile_app);
    assert!(!rendered.contains("<img"));
    assert!(!rendered.contains("<a "));
    assert!(
        rendered.contains("&lt;img") || rendered.contains("&#60;img"),
        "expected escaped img tag in SSR output: {rendered}"
    );

    let nested_quotes = "> ".repeat(20) + "deep";
    let parsed_quotes = parse_markdown(&nested_quotes);
    assert!(!parsed_quotes.is_empty());

    let unclosed = "```rust\nlet x = 1;";
    let parsed_fence = parse_markdown(unclosed);
    assert_eq!(
        parsed_fence,
        vec![MdBlock::CodeBlock {
            language: Some("rust".to_string()),
            code: "let x = 1;".to_string(),
        }]
    );

    let h6 = parse_markdown("###### Deep heading");
    assert_eq!(
        h6,
        vec![MdBlock::Heading {
            level: 4,
            inlines: vec![MdInline::Text("Deep heading".to_string())],
        }]
    );
}

#[test]
fn preview_overflow_and_attachment_helpers() {
    assert!(!preview_content_overflows(280.0, 280));
    assert!(!preview_content_overflows(281.0, 280));
    assert!(preview_content_overflows(282.0, 280));
    assert!(!preview_content_overflows(f64::NAN, 280));
    assert!(preview_content_overflows(120.0, 10));

    assert_eq!(
        ItAttachmentKind::from_filename("screen.PNG"),
        ItAttachmentKind::Image
    );
    assert_eq!(
        ItAttachmentKind::from_filename("demo.webm"),
        ItAttachmentKind::Video
    );
    assert_eq!(
        ItAttachmentKind::from_filename("report.pdf"),
        ItAttachmentKind::File
    );
    assert_eq!(ItAttachmentKind::Image.icon(), IconId::Image);
    assert_eq!(ItAttachmentKind::Video.icon(), IconId::Video);
    assert_eq!(ItAttachmentKind::File.icon(), IconId::File);

    assert!(is_safe_thumbnail_src(TINY_PNG_DATA_URI));
    assert!(is_safe_thumbnail_src("/assets/thumb.png"));
    assert!(is_safe_thumbnail_src("blob:preview-1"));
    assert!(!is_safe_thumbnail_src("javascript:alert(1)"));
    assert!(!is_safe_thumbnail_src("data:text/html,hi"));
    assert!(!is_safe_thumbnail_src("   "));
}
