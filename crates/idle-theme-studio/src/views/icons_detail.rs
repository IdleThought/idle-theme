//! View 4 companion panel: 4-size optical preview, group notes, ARIA inspector, and copy tools.

use std::sync::OnceLock;

use dioxus::prelude::*;
use idle_theme_dioxus::{
    ItAlertTone, ItBadge, ItBanner, ItButton, ItButtonGroup, ItButtonSize, ItButtonVariant, ItCard,
    ItDisclosure, ItIcon, ItInput, ItStatusDot, ItSwitch, ItTextarea, ItTone,
};
use idle_theme_icons::{
    ALL_ICONS, IconCategory, IconGroup, IconId, IconSize, IconSpec, SvgPrimitive,
};

use crate::snippets::{format_icon_rust, format_icon_ts};
use crate::state::StudioState;

/// Properties for [`IconDetailInspector`].
#[derive(Props, Clone, PartialEq)]
pub struct IconDetailInspectorProps {
    pub state: Signal<StudioState>,
    pub selected_id: IconId,
    pub preview_size: IconSize,
    pub aria_labeled: Signal<bool>,
    pub custom_aria: Signal<String>,
}

/// Detail aside for the currently selected `IconId`.
#[component]
pub fn IconDetailInspector(mut props: IconDetailInspectorProps) -> Element {
    let selected = props.selected_id;
    let size = props.preview_size;
    let spec = selected.spec();
    let style_kind = icon_style_kind(spec);
    let groups = icon_groups_for(selected);
    let labeled = *props.aria_labeled.read();
    let custom_text = props.custom_aria.read().clone();
    let effective_label = if labeled {
        let trimmed = custom_text.trim();
        if trimmed.is_empty() {
            Some(spec.aria_hint)
        } else {
            Some(trimmed)
        }
    } else {
        None
    };

    let aria_attrs = if let Some(lbl) = effective_label {
        format!("role=\"img\" aria-label=\"{lbl}\"")
    } else {
        "aria-hidden=\"true\" focusable=\"false\"".to_string()
    };
    let rendered_markup = selected.render_svg(size, effective_label);
    let rust_enum = format_icon_rust(selected);
    let rust_rsx = format!("ItIcon {{ id: IconId::{selected:?}, size: IconSize::{size:?} }}");
    let kebab_quoted = format!("\"{}\"", selected.as_str());
    let ts_snippet = format_icon_ts(selected, size);

    rsx! {
        ItCard {
            heading: "Icon Detail Inspector".to_string(),
            actions: rsx! {
                ItBadge { tone: ItTone::Accent, "{spec.category.as_str()}" }
                ItBadge {
                    tone: if style_kind == "Stroke" { ItTone::Neutral } else { ItTone::Info },
                    "{style_kind}"
                }
            },
            div { class: "studio-stack-md",
                div { class: "studio-stack-sm",
                    span { class: "studio-type-lg", "{selected:?}" }
                    span { class: "studio-mono", "slug: {spec.slug}  |  default size: {spec.default_size.px()}px ({spec.default_size.css_var()})" }
                    div { class: "studio-meta-row",
                        for grp in groups {
                            ItBadge { key: "{grp.as_str()}", tone: ItTone::Muted, "{grp.as_str()}" }
                        }
                    }
                }
                div { class: "studio-stack-sm",
                    span { class: "studio-popover-title", "Optical Sizes (4)" }
                    div { class: "studio-icon-sizes",
                        for opt in IconSize::ALL {
                            div { key: "{opt.px()}", class: "studio-icon-size-cell",
                                ItIcon {
                                    id: selected,
                                    size: opt,
                                    aria_label: effective_label.map(str::to_string),
                                }
                                span { class: "it-num studio-mono", "{opt.px()}px" }
                                span { class: "studio-mono", "{opt.css_var()}" }
                            }
                        }
                    }
                }
                div { class: "studio-stack-sm",
                    span { class: "studio-popover-title", "ARIA Inspector" }
                    ItSwitch {
                        checked: labeled,
                        label: "Labeled meaningful icon".to_string(),
                        description: "Emits role=\"img\" + aria-label instead of aria-hidden".to_string(),
                        on_toggle: move |val| props.aria_labeled.set(val),
                    }
                    if labeled {
                        ItInput {
                            value: custom_text,
                            placeholder: spec.aria_hint.to_string(),
                            aria_label: "Custom ARIA label override".to_string(),
                            oninput: move |evt: FormEvent| props.custom_aria.set(evt.value()),
                        }
                    }
                    ItBadge { tone: ItTone::Safe,
                        span { class: "studio-mono", "{aria_attrs}" }
                    }
                    ItTextarea {
                        value: rendered_markup,
                        aria_label: "Rendered icon markup preview".to_string(),
                        readonly: true,
                        rows: 6,
                    }
                }
                div { class: "studio-stack-sm",
                    span { class: "studio-popover-title", "One-Click Copy Snippets" }
                    ItButtonGroup { aria_label: "Copy icon snippets".to_string(),
                        ItButton {
                            variant: ItButtonVariant::Primary,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Copy,
                            onclick: move |_| {
                                props.state.write().trigger_copy("Rust IconId", rust_enum.clone());
                            },
                            "Copy Rust IconId"
                        }
                        ItButton {
                            variant: ItButtonVariant::Default,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Copy,
                            onclick: move |_| {
                                props.state.write().trigger_copy("ItIcon RSX", rust_rsx.clone());
                            },
                            "Copy ItIcon RSX"
                        }
                        ItButton {
                            variant: ItButtonVariant::Default,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Copy,
                            onclick: move |_| {
                                props.state.write().trigger_copy("kebab icon ID", kebab_quoted.clone());
                            },
                            "Copy Kebab ID"
                        }
                        ItButton {
                            variant: ItButtonVariant::Default,
                            size: ItButtonSize::Sm,
                            leading_icon: IconId::Copy,
                            onclick: move |_| {
                                props.state.write().trigger_copy("TypeScript icon call", ts_snippet.clone());
                            },
                            "Copy TypeScript"
                        }
                    }
                }
                ItDisclosure {
                    summary: "Group 33 & 36 Boundary Notes".to_string(),
                    div { class: "studio-stack-sm",
                        p { class: "it-settings-meta",
                            "Group 33 (status_presence_dot): Uses pure CSS .it-dot indicators instead of SVG glyphs."
                        }
                        p { class: "it-settings-meta",
                            "Group 36 (app_branding_tray): App logos, favicons, .ico files, tray bitmaps, and game emblems remain app-owned outside idle-theme-icons."
                        }
                    }
                }
            }
        }
    }
}

/// Group 33 informational banner with live CSS `.it-dot` status samples.
#[component]
pub fn Group33Banner() -> Element {
    rsx! {
        ItBanner {
            tone: ItAlertTone::Info,
            heading: "Group 33: status_presence_dot (CSS .it-dot, not SVG)".to_string(),
            div { class: "studio-stack-sm",
                span { "Status presence indicators render as pure CSS .it-dot elements rather than SVG IconId glyphs." }
                div { class: "studio-meta-row",
                    ItBadge { tone: ItTone::Safe, leading_dot: true, "Safe" }
                    ItBadge { tone: ItTone::Warn, leading_dot: true, "Warn" }
                    ItBadge { tone: ItTone::Danger, leading_dot: true, "Danger" }
                    ItBadge { tone: ItTone::Info, leading_dot: true, "Info" }
                    ItBadge { tone: ItTone::Muted, leading_dot: true, "Muted" }
                    ItStatusDot { tone: ItTone::Safe, pulse: true, aria_label: "Live pulsing dot".to_string() }
                }
            }
        }
    }
}

/// Group 36 informational banner documenting app-owned branding asset boundaries.
#[component]
pub fn Group36Banner() -> Element {
    rsx! {
        ItBanner {
            tone: ItAlertTone::Info,
            heading: "Group 36: app_branding_tray (App-Owned Brand Assets)".to_string(),
            "App logos, favicons, window .ico files, tray composite bitmaps, and game emblems remain app-owned outside idle-theme-icons."
        }
    }
}

/// Filters all [`IconSpec`] entries by search text, category, and semantic group using a cached index.
#[must_use]
pub fn filter_icons(
    query: &str,
    category: Option<IconCategory>,
    group: Option<IconGroup>,
) -> Vec<&'static IconSpec> {
    let q = query.trim().to_ascii_lowercase();
    icon_search_index()
        .iter()
        .filter(|entry| {
            if let Some(cat) = category
                && entry.spec.category != cat
            {
                return false;
            }
            if let Some(grp) = group
                && !entry.groups.contains(&grp)
            {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            entry.variant_lower.contains(&q)
                || entry.slug_lower.contains(&q)
                || entry.aria_lower.contains(&q)
                || entry.cat_lower.contains(&q)
                || entry.group_lower.contains(&q)
                || entry.groups_lower.iter().any(|g| g.contains(&q))
        })
        .map(|entry| entry.spec)
        .collect()
}

struct IconSearchEntry {
    spec: &'static IconSpec,
    variant_lower: String,
    slug_lower: String,
    aria_lower: String,
    cat_lower: String,
    group_lower: String,
    groups: Vec<IconGroup>,
    groups_lower: Vec<String>,
}

fn icon_search_index() -> &'static [IconSearchEntry] {
    static INDEX: OnceLock<Vec<IconSearchEntry>> = OnceLock::new();
    INDEX.get_or_init(|| {
        ALL_ICONS
            .iter()
            .map(|spec| {
                let groups = icon_groups_for(spec.id);
                let groups_lower = groups
                    .iter()
                    .map(|g| g.as_str().to_ascii_lowercase())
                    .collect();
                IconSearchEntry {
                    spec,
                    variant_lower: format!("{:?}", spec.id).to_ascii_lowercase(),
                    slug_lower: spec.slug.to_ascii_lowercase(),
                    aria_lower: spec.aria_hint.to_ascii_lowercase(),
                    cat_lower: spec.category.as_str().to_ascii_lowercase(),
                    group_lower: spec.group.as_str().to_ascii_lowercase(),
                    groups,
                    groups_lower,
                }
            })
            .collect()
    })
}

/// Returns all semantic action groups referencing `id`.
#[must_use]
pub fn icon_groups_for(id: IconId) -> Vec<IconGroup> {
    IconGroup::ALL
        .into_iter()
        .filter(|g| g.icons().contains(&id))
        .collect()
}

/// Classifies an icon's primitive rendering style (`Filled`, `Stroke + Fill`, or `Stroke`).
#[must_use]
pub fn icon_style_kind(spec: &IconSpec) -> &'static str {
    let mut has_filled = false;
    let mut has_stroke = false;
    for prim in spec.primitives {
        match *prim {
            SvgPrimitive::Path { filled, .. }
            | SvgPrimitive::Circle { filled, .. }
            | SvgPrimitive::Rect { filled, .. }
            | SvgPrimitive::Polyline { filled, .. }
            | SvgPrimitive::Polygon { filled, .. } => {
                if filled {
                    has_filled = true;
                } else {
                    has_stroke = true;
                }
            }
            SvgPrimitive::Line { .. } => has_stroke = true,
        }
    }
    match (has_filled, has_stroke) {
        (true, true) => "Stroke + Fill",
        (true, false) => "Filled",
        _ => "Stroke",
    }
}
