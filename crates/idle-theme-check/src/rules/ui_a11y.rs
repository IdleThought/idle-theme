//! Rules `IT003` (raw inline `<svg>`), `IT004` (banned Unicode UI icons),
//! `IT005` (Single-Tooltip native `title`), and `IT006` (button parity).

use crate::glob::matches_any_glob;
use crate::model::{LintRuleId, Severity, Violation};
use crate::rules::RuleContext;
use crate::rules::ui_theme_toggle::{
    is_non_action_button_class, is_text_theme_toggle, is_text_theme_toggle_label,
};
use crate::rules::ui_unicode::check_banned_unicode;
use crate::scan::rust::{RsxElement, RustScan};
use crate::scan::web::{HtmlScan, HtmlTag, ScriptScan};

pub use crate::rules::ui_unicode::BANNED_UNICODE_CHARS;

/// Canonical interactive button classes recognized by `IT006`.
pub const CANONICAL_BUTTON_CLASSES: &[&str] = &[
    "it-btn",
    "it-icon-btn",
    "it-tab",
    "it-segmented-btn",
    "it-nav-item",
    "it-theme-card",
    "it-swatch-btn",
    "it-radio-card",
    "it-switch",
    "it-infotip-btn",
    "it-th-btn",
    "it-slide-thumb",
    "it-chip",
    "it-hotkey-trigger",
    "it-menu-item",
    "it-pipeline-step",
    "it-repo-row-main",
];

/// Runs `IT003`..`IT006` on a scanned Rust/RSX file.
pub(crate) fn check_rust_ui(
    ctx: &RuleContext<'_>,
    rel: &str,
    scan: &RustScan,
    out: &mut Vec<Violation>,
) {
    let allow_svg = matches_any_glob(&ctx.config.allow_svg_files, rel);
    let allow_title = matches_any_glob(&ctx.config.allow_native_title_files, rel);

    for elem in &scan.elements {
        if elem.tag == "svg" && !allow_svg && !rsx_has_chart_exemption(elem) {
            ctx.emit(
                out,
                LintRuleId::It003,
                Severity::Error,
                rel,
                elem.line,
                elem.col,
                "raw inline <svg> outside idle-theme-icons (add data-it-chart=\"true\" for charts)"
                    .to_string(),
                Some("svg { ... }".to_string()),
            );
        }
        if !allow_title {
            if elem.tag == "title" {
                ctx.emit(
                    out,
                    LintRuleId::It005,
                    Severity::Error,
                    rel,
                    elem.line,
                    elem.col,
                    "native <title> element forbidden by Single-Tooltip Rule".to_string(),
                    None,
                );
            }
            for attr in &elem.attrs {
                if attr.name == "title" {
                    ctx.emit(
                        out,
                        LintRuleId::It005,
                        Severity::Error,
                        rel,
                        attr.line,
                        attr.col,
                        "native 'title:' attribute forbidden by Single-Tooltip Rule".to_string(),
                        None,
                    );
                }
            }
        }
        if elem.tag == "button" {
            check_rsx_button(ctx, rel, elem, out);
        } else if elem.tag == "ItButton"
            && is_text_theme_toggle(&elem.text_literals, elem.has_unresolved_text)
        {
            ctx.emit(
                out,
                LintRuleId::It006,
                Severity::Error,
                rel,
                elem.line,
                elem.col,
                "text-only Light/Dark theme toggle button violates icon-only guideline (use ItThemeToggle with IconId::Sun / IconId::Moon)".to_string(),
                Some(elem.text_literals.join(" / ")),
            );
        }
    }

    for s in &scan.strings {
        check_banned_unicode(ctx, rel, &s.value, s.line, s.col, out);
        if !allow_svg && contains_raw_svg_markup(&s.value) {
            ctx.emit(
                out,
                LintRuleId::It003,
                Severity::Error,
                rel,
                s.line,
                s.col,
                "raw inline SVG markup in string literal".to_string(),
                None,
            );
        }
    }
}

/// Runs `IT003`..`IT006` on a scanned HTML file.
pub(crate) fn check_html_ui(
    ctx: &RuleContext<'_>,
    rel: &str,
    scan: &HtmlScan,
    out: &mut Vec<Violation>,
) {
    let allow_svg = matches_any_glob(&ctx.config.allow_svg_files, rel);
    let allow_title = matches_any_glob(&ctx.config.allow_native_title_files, rel);
    for tag in &scan.tags {
        check_html_tag(ctx, rel, tag, allow_svg, allow_title, out);
    }
    for text in &scan.texts {
        check_banned_unicode(ctx, rel, &text.text, text.line, text.col, out);
    }
}

/// Runs `IT003`..`IT006` on a scanned JS/TS file.
pub(crate) fn check_script_ui(
    ctx: &RuleContext<'_>,
    rel: &str,
    scan: &ScriptScan,
    out: &mut Vec<Violation>,
) {
    let allow_svg = matches_any_glob(&ctx.config.allow_svg_files, rel);
    let allow_title = matches_any_glob(&ctx.config.allow_native_title_files, rel);

    for tag in &scan.tags {
        check_html_tag(ctx, rel, tag, allow_svg, allow_title, out);
    }
    if !allow_svg {
        for &(line, col) in &scan.create_svg_ns {
            ctx.emit(
                out,
                LintRuleId::It003,
                Severity::Error,
                rel,
                line,
                col,
                "raw SVG creation via createElementNS outside idle-theme-icons".to_string(),
                None,
            );
        }
    }
    if !allow_title {
        for (line, col, snip) in &scan.title_assignments {
            ctx.emit(
                out,
                LintRuleId::It005,
                Severity::Error,
                rel,
                *line,
                *col,
                "native DOM title assignment forbidden by Single-Tooltip Rule".to_string(),
                Some(snip.clone()),
            );
        }
    }
    for site in &scan.button_creates {
        check_button_classes(
            ctx,
            rel,
            &site.classes,
            site.has_aria_label,
            site.line,
            site.col,
            out,
        );
        if !site
            .classes
            .iter()
            .any(|c| is_non_action_button_class(c.as_str()))
            && is_text_theme_toggle(&site.text_literals, false)
        {
            ctx.emit(
                out,
                LintRuleId::It006,
                Severity::Error,
                rel,
                site.line,
                site.col,
                "text-only Light/Dark theme toggle button violates icon-only guideline (use createItThemeToggle with IconId::Sun / IconId::Moon)".to_string(),
                Some(site.text_literals.join(" / ")),
            );
        }
    }
    for span in &scan.strings {
        check_banned_unicode(ctx, rel, &span.text, span.line, span.col, out);
    }
}

fn check_html_tag(
    ctx: &RuleContext<'_>,
    rel: &str,
    tag: &HtmlTag,
    allow_svg: bool,
    allow_title: bool,
    out: &mut Vec<Violation>,
) {
    if tag.name == "svg" && !allow_svg && tag.attr("data-it-chart") != Some("true") {
        ctx.emit(
            out,
            LintRuleId::It003,
            Severity::Error,
            rel,
            tag.line,
            tag.col,
            "raw inline <svg> outside idle-theme-icons (add data-it-chart=\"true\" for charts)"
                .to_string(),
            None,
        );
    }
    if !allow_title {
        if tag.name == "title" && !tag.in_head {
            ctx.emit(
                out,
                LintRuleId::It005,
                Severity::Error,
                rel,
                tag.line,
                tag.col,
                "native <title> element forbidden by Single-Tooltip Rule".to_string(),
                None,
            );
        }
        if tag.attr("title").is_some() {
            ctx.emit(
                out,
                LintRuleId::It005,
                Severity::Error,
                rel,
                tag.line,
                tag.col,
                "native 'title=' attribute forbidden by Single-Tooltip Rule".to_string(),
                None,
            );
        }
    }
    if tag.name == "button" {
        let classes: Vec<String> = tag
            .attr("class")
            .map(|v| v.split_whitespace().map(str::to_string).collect())
            .unwrap_or_default();
        let has_aria = tag.attr("aria-label").is_some();
        check_button_classes(ctx, rel, &classes, has_aria, tag.line, tag.col, out);
        if !classes
            .iter()
            .any(|c| is_non_action_button_class(c.as_str()))
            && !tag.inner_text.is_empty()
            && is_text_theme_toggle_label(&tag.inner_text)
        {
            ctx.emit(
                out,
                LintRuleId::It006,
                Severity::Error,
                rel,
                tag.line,
                tag.col,
                "text-only Light/Dark theme toggle button violates icon-only guideline (use ItThemeToggle / createItThemeToggle with Sun / Moon icons)".to_string(),
                Some(tag.inner_text.clone()),
            );
        }
    }
}

fn check_rsx_button(ctx: &RuleContext<'_>, rel: &str, elem: &RsxElement, out: &mut Vec<Violation>) {
    let mut classes = Vec::new();
    let mut has_aria = false;
    for attr in &elem.attrs {
        if attr.name == "class" {
            for val in &attr.value_literals {
                for tok in val.split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_') {
                    if !tok.is_empty() {
                        classes.push(tok.to_string());
                    }
                }
            }
        } else if attr.name == "aria_label" || attr.name == "aria-label" {
            has_aria = true;
        }
    }
    check_button_classes(ctx, rel, &classes, has_aria, elem.line, elem.col, out);
    if !classes
        .iter()
        .any(|c| is_non_action_button_class(c.as_str()))
        && is_text_theme_toggle(&elem.text_literals, elem.has_unresolved_text)
    {
        ctx.emit(
            out,
            LintRuleId::It006,
            Severity::Error,
            rel,
            elem.line,
            elem.col,
            "text-only Light/Dark theme toggle button violates icon-only guideline (use ItThemeToggle with IconId::Sun / IconId::Moon)".to_string(),
            Some(elem.text_literals.join(" / ")),
        );
    }
}

fn check_button_classes(
    ctx: &RuleContext<'_>,
    rel: &str,
    classes: &[String],
    has_aria_label: bool,
    line: usize,
    col: usize,
    out: &mut Vec<Violation>,
) {
    let has_canonical = classes
        .iter()
        .any(|c| CANONICAL_BUTTON_CLASSES.contains(&c.as_str()));
    if !has_canonical {
        ctx.emit(
            out,
            LintRuleId::It006,
            Severity::Error,
            rel,
            line,
            col,
            "button lacks a canonical '.it-*' interactive class (Button Parity Rule)".to_string(),
            Some(classes.join(" ")),
        );
    }
    let is_icon_btn = classes.iter().any(|c| c == "it-icon-btn");
    if is_icon_btn && !has_aria_label {
        ctx.emit(
            out,
            LintRuleId::It006,
            Severity::Error,
            rel,
            line,
            col,
            "'.it-icon-btn' must include an 'aria-label' / 'aria_label' attribute".to_string(),
            None,
        );
    }
}

fn rsx_has_chart_exemption(elem: &RsxElement) -> bool {
    elem.attrs.iter().any(|attr| {
        (attr.name == "data-it-chart" || attr.name == "data_it_chart")
            && attr.value_literals.iter().any(|v| v == "true")
    })
}

fn contains_raw_svg_markup(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    if let Some(pos) = lower.find("<svg") {
        let next = lower[pos + 4..].chars().next();
        if matches!(next, Some(' ' | '\t' | '\n' | '>' | '/')) {
            return !lower.contains("data-it-chart=\"true\"")
                && !lower.contains("data-it-chart='true'");
        }
    }
    false
}
