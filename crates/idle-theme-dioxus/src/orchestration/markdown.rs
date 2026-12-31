//! XSS-safe Dioxus Markdown renderer (`ItMarkdownView`) styled with canonical `--it-*` tokens.

use dioxus::prelude::*;
use idle_theme_icons::IconId;

use crate::controls_buttons::{ItButtonSize, ItIconButton, ItIconButtonVariant};
use crate::orchestration::markdown_parse::{MdBlock, MdInline, parse_markdown};
use crate::tooltip_timer::sleep_ms;
use crate::util::join_classes;

/// Renders Markdown strictly as Dioxus RSX elements (zero `dangerous_inner_html`).
///
/// Supports headings (`h1`–`h4`), paragraphs, bold/italic/strikethrough, inline code, fenced
/// code blocks with language tag and copy button, ordered/unordered lists, blockquotes,
/// horizontal rules, sanitized links, and aligned Markdown tables.
#[component]
pub fn ItMarkdownView(
    #[props(into)] content: String,
    #[props(optional)] on_copy_code: Option<EventHandler<String>>,
    #[props(optional)] on_link_click: Option<EventHandler<String>>,
    #[props(optional, into)] class: Option<String>,
) -> Element {
    let classes = join_classes(&["it-md"], class.as_deref());
    let blocks = parse_markdown(&content);
    let copied_block = use_signal(|| Option::<usize>::None);
    let copy_seq = use_signal(|| 0u64);
    let mut code_idx = 0usize;

    rsx! {
        div { class: "{classes}",
            for (idx, block) in blocks.into_iter().enumerate() {
                {
                    let maybe_code_idx = if matches!(block, MdBlock::CodeBlock { .. }) {
                        let cur = code_idx;
                        code_idx += 1;
                        Some(cur)
                    } else {
                        None
                    };
                    render_block(
                        idx,
                        block,
                        maybe_code_idx,
                        copied_block,
                        copy_seq,
                        on_copy_code,
                        on_link_click,
                    )
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_block(
    key_idx: usize,
    block: MdBlock,
    code_idx: Option<usize>,
    copied_block: Signal<Option<usize>>,
    copy_seq: Signal<u64>,
    on_copy_code: Option<EventHandler<String>>,
    on_link_click: Option<EventHandler<String>>,
) -> Element {
    match block {
        MdBlock::Heading { level, inlines } => match level {
            1 => {
                rsx! { h1 { key: "{key_idx}", class: "it-md-h1", {render_inlines(inlines, on_link_click)} } }
            }
            2 => {
                rsx! { h2 { key: "{key_idx}", class: "it-md-h2", {render_inlines(inlines, on_link_click)} } }
            }
            3 => {
                rsx! { h3 { key: "{key_idx}", class: "it-md-h3", {render_inlines(inlines, on_link_click)} } }
            }
            _ => {
                rsx! { h4 { key: "{key_idx}", class: "it-md-h4", {render_inlines(inlines, on_link_click)} } }
            }
        },
        MdBlock::Paragraph(inlines) => {
            rsx! { p { key: "{key_idx}", class: "it-md-p", {render_inlines(inlines, on_link_click)} } }
        }
        MdBlock::CodeBlock { language, code } => {
            let block_id = code_idx.unwrap_or(key_idx);
            render_code_block(
                key_idx,
                block_id,
                language,
                code,
                copied_block,
                copy_seq,
                on_copy_code,
            )
        }
        MdBlock::UnorderedList(items) => rsx! {
            ul { key: "{key_idx}", class: "it-md-list",
                for (i, item) in items.into_iter().enumerate() {
                    li { key: "{i}", {render_inlines(item, on_link_click)} }
                }
            }
        },
        MdBlock::OrderedList(items) => rsx! {
            ol { key: "{key_idx}", class: "it-md-list",
                for (i, item) in items.into_iter().enumerate() {
                    li { key: "{i}", {render_inlines(item, on_link_click)} }
                }
            }
        },
        MdBlock::Blockquote(inner_blocks) => rsx! {
            blockquote { key: "{key_idx}", class: "it-md-quote",
                for (i, child) in inner_blocks.into_iter().enumerate() {
                    {render_block(i, child, None, copied_block, copy_seq, on_copy_code, on_link_click)}
                }
            }
        },
        MdBlock::HorizontalRule => rsx! { hr { key: "{key_idx}", class: "it-md-hr" } },
        MdBlock::Table {
            headers,
            aligns,
            rows,
        } => render_table(key_idx, headers, aligns, rows, on_link_click),
    }
}

fn render_code_block(
    key_idx: usize,
    block_id: usize,
    language: Option<String>,
    code: String,
    mut copied_block: Signal<Option<usize>>,
    mut copy_seq: Signal<u64>,
    on_copy_code: Option<EventHandler<String>>,
) -> Element {
    let lang_label = language.unwrap_or_else(|| "text".to_string());
    let is_copied = copied_block.read().is_some_and(|id| id == block_id);
    let copy_icon = if is_copied {
        IconId::Check
    } else {
        IconId::Copy
    };
    let copy_label = if is_copied {
        "Copied code block".to_string()
    } else {
        format!("Copy {lang_label} code block")
    };
    let code_for_cb = code.clone();

    rsx! {
        div { key: "{key_idx}", class: "it-md-code-block",
            div { class: "it-md-code-head",
                span { class: "it-md-code-lang", "{lang_label}" }
                ItIconButton {
                    icon: copy_icon,
                    aria_label: copy_label,
                    size: ItButtonSize::Sm,
                    variant: ItIconButtonVariant::Ghost,
                    onclick: move |_| {
                        if let Some(handler) = &on_copy_code {
                            handler.call(code_for_cb.clone());
                        }
                        let my_seq = copy_seq
                            .try_write()
                            .ok()
                            .map(|mut g| {
                                *g = g.wrapping_add(1).max(1);
                                *g
                            })
                            .unwrap_or(0);
                        copied_block.set(Some(block_id));
                        spawn(async move {
                            sleep_ms(1600).await;
                            if copy_seq.try_peek().ok().is_some_and(|g| *g == my_seq)
                                && copied_block.try_peek().ok().is_some_and(|g| *g == Some(block_id))
                                && let Ok(mut g) = copied_block.try_write()
                            {
                                *g = None;
                            }
                        });
                    },
                }
            }
            pre { class: "it-md-pre",
                code { class: "it-md-code", "{code}" }
            }
        }
    }
}

fn render_table(
    key_idx: usize,
    headers: Vec<Vec<MdInline>>,
    aligns: Vec<crate::orchestration::markdown_parse::MdTableAlign>,
    rows: Vec<Vec<Vec<MdInline>>>,
    on_link_click: Option<EventHandler<String>>,
) -> Element {
    rsx! {
        div { key: "{key_idx}", class: "it-table-wrap it-md-table-wrap",
            table { class: "it-table it-md-table",
                thead {
                    tr {
                        for (col_idx, cell) in headers.into_iter().enumerate() {
                            {
                                let align_cls = aligns.get(col_idx).copied().unwrap_or_default().class_name();
                                rsx! {
                                    th { key: "{col_idx}", scope: "col", class: "it-md-cell {align_cls}",
                                        {render_inlines(cell, on_link_click)}
                                    }
                                }
                            }
                        }
                    }
                }
                tbody {
                    for (row_idx, row) in rows.into_iter().enumerate() {
                        tr { key: "{row_idx}",
                            for (col_idx, cell) in row.into_iter().enumerate() {
                                {
                                    let align_cls = aligns.get(col_idx).copied().unwrap_or_default().class_name();
                                    rsx! {
                                        td { key: "{col_idx}", class: "it-md-cell {align_cls}",
                                            {render_inlines(cell, on_link_click)}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn render_inlines(nodes: Vec<MdInline>, on_link_click: Option<EventHandler<String>>) -> Element {
    rsx! {
        for (idx, node) in nodes.into_iter().enumerate() {
            match node {
                MdInline::Text(txt) => rsx! { span { key: "{idx}", "{txt}" } },
                MdInline::Strong(inner) => rsx! { strong { key: "{idx}", {render_inlines(inner, on_link_click)} } },
                MdInline::Em(inner) => rsx! { em { key: "{idx}", {render_inlines(inner, on_link_click)} } },
                MdInline::Strike(inner) => rsx! { del { key: "{idx}", {render_inlines(inner, on_link_click)} } },
                MdInline::Code(code) => rsx! { code { key: "{idx}", class: "it-md-inline-code", "{code}" } },
                MdInline::Link { href, children } => {
                    let href_cb = href.clone();
                    rsx! {
                        a {
                            key: "{idx}",
                            class: "it-md-link",
                            href: "{href}",
                            rel: "noopener noreferrer",
                            onclick: move |evt| {
                                if let Some(handler) = &on_link_click {
                                    evt.prevent_default();
                                    handler.call(href_cb.clone());
                                }
                            },
                            {render_inlines(children, on_link_click)}
                        }
                    }
                }
            }
        }
    }
}
