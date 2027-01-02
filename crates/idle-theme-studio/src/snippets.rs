//! Deterministic Rust, JSON, CSS, icon, and proposal snippet formatters for Studio exports.

use core::fmt::Write as _;

use idle_theme_core::{HexColor, ThemeDefinition, ThemeKind};
use idle_theme_icons::{IconId, IconSize};

/// Serializes a `ThemeDefinition` as pretty-printed canonical JSON.
pub fn format_theme_json(def: &ThemeDefinition) -> Result<String, String> {
    def.to_json_pretty()
        .map_err(|err| format!("export theme JSON failed: {err}"))
}

/// Emits a paste-ready `pub const <UPPER_SNAKE>: ThemeDefinition` literal for `idle-theme-core`.
#[must_use]
pub fn format_rust_palette_const(def: &ThemeDefinition) -> String {
    let const_name = to_upper_snake(def.id.as_str());
    let kind = match def.kind {
        ThemeKind::Dark => "ThemeKind::Dark",
        ThemeKind::Light => "ThemeKind::Light",
    };
    let mut out = String::with_capacity(1024);
    let _ = writeln!(
        out,
        "pub const {const_name}: ThemeDefinition = ThemeDefinition {{"
    );
    let _ = writeln!(out, "    id: ThemeId::from_static({:?}),", def.id.as_str());
    let _ = writeln!(out, "    name: Cow::Borrowed({:?}),", def.name.as_ref());
    let _ = writeln!(out, "    kind: {kind},");
    let _ = writeln!(out, "    palette: ThemePalette {{");
    for (slot, color) in def.palette.slots() {
        let packed = pack_hex_u32(color);
        let _ = writeln!(
            out,
            "        {slot}: HexColor::from_hex_u32(0x{packed:06x}),"
        );
    }
    let _ = writeln!(out, "    }},");
    let _ = writeln!(out, "    is_builtin: true,");
    out.push_str("};\n");
    out
}

/// Formats a Rust enum path snippet for an icon identifier.
#[must_use]
pub fn format_icon_rust(id: IconId) -> String {
    format!("IconId::{id:?}")
}

/// Formats a TypeScript bridge helper call for an icon identifier and optical size.
#[must_use]
pub fn format_icon_ts(id: IconId, size: IconSize) -> String {
    format!("createItIcon('{}', {})", id.as_str(), size.px())
}

/// Formats a canonical CSS custom property reference (`var(--it-...)`).
#[must_use]
pub fn format_css_var_ref(var_name: &str) -> String {
    let trimmed = var_name.trim();
    if trimmed.starts_with("var(") {
        trimmed.to_string()
    } else if trimmed.starts_with("--") {
        format!("var({trimmed})")
    } else {
        format!("var(--it-{trimmed})")
    }
}

/// Emits the verbatim `[IDLE-THEME PROPOSAL]` block matching `ai/AI_UI_CONTRACT.md`.
#[must_use]
pub fn format_proposal_template(app_id: &str) -> String {
    format!(
        "[IDLE-THEME PROPOSAL]\n\
         - Consuming App & Screen: {app_id} — <repo-relative file path / route>\n\
         - Gap Type: <Component | Variant | Token | Icon | Domain Namespace Extension>\n\
         - Requested Name: <e.g., IconId::Filter / .it-stepper / --it-z-banner>\n\
         - Closest Existing Primitive: <existing It* / IconId / --it-* token and why it falls short>\n\
         - Scope Assessment: <Reusable across 2+ apps (add to idle-theme) | App-domain only (allowlist in idle-theme-check.toml)>\n\
         - Proposed Spec: <API/props, states, Comfortable vs Compact sizing, ARIA/keyboard, WCAG notes>\n\
         - Workaround Blocked: Confirm whether I should (A) add this to idle-theme & tag a release, (B) allowlist as app-domain in idle-theme-check.toml, or (C) reuse the closest existing primitive.\n"
    )
}

const fn pack_hex_u32(color: HexColor) -> u32 {
    let [r, g, b] = color.as_rgb_array();
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

/// Zero-allocation ASCII case-insensitive substring check (`needle_lower` must be lowercase).
pub(crate) fn contains_ascii_ci(haystack: &str, needle_lower: &str) -> bool {
    let n = needle_lower.as_bytes();
    if n.is_empty() {
        return true;
    }
    haystack
        .as_bytes()
        .windows(n.len())
        .any(|w| w.iter().zip(n).all(|(a, b)| a.to_ascii_lowercase() == *b))
}

fn to_upper_snake(id: &str) -> String {
    let mut out = String::with_capacity(id.len());
    for ch in id.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_uppercase());
        } else if !out.ends_with('_') && !out.is_empty() {
            out.push('_');
        }
    }
    while out.ends_with('_') {
        out.pop();
    }
    if out.is_empty() {
        String::from("CUSTOM_THEME")
    } else {
        out
    }
}
