//! Canonical deterministic replacement mappings shared by `advice` and `fix` handlers.

use std::collections::BTreeMap;

use idle_theme_css::LEGACY_ALIAS_CSS;

use crate::scan::css::{extract_var_refs, parse_css};

/// Builds `--legacy-name -> --it-canonical` map from `LEGACY_ALIAS_CSS`.
#[must_use]
pub(crate) fn legacy_var_map() -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let doc = parse_css(LEGACY_ALIAS_CSS);
    for decl in doc.declarations {
        if !decl.property.starts_with("--") || decl.property.starts_with("--it-") {
            continue;
        }
        if let Some(target) = extract_var_refs(&decl.value)
            .into_iter()
            .find(|name| name.starts_with("--it-"))
        {
            map.insert(decl.property, target);
        }
    }
    map
}

/// Maps physical CSS directional properties (`IT019`) to logical equivalents.
#[must_use]
pub(crate) fn logical_property_name(prop: &str) -> Option<&'static str> {
    match prop {
        "padding-left" => Some("padding-inline-start"),
        "padding-right" => Some("padding-inline-end"),
        "margin-left" => Some("margin-inline-start"),
        "margin-right" => Some("margin-inline-end"),
        "border-left" => Some("border-inline-start"),
        "border-right" => Some("border-inline-end"),
        "border-left-width" => Some("border-inline-start-width"),
        "border-right-width" => Some("border-inline-end-width"),
        "border-left-style" => Some("border-inline-start-style"),
        "border-right-style" => Some("border-inline-end-style"),
        "border-left-color" => Some("border-inline-start-color"),
        "border-right-color" => Some("border-inline-end-color"),
        "border-top-left-radius" => Some("border-start-start-radius"),
        "border-top-right-radius" => Some("border-start-end-radius"),
        "border-bottom-left-radius" => Some("border-end-start-radius"),
        "border-bottom-right-radius" => Some("border-end-end-radius"),
        _ => None,
    }
}

/// Maps physical `text-align` values (`left` / `right`) to logical `start` / `end`.
#[must_use]
pub(crate) fn logical_text_align(val: &str) -> Option<&'static str> {
    match val.trim().to_ascii_lowercase().as_str() {
        "left" => Some("start"),
        "right" => Some("end"),
        _ => None,
    }
}

/// Maps legacy attribute key (`glass`/`glow`/`corners`/`density`) to `(kebab, snake, dataset)`.
#[must_use]
pub(crate) fn legacy_data_attr_target(
    key: &str,
) -> Option<(&'static str, &'static str, &'static str)> {
    match key {
        "glass" | "data-glass" | "data_glass" => {
            Some(("data-it-glass", "data_it_glass", "itGlass"))
        }
        "glow" | "data-glow" | "data_glow" => Some(("data-it-glow", "data_it_glow", "itGlow")),
        "corners" | "data-corners" | "data_corners" => {
            Some(("data-it-corners", "data_it_corners", "itCorners"))
        }
        "density" | "data-density" | "data_density" => {
            Some(("data-it-density", "data_it_density", "itDensity"))
        }
        _ => None,
    }
}

/// Maps a raw CSS dimension or z-index token (`IT002`) to a canonical `var(--it-*)` token.
#[must_use]
pub(crate) fn suggest_dimension_token(property: &str, raw_token: &str) -> Option<String> {
    let prop = property.trim().to_ascii_lowercase();
    let tok = raw_token.trim().trim_matches(',');
    if prop == "z-index" {
        return suggest_z_index_token(tok);
    }
    let px = parse_length_px(tok)?;
    if prop == "border-radius" || (prop.starts_with("border-") && prop.ends_with("-radius")) {
        return suggest_radius_token(px);
    }
    if prop == "font-size" {
        return suggest_font_size_token(px);
    }
    if matches!(
        prop.as_str(),
        "gap" | "row-gap" | "column-gap" | "margin" | "padding"
    ) || prop.starts_with("margin-")
        || prop.starts_with("padding-")
    {
        return suggest_spacing_token(px);
    }
    None
}

fn suggest_z_index_token(tok: &str) -> Option<String> {
    let z = tok.parse::<i32>().ok()?;
    if z == 0 {
        return None;
    }
    let var_name = if z < 0 {
        "--it-z-leaf"
    } else if z <= 9 {
        "--it-z-raised"
    } else if z <= 17 {
        "--it-z-sidebar"
    } else if z <= 22 {
        "--it-z-topbar"
    } else if z <= 39 {
        "--it-z-banner"
    } else if z <= 67 {
        "--it-z-drawer"
    } else if z <= 99 {
        "--it-z-modal"
    } else if z <= 139 {
        "--it-z-popover"
    } else if z <= 174 {
        "--it-z-toast"
    } else if z <= 194 {
        "--it-z-tooltip"
    } else {
        "--it-z-shutdown"
    };
    Some(format!("var({var_name})"))
}

fn parse_length_px(tok: &str) -> Option<f64> {
    let lower = tok.to_ascii_lowercase();
    if let Some(raw) = lower.strip_suffix("px") {
        let v = raw.parse::<f64>().ok()?;
        return v.is_finite().then_some(v);
    }
    if let Some(raw) = lower.strip_suffix("rem") {
        let v = raw.parse::<f64>().ok()?;
        return v.is_finite().then_some(v * 16.0);
    }
    None
}

fn suggest_radius_token(px: f64) -> Option<String> {
    if px <= 0.0 {
        return None;
    }
    let var_name = if px <= 5.0 {
        "--it-radius-xs"
    } else if px <= 8.0 {
        "--it-radius-sm"
    } else if px <= 12.0 {
        "--it-radius-md"
    } else if px <= 24.0 {
        "--it-radius-lg"
    } else {
        "--it-radius-pill"
    };
    Some(format!("var({var_name})"))
}

fn suggest_font_size_token(px: f64) -> Option<String> {
    if px <= 0.0 || px > 36.0 {
        return None;
    }
    let var_name = if px <= 12.5 {
        "--it-text-xs"
    } else if px <= 13.5 {
        "--it-text-sm"
    } else if px <= 14.6 {
        "--it-text-base"
    } else if px <= 16.6 {
        "--it-text-md"
    } else if px <= 19.8 {
        "--it-text-lg"
    } else if px <= 24.0 {
        "--it-text-xl"
    } else {
        "--it-text-2xl"
    };
    Some(format!("var({var_name})"))
}

fn suggest_spacing_token(px: f64) -> Option<String> {
    let abs = px.abs();
    if abs <= 0.0 || abs > 48.0 {
        return None;
    }
    let var_name = if abs <= 6.0 {
        "--it-space-1"
    } else if abs <= 10.0 {
        "--it-space-2"
    } else if abs <= 14.0 {
        "--it-space-3"
    } else if abs <= 18.0 {
        "--it-space-4"
    } else if abs <= 22.0 {
        "--it-space-5"
    } else if abs <= 28.0 {
        "--it-space-6"
    } else {
        "--it-space-8"
    };
    if px < 0.0 {
        Some(format!("calc(var({var_name}) * -1)"))
    } else {
        Some(format!("var({var_name})"))
    }
}
