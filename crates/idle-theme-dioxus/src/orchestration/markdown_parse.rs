//! Pure-Rust XSS-safe Markdown AST and block parser consumed by [`super::ItMarkdownView`].

pub use crate::orchestration::markdown_inline::{parse_markdown_inlines, sanitize_markdown_href};

/// Maximum nesting depth for recursive blockquotes to prevent stack overflow on hostile input.
const MAX_QUOTE_DEPTH: usize = 8;

/// Logical column alignment for a parsed Markdown table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MdTableAlign {
    #[default]
    Start,
    Center,
    End,
}

impl MdTableAlign {
    pub(crate) const fn class_name(self) -> &'static str {
        match self {
            Self::Start => "is-align-start",
            Self::Center => "is-align-center",
            Self::End => "is-align-end",
        }
    }
}

/// Inline Markdown node rendered via pure Dioxus RSX elements (zero raw HTML).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdInline {
    Text(String),
    Strong(Vec<MdInline>),
    Em(Vec<MdInline>),
    Strike(Vec<MdInline>),
    Code(String),
    Link {
        href: String,
        children: Vec<MdInline>,
    },
}

/// Block-level Markdown node rendered via pure Dioxus RSX elements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MdBlock {
    Heading {
        level: u8,
        inlines: Vec<MdInline>,
    },
    Paragraph(Vec<MdInline>),
    CodeBlock {
        language: Option<String>,
        code: String,
    },
    UnorderedList(Vec<Vec<MdInline>>),
    OrderedList(Vec<Vec<MdInline>>),
    Blockquote(Vec<MdBlock>),
    HorizontalRule,
    Table {
        headers: Vec<Vec<MdInline>>,
        aligns: Vec<MdTableAlign>,
        rows: Vec<Vec<Vec<MdInline>>>,
    },
}

/// Parses a Markdown document into safe block-level AST nodes.
#[must_use]
pub fn parse_markdown(input: &str) -> Vec<MdBlock> {
    let normalized = input.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    parse_blocks(&lines, 0)
}

fn parse_blocks(lines: &[&str], depth: usize) -> Vec<MdBlock> {
    let mut blocks = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        if trimmed.is_empty() {
            i += 1;
            continue;
        }
        if let Some((block, next)) = try_parse_fence(lines, i) {
            blocks.push(block);
            i = next;
        } else if is_horizontal_rule(trimmed) {
            blocks.push(MdBlock::HorizontalRule);
            i += 1;
        } else if let Some(h) = try_parse_heading(trimmed) {
            blocks.push(h);
            i += 1;
        } else if depth < MAX_QUOTE_DEPTH && trimmed.starts_with('>') {
            let (block, next) = parse_blockquote(lines, i, depth + 1);
            blocks.push(block);
            i = next;
        } else if let Some((block, next)) = try_parse_table(lines, i) {
            blocks.push(block);
            i = next;
        } else if unordered_marker_rest(lines[i]).is_some() {
            let (block, next) = parse_list(lines, i, false);
            blocks.push(block);
            i = next;
        } else if ordered_marker_rest(lines[i]).is_some() {
            let (block, next) = parse_list(lines, i, true);
            blocks.push(block);
            i = next;
        } else {
            let (block, next) = parse_paragraph(lines, i);
            blocks.push(block);
            i = next;
        }
    }
    blocks
}

fn try_parse_fence(lines: &[&str], start: usize) -> Option<(MdBlock, usize)> {
    let trimmed = lines[start].trim_start();
    let fence_ch = trimmed.as_bytes().first().copied()?;
    if fence_ch != b'`' && fence_ch != b'~' {
        return None;
    }
    let fence_len = trimmed.bytes().take_while(|&b| b == fence_ch).count();
    if fence_len < 3 {
        return None;
    }
    let lang = trimmed[fence_len..]
        .split_whitespace()
        .next()
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let mut i = start + 1;
    let mut body = Vec::new();
    while i < lines.len() {
        let close = lines[i].trim_start();
        let close_len = close.bytes().take_while(|&b| b == fence_ch).count();
        if close_len >= fence_len && close[close_len..].trim().is_empty() {
            i += 1;
            break;
        }
        body.push(lines[i]);
        i += 1;
    }
    Some((
        MdBlock::CodeBlock {
            language: lang,
            code: body.join("\n"),
        },
        i,
    ))
}

fn try_parse_heading(trimmed: &str) -> Option<MdBlock> {
    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &trimmed[hashes..];
    if !rest.is_empty() && !rest.starts_with(' ') && !rest.starts_with('\t') {
        return None;
    }
    let cleaned = rest.trim().trim_end_matches('#').trim_end();
    Some(MdBlock::Heading {
        level: hashes.min(4) as u8,
        inlines: parse_markdown_inlines(cleaned),
    })
}

fn is_horizontal_rule(trimmed: &str) -> bool {
    let compact: Vec<char> = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.len() < 3 {
        return false;
    }
    let ch = compact[0];
    matches!(ch, '-' | '*' | '_') && compact.iter().all(|&c| c == ch)
}

fn parse_blockquote(lines: &[&str], start: usize, next_depth: usize) -> (MdBlock, usize) {
    let mut inner = Vec::new();
    let mut i = start;
    while i < lines.len() {
        let trimmed = lines[i].trim_start();
        let Some(after) = trimmed.strip_prefix('>') else {
            break;
        };
        inner.push(after.strip_prefix(' ').unwrap_or(after));
        i += 1;
    }
    (MdBlock::Blockquote(parse_blocks(&inner, next_depth)), i)
}

fn parse_list(lines: &[&str], start: usize, ordered: bool) -> (MdBlock, usize) {
    let mut items = Vec::new();
    let mut i = start;
    while i < lines.len() {
        let maybe_rest = if ordered {
            ordered_marker_rest(lines[i])
        } else {
            unordered_marker_rest(lines[i])
        };
        let Some(rest) = maybe_rest else {
            break;
        };
        items.push(parse_markdown_inlines(rest.trim()));
        i += 1;
    }
    let block = if ordered {
        MdBlock::OrderedList(items)
    } else {
        MdBlock::UnorderedList(items)
    };
    (block, i)
}

fn parse_paragraph(lines: &[&str], start: usize) -> (MdBlock, usize) {
    let mut parts = vec![lines[start].trim()];
    let mut i = start + 1;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        if trimmed.is_empty() || is_block_start(lines, i) {
            break;
        }
        parts.push(trimmed);
        i += 1;
    }
    (
        MdBlock::Paragraph(parse_markdown_inlines(&parts.join(" "))),
        i,
    )
}

fn is_block_start(lines: &[&str], idx: usize) -> bool {
    let trimmed = lines[idx].trim();
    is_horizontal_rule(trimmed)
        || try_parse_fence(lines, idx).is_some()
        || try_parse_heading(trimmed).is_some()
        || trimmed.starts_with('>')
        || unordered_marker_rest(lines[idx]).is_some()
        || ordered_marker_rest(lines[idx]).is_some()
        || try_parse_table(lines, idx).is_some()
}

fn unordered_marker_rest(line: &str) -> Option<&str> {
    let t = line.trim_start();
    let first = t.as_bytes().first().copied()?;
    if matches!(first, b'-' | b'*' | b'+') && t.as_bytes().get(1) == Some(&b' ') {
        Some(&t[2..])
    } else {
        None
    }
}

fn ordered_marker_rest(line: &str) -> Option<&str> {
    let t = line.trim_start();
    let digits = t.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 || digits > 9 {
        return None;
    }
    let sep = t.as_bytes().get(digits).copied()?;
    if matches!(sep, b'.' | b')') && t.as_bytes().get(digits + 1) == Some(&b' ') {
        Some(&t[digits + 2..])
    } else {
        None
    }
}

fn try_parse_table(lines: &[&str], start: usize) -> Option<(MdBlock, usize)> {
    if start + 1 >= lines.len() || !lines[start].contains('|') {
        return None;
    }
    let aligns = parse_table_separator(lines[start + 1])?;
    let header_cells = split_table_cells(lines[start]);
    if header_cells.is_empty() || header_cells.len() != aligns.len() {
        return None;
    }
    let headers = header_cells
        .into_iter()
        .map(|c| parse_markdown_inlines(&c))
        .collect();
    let mut rows = Vec::new();
    let mut i = start + 2;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        if trimmed.is_empty() || !trimmed.contains('|') {
            break;
        }
        let mut cells = split_table_cells(trimmed);
        cells.resize(aligns.len(), String::new());
        rows.push(
            cells
                .into_iter()
                .take(aligns.len())
                .map(|c| parse_markdown_inlines(&c))
                .collect(),
        );
        i += 1;
    }
    Some((
        MdBlock::Table {
            headers,
            aligns,
            rows,
        },
        i,
    ))
}

fn parse_table_separator(line: &str) -> Option<Vec<MdTableAlign>> {
    if !line.contains('-') {
        return None;
    }
    let cells = split_table_cells(line);
    if cells.is_empty() {
        return None;
    }
    let mut aligns = Vec::with_capacity(cells.len());
    for cell in cells {
        let t = cell.trim();
        let left = t.starts_with(':');
        let right = t.ends_with(':');
        let core = t.trim_start_matches(':').trim_end_matches(':');
        if core.len() < 3 || !core.bytes().all(|b| b == b'-') {
            return None;
        }
        aligns.push(match (left, right) {
            (true, true) => MdTableAlign::Center,
            (false, true) => MdTableAlign::End,
            _ => MdTableAlign::Start,
        });
    }
    Some(aligns)
}

fn split_table_cells(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    let inner = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut in_code = false;
    let mut escaped = false;
    for ch in inner.chars() {
        if escaped {
            cur.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '`' {
            in_code = !in_code;
            cur.push(ch);
        } else if ch == '|' && !in_code {
            cells.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    cells.push(cur.trim().to_string());
    cells
}
