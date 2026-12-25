//! Rule `IT004`: banned Unicode UI icon glyphs (ASCII-escaped source).

use crate::model::{LintRuleId, Severity, Violation};
use crate::rules::RuleContext;

/// Exact Unicode UI glyphs forbidden in markup/UI strings (`IT004`, ASCII-escaped source).
pub const BANNED_UNICODE_CHARS: &[char] = &[
    '\u{2699}',
    '\u{2600}',
    '\u{1F319}',
    '\u{263E}',
    '\u{1F50D}',
    '\u{1F3E0}',
    '\u{1F465}',
    '\u{2694}',
    '\u{1F3AF}',
    '\u{1F9EA}',
    '\u{1F9E0}',
    '\u{1F6E1}',
    '\u{1F510}',
    '\u{1F4CC}',
    '\u{1F4DC}',
    '\u{1F4BE}',
    '\u{1F4C1}',
    '\u{1F4CB}',
    '\u{1F5D1}',
    '\u{1F3B2}',
    '\u{1F3C6}',
    '\u{1F4CA}',
    '\u{1F4C8}',
    '\u{26A1}',
    '\u{1F321}',
    '\u{2709}',
    '\u{25B6}',
    '\u{23F8}',
    '\u{25A0}',
    '\u{21BB}',
    '\u{2713}',
    '\u{00D7}',
    '\u{2715}',
    '\u{26A0}',
    '\u{2605}',
    '\u{2606}',
    '\u{25BE}',
    '\u{25B4}',
    '\u{25B8}',
    '\u{25B2}',
    '\u{25BC}',
    '\u{22EF}',
    '\u{22EE}',
    '\u{21C4}',
    '\u{2194}',
    '\u{2039}',
    '\u{203A}',
    '\u{2212}',
    '\u{2B07}',
    '\u{2B06}',
    '\u{1F501}',
    '\u{25CF}',
    '\u{25CB}',
];

const BULLET_CHAR: char = '\u{2022}';

pub(crate) fn check_banned_unicode(
    ctx: &RuleContext<'_>,
    rel: &str,
    text: &str,
    line: usize,
    col: usize,
    out: &mut Vec<Violation>,
) {
    if ctx
        .config
        .allow_unicode_patterns
        .iter()
        .any(|pat| text.contains(pat.as_str()))
    {
        return;
    }
    if has_triple_bullet(text) {
        let msg = "banned triple-bullet UI icon glyph (use IconId::MoreHorizontal)".to_string();
        ctx.emit(
            out,
            LintRuleId::It004,
            Severity::Error,
            rel,
            line,
            col,
            msg,
            None,
        );
    }
    for ch in text.chars().filter(|c| *c != '\u{FE0F}') {
        if BANNED_UNICODE_CHARS.contains(&ch) {
            let msg = format!(
                "banned Unicode UI icon U+{:04X} (use idle-theme-icons::IconId)",
                ch as u32
            );
            ctx.emit(
                out,
                LintRuleId::It004,
                Severity::Error,
                rel,
                line,
                col,
                msg,
                None,
            );
            break;
        }
    }
}

fn has_triple_bullet(text: &str) -> bool {
    let mut run = 0usize;
    for ch in text.chars() {
        run = if ch == BULLET_CHAR { run + 1 } else { 0 };
        if run >= 3 {
            return true;
        }
    }
    false
}
