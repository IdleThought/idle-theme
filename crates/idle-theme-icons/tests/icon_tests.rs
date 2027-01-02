//! Integration tests for `idle-theme-icons`: catalog coverage, SVG hygiene, bounds, and ARIA.

use std::collections::BTreeSet;
use std::str::FromStr;

use idle_theme_icons::{
    ALL_ICONS, IconCategory, IconGroup, IconGroupDisposition, IconId, IconSize, STROKE_LINECAP,
    STROKE_LINEJOIN, STROKE_WIDTH, SvgPrimitive, VIEWBOX, render_inner_svg, render_svg,
};

#[test]
fn exhaustive_93_icons_and_37_semantic_groups() {
    assert_eq!(IconId::ALL.len(), 102);
    assert_eq!(ALL_ICONS.len(), 102);
    assert_eq!(IconGroup::ALL.len(), 37);
    assert_eq!(IconCategory::ALL.len(), 4);

    let mut slugs = BTreeSet::new();
    let mut all_ids = BTreeSet::new();
    for (idx, id) in IconId::ALL.iter().copied().enumerate() {
        let spec = &ALL_ICONS[idx];
        assert_eq!(spec.id, id, "ALL_ICONS must match IconId::ALL order");
        assert_eq!(id.spec(), spec);
        assert!(all_ids.insert(id.as_str()), "duplicate icon id");
        assert!(slugs.insert(spec.slug), "duplicate slug {}", spec.slug);
        assert!(!spec.slug.is_empty());
        assert!(
            spec.slug
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
            "slug must be lowercase kebab-case: {}",
            spec.slug
        );
        assert!(
            !spec.slug.starts_with('-') && !spec.slug.ends_with('-') && !spec.slug.contains("--"),
            "malformed kebab-case slug: {}",
            spec.slug
        );
        assert!(!spec.aria_hint.trim().is_empty());
        assert!(!spec.primitives.is_empty());
        assert_eq!(IconId::from_slug(spec.slug), Some(id));
        assert_eq!(IconId::from_str(spec.slug), Ok(id));
        assert_eq!(id.to_string(), spec.slug);
    }

    assert_eq!(IconId::from_slug("does-not-exist"), None);
    assert!(IconId::from_str("SETTINGS").is_err());
    assert!(IconId::from_str("").is_err());

    let mut group_names = BTreeSet::new();
    let mut covered_ids = BTreeSet::new();
    let mut svg_group_count = 0usize;
    for group in IconGroup::ALL {
        assert!(
            group_names.insert(group.as_str()),
            "duplicate group {}",
            group.as_str()
        );
        match group.disposition() {
            IconGroupDisposition::Svg => {
                svg_group_count += 1;
                assert!(
                    !group.icons().is_empty(),
                    "SVG group {} must map to icons",
                    group.as_str()
                );
                for icon in group.icons() {
                    covered_ids.insert(icon.as_str());
                }
            }
            IconGroupDisposition::CssStatusDot => {
                assert_eq!(group, IconGroup::StatusPresenceDot);
                assert!(group.icons().is_empty());
            }
            IconGroupDisposition::AppOwnedBrand => {
                assert_eq!(group, IconGroup::AppBrandingTray);
                assert!(group.icons().is_empty());
            }
        }
    }

    assert_eq!(svg_group_count, 35);
    assert_eq!(covered_ids, all_ids);
}

#[test]
fn audio_voice_icons_parse_and_group_correctly() {
    let expected = [
        ("mic", IconId::Mic),
        ("mic-off", IconId::MicOff),
        ("headphones", IconId::Headphones),
        ("headphones-off", IconId::HeadphonesOff),
        ("volume", IconId::Volume),
        ("volume-mute", IconId::VolumeMute),
        ("volume-low", IconId::VolumeLow),
        ("phone", IconId::Phone),
        ("phone-call", IconId::PhoneCall),
        ("phone-off", IconId::PhoneOff),
        ("phone-incoming", IconId::PhoneIncoming),
        ("phone-missed", IconId::PhoneMissed),
    ];
    assert_eq!(IconGroup::AudioVoice.as_str(), "audio_voice");
    assert_eq!(IconGroup::AudioVoice.icons().len(), 12);
    for (slug, id) in expected {
        assert_eq!(IconId::from_slug(slug), Some(id));
        assert_eq!(id.spec().group, IconGroup::AudioVoice);
        assert_eq!(id.spec().category, IconCategory::Domain);
    }
    assert_eq!(IconId::from_slug("user-plus"), Some(IconId::UserPlus));
    assert_eq!(IconId::UserPlus.spec().group, IconGroup::AddPinCreate);
    assert_eq!(IconId::UserPlus.spec().category, IconCategory::Actions);
}

#[test]
fn orchestration_icons_parse_and_group_correctly() {
    let expected = [
        (
            "clock",
            IconId::Clock,
            IconCategory::Nav,
            IconGroup::ActivityTelemetry,
        ),
        (
            "maximize",
            IconId::Maximize,
            IconCategory::Nav,
            IconGroup::ExpandCollapseChevron,
        ),
        (
            "paperclip",
            IconId::Paperclip,
            IconCategory::Actions,
            IconGroup::SaveExportImport,
        ),
        (
            "git-branch",
            IconId::GitBranch,
            IconCategory::Domain,
            IconGroup::ConsoleTerminal,
        ),
        (
            "git-commit",
            IconId::GitCommit,
            IconCategory::Domain,
            IconGroup::ConsoleTerminal,
        ),
        (
            "video",
            IconId::Video,
            IconCategory::Domain,
            IconGroup::HardwareMonitors,
        ),
        (
            "folder-git",
            IconId::FolderGit,
            IconCategory::Domain,
            IconGroup::ConsoleTerminal,
        ),
        (
            "sparkles",
            IconId::Sparkles,
            IconCategory::Lab,
            IconGroup::LabExperiments,
        ),
        (
            "bot",
            IconId::Bot,
            IconCategory::Lab,
            IconGroup::LabExperiments,
        ),
        (
            "file",
            IconId::File,
            IconCategory::Actions,
            IconGroup::SaveExportImport,
        ),
        (
            "image",
            IconId::Image,
            IconCategory::Domain,
            IconGroup::HardwareMonitors,
        ),
    ];
    for (slug, id, cat, group) in expected {
        assert_eq!(IconId::from_slug(slug), Some(id));
        assert_eq!(id.spec().category, cat);
        assert_eq!(id.spec().group, group);
        assert!(group.icons().contains(&id));
    }
}

#[test]
fn notification_visibility_and_guide_icons_parse_and_group_correctly() {
    let expected = [
        (
            "help-circle",
            IconId::HelpCircle,
            IconCategory::Nav,
            IconGroup::InfoHelp,
        ),
        ("info", IconId::Info, IconCategory::Nav, IconGroup::InfoHelp),
        (
            "eye",
            IconId::Eye,
            IconCategory::Actions,
            IconGroup::SafetyShield,
        ),
        (
            "eye-off",
            IconId::EyeOff,
            IconCategory::Actions,
            IconGroup::SafetyShield,
        ),
        (
            "bell",
            IconId::Bell,
            IconCategory::Domain,
            IconGroup::InboxNotifications,
        ),
        (
            "bell-off",
            IconId::BellOff,
            IconCategory::Domain,
            IconGroup::InboxNotifications,
        ),
        (
            "message-square",
            IconId::MessageSquare,
            IconCategory::Domain,
            IconGroup::InboxNotifications,
        ),
        (
            "send",
            IconId::Send,
            IconCategory::Domain,
            IconGroup::SendShare,
        ),
        (
            "plug",
            IconId::Plug,
            IconCategory::Domain,
            IconGroup::SendShare,
        ),
    ];
    for (slug, id, cat, group) in expected {
        assert_eq!(IconId::from_slug(slug), Some(id));
        assert_eq!(id.spec().category, cat);
        assert_eq!(id.spec().group, group);
        assert!(group.icons().contains(&id));
    }
}

#[test]
fn category_counts_match_plan_contract() {
    let nav = ALL_ICONS
        .iter()
        .filter(|s| s.category == IconCategory::Nav)
        .count();
    let actions = ALL_ICONS
        .iter()
        .filter(|s| s.category == IconCategory::Actions)
        .count();
    let domain = ALL_ICONS
        .iter()
        .filter(|s| s.category == IconCategory::Domain)
        .count();
    let lab = ALL_ICONS
        .iter()
        .filter(|s| s.category == IconCategory::Lab)
        .count();
    assert_eq!((nav, actions, domain, lab), (24, 26, 39, 13));
    assert_eq!(nav + actions + domain + lab, 102);
}

#[test]
fn all_svgs_well_formed_uniform_and_clean() {
    let filled_allowed: BTreeSet<&str> = [
        "play",
        "stop",
        "more-horizontal",
        "grip-vertical",
        "star-filled",
    ]
    .into_iter()
    .collect();

    for id in IconId::ALL {
        let svg = render_svg(id, IconSize::Sm, None);
        let slug = id.as_str();

        assert!(svg.is_ascii(), "icon {slug} contains non-ASCII characters");
        assert!(svg.starts_with("<svg "), "icon {slug} missing <svg opener");
        assert!(svg.ends_with("</svg>"), "icon {slug} missing </svg> closer");
        assert_eq!(svg.matches("<svg ").count(), 1);
        assert_eq!(svg.matches("</svg>").count(), 1);

        let expected_attrs = [
            format!("viewBox=\"{VIEWBOX}\""),
            "fill=\"none\"".to_string(),
            "stroke=\"currentColor\"".to_string(),
            format!("stroke-width=\"{STROKE_WIDTH}\""),
            format!("stroke-linecap=\"{STROKE_LINECAP}\""),
            format!("stroke-linejoin=\"{STROKE_LINEJOIN}\""),
            "class=\"it-icon\"".to_string(),
        ];
        for attr in &expected_attrs {
            assert!(svg.contains(attr), "icon {slug} missing {attr}: {svg}");
        }

        let lower = svg.to_ascii_lowercase();
        for forbidden in [
            "#", "rgb(", "rgba(", "hsl(", "hsla(", "oklch(", "<script", "<title", " title=",
            "onload=", "onclick=", "onerror=", "onhover=", "onfocus=",
        ] {
            assert!(
                !lower.contains(forbidden),
                "icon {slug} contains forbidden token '{forbidden}': {svg}"
            );
        }

        let inner = render_inner_svg(id);
        assert!(!inner.is_empty());
        assert_balanced_self_closing_tags(&inner, slug);
        assert_eq!(
            svg.matches('<').count(),
            svg.matches('>').count(),
            "unbalanced angle brackets in {slug}"
        );

        let has_filled = id.primitives().iter().any(|p| match *p {
            SvgPrimitive::Path { filled, .. }
            | SvgPrimitive::Circle { filled, .. }
            | SvgPrimitive::Rect { filled, .. }
            | SvgPrimitive::Polyline { filled, .. }
            | SvgPrimitive::Polygon { filled, .. } => filled,
            SvgPrimitive::Line { .. } => false,
        });
        assert_eq!(
            has_filled,
            filled_allowed.contains(slug),
            "unexpected filled flag for icon {slug}"
        );
    }
}

#[test]
fn all_primitives_stay_within_safe_viewbox_grid() {
    for id in IconId::ALL {
        let slug = id.as_str();
        for prim in id.primitives() {
            match *prim {
                SvgPrimitive::Circle { cx, cy, r, .. } => {
                    assert!(r > 0.0, "{slug}: circle radius must be positive");
                    assert_coord(cx - r, slug, "circle min x");
                    assert_coord(cx + r, slug, "circle max x");
                    assert_coord(cy - r, slug, "circle min y");
                    assert_coord(cy + r, slug, "circle max y");
                }
                SvgPrimitive::Line { x1, y1, x2, y2 } => {
                    for v in [x1, y1, x2, y2] {
                        assert_coord(v, slug, "line endpoint");
                    }
                }
                SvgPrimitive::Rect {
                    x,
                    y,
                    width,
                    height,
                    rx,
                    ..
                } => {
                    assert!(width > 0.0 && height > 0.0 && rx >= 0.0);
                    assert_coord(x, slug, "rect x");
                    assert_coord(y, slug, "rect y");
                    assert_coord(x + width, slug, "rect max x");
                    assert_coord(y + height, slug, "rect max y");
                }
                SvgPrimitive::Polyline { points, .. } | SvgPrimitive::Polygon { points, .. } => {
                    let nums: Vec<f32> = points
                        .split_whitespace()
                        .map(|tok| tok.parse::<f32>().expect("numeric point"))
                        .collect();
                    assert!(
                        nums.len() >= 4 && nums.len().is_multiple_of(2),
                        "{slug}: bad points"
                    );
                    for v in nums {
                        assert_coord(v, slug, "poly point");
                    }
                }
                SvgPrimitive::Path { d, .. } => validate_path_bounds(d, slug),
            }
        }
    }
}

#[test]
fn accessibility_sizes_escaping_and_determinism() {
    for empty in [None, Some(""), Some("   ")] {
        let svg = render_svg(IconId::Settings, IconSize::Sm, empty);
        assert!(svg.contains("aria-hidden=\"true\""));
        assert!(svg.contains("focusable=\"false\""));
        assert!(!svg.contains("role=\"img\""));
        assert!(!svg.contains("aria-label="));
    }

    let labeled = render_svg(IconId::Settings, IconSize::Md, Some("Open settings"));
    assert!(labeled.contains("role=\"img\" aria-label=\"Open settings\""));
    assert!(!labeled.contains("aria-hidden="));
    assert!(!labeled.contains("focusable="));

    let escaped = render_svg(IconId::Info, IconSize::Lg, Some("A & B <\"C\"> 'D'"));
    assert!(escaped.contains("aria-label=\"A &amp; B &lt;&quot;C&quot;&gt; &#39;D&#39;\""));

    let expected_sizes = [
        (IconSize::Xs, 14, "--it-icon-xs"),
        (IconSize::Sm, 16, "--it-icon-sm"),
        (IconSize::Md, 20, "--it-icon-md"),
        (IconSize::Lg, 24, "--it-icon-lg"),
    ];
    for (size, px, css_var) in expected_sizes {
        assert_eq!(size.px(), px);
        assert_eq!(size.css_var(), css_var);
        let svg = IconId::Check.render_svg(size, None);
        assert!(svg.contains(&format!("width=\"{px}\" height=\"{px}\"")));
    }

    for id in IconId::ALL {
        for size in IconSize::ALL {
            let a = render_svg(id, size, Some(id.spec().aria_hint));
            let b = render_svg(id, size, Some(id.spec().aria_hint));
            assert_eq!(a, b, "non-deterministic render for {}", id.as_str());
        }
    }
}

#[cfg(feature = "serde")]
#[test]
fn optional_serde_traits_implemented() {
    fn assert_serde<T: serde::Serialize + serde::de::DeserializeOwned>() {}
    assert_serde::<IconId>();
    assert_serde::<IconSize>();
    assert_serde::<IconCategory>();
    assert_serde::<IconGroup>();
}

fn assert_coord(value: f32, slug: &str, label: &str) {
    assert!(
        (2.0..=22.0).contains(&value),
        "icon {slug} {label} out of [2, 22] safe grid: {value}"
    );
}

fn assert_balanced_self_closing_tags(inner: &str, slug: &str) {
    let valid_tags = [
        "<path ",
        "<circle ",
        "<line ",
        "<rect ",
        "<polyline ",
        "<polygon ",
    ];
    let mut count = 0usize;
    let mut rest = inner;
    while !rest.is_empty() {
        assert!(
            valid_tags.iter().any(|prefix| rest.starts_with(prefix)),
            "icon {slug} has unexpected inner SVG element: {rest}"
        );
        let end = rest.find("/>").expect("primitive must be self-closed");
        let chunk = &rest[..end];
        assert!(!chunk.contains('<') || chunk.starts_with('<'));
        assert!(!chunk[1..].contains('<'), "nested '<' in {slug}");
        count += 1;
        rest = &rest[end + 2..];
    }
    assert!(count >= 1, "icon {slug} emitted zero primitives");
}

fn validate_path_bounds(d: &str, slug: &str) {
    let tokens: Vec<&str> = d.split_whitespace().collect();
    let mut i = 0usize;
    while i < tokens.len() {
        let tok = tokens[i];
        let first = tok.as_bytes()[0];
        if first.is_ascii_alphabetic() {
            assert!(
                matches!(first, b'M' | b'L' | b'H' | b'V' | b'C' | b'Q' | b'A' | b'Z'),
                "icon {slug} uses non-absolute path command '{tok}'"
            );
            let cmd = first;
            if cmd == b'Z' {
                assert_eq!(tok.len(), 1);
                i += 1;
                continue;
            }
            let num_str = &tok[1..];
            if !num_str.is_empty() {
                let first_num: f32 = num_str.parse().expect("path number");
                match cmd {
                    b'A' => {
                        assert!(first_num >= 0.0, "{slug}: negative arc rx");
                        validate_arc_tail(&tokens, i + 1, slug);
                        i += 7;
                    }
                    b'C' => {
                        assert_coord(first_num, slug, "path C");
                        for offset in 1..6 {
                            let v: f32 = tokens[i + offset].parse().expect("path C arg");
                            assert_coord(v, slug, "path C");
                        }
                        i += 6;
                    }
                    b'Q' => {
                        assert_coord(first_num, slug, "path Q");
                        for offset in 1..4 {
                            let v: f32 = tokens[i + offset].parse().expect("path Q arg");
                            assert_coord(v, slug, "path Q");
                        }
                        i += 4;
                    }
                    b'H' | b'V' => {
                        assert_coord(first_num, slug, "path H/V");
                        i += 1;
                    }
                    b'M' | b'L' => {
                        assert_coord(first_num, slug, "path x");
                        let y: f32 = tokens[i + 1].parse().expect("path y");
                        assert_coord(y, slug, "path y");
                        i += 2;
                    }
                    _ => unreachable!(),
                }
                continue;
            }
            i += 1;
            continue;
        }
        panic!("icon {slug} missing command prefix before '{tok}' in path '{d}'");
    }
}

fn validate_arc_tail(tokens: &[&str], start: usize, slug: &str) {
    let ry: f32 = tokens[start].parse().expect("arc ry");
    assert!(ry >= 0.0, "{slug}: negative arc ry");
    let _rot: f32 = tokens[start + 1].parse().expect("arc rot");
    let large: &str = tokens[start + 2];
    let sweep: &str = tokens[start + 3];
    assert!(matches!(large, "0" | "1"), "{slug}: bad arc large flag");
    assert!(matches!(sweep, "0" | "1"), "{slug}: bad arc sweep flag");
    let x: f32 = tokens[start + 4].parse().expect("arc x");
    let y: f32 = tokens[start + 5].parse().expect("arc y");
    assert_coord(x, slug, "arc x");
    assert_coord(y, slug, "arc y");
}
