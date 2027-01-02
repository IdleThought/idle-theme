//! Typed SVG primitive model, uniform visual constants, and [`ALL_ICONS`] lookup table.

use std::sync::LazyLock;

use crate::defs_actions;
use crate::defs_audio;
use crate::defs_domain;
use crate::defs_lab;
use crate::defs_nav;
use crate::defs_notify;
use crate::group::{IconCategory, IconGroup};
use crate::id::{IconId, IconSize};

/// Uniform `viewBox` shared by every icon glyph.
pub const VIEWBOX: &str = "0 0 24 24";
/// Uniform stroke weight shared by every icon glyph.
pub const STROKE_WIDTH: &str = "1.75";
/// Uniform stroke linecap shared by every icon glyph.
pub const STROKE_LINECAP: &str = "round";
/// Uniform stroke linejoin shared by every icon glyph.
pub const STROKE_LINEJOIN: &str = "round";

/// Typed SVG primitive for zero-`innerHTML` rendering in Dioxus RSX and Trusted-Types TS.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SvgPrimitive {
    /// `<path d="..." />` using absolute uppercase commands inside `[2, 22]`.
    Path { d: &'static str, filled: bool },
    /// `<circle cx="..." cy="..." r="..." />`.
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
        filled: bool,
    },
    /// `<line x1="..." y1="..." x2="..." y2="..." />`.
    Line { x1: f32, y1: f32, x2: f32, y2: f32 },
    /// `<rect x="..." y="..." width="..." height="..." rx="..." />`.
    Rect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        rx: f32,
        filled: bool,
    },
    /// `<polyline points="..." />`.
    Polyline { points: &'static str, filled: bool },
    /// `<polygon points="..." />`.
    Polygon { points: &'static str, filled: bool },
}

/// Complete static definition of one monochrome SVG icon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IconSpec {
    /// Enum identifier.
    pub id: IconId,
    /// Canonical lowercase kebab-case slug.
    pub slug: &'static str,
    /// Organizational module category.
    pub category: IconCategory,
    /// Primary audited semantic action group from `003` §1.3.
    pub group: IconGroup,
    /// Default accessible label hint when rendered meaningfully.
    pub aria_hint: &'static str,
    /// Default optical size token.
    pub default_size: IconSize,
    /// Ordered list of typed SVG primitives inside the `24x24` viewBox.
    pub primitives: &'static [SvgPrimitive],
}

/// Ordered catalog of all 102 canonical icon specifications.
pub const ALL_ICONS: &[IconSpec] = &[
    // Nav (24)
    defs_nav::SETTINGS,
    defs_nav::SUN,
    defs_nav::MOON,
    defs_nav::PANEL_LEFT,
    defs_nav::CLOSE,
    defs_nav::INFO,
    defs_nav::SEARCH,
    defs_nav::LAYOUT_GRID,
    defs_nav::HOME,
    defs_nav::ARROW_LEFT,
    defs_nav::ARROW_RIGHT,
    defs_nav::ARROW_UP,
    defs_nav::ARROW_DOWN,
    defs_nav::ARROW_LEFT_RIGHT,
    defs_nav::CHEVRON_LEFT,
    defs_nav::CHEVRON_RIGHT,
    defs_nav::CHEVRON_DOWN,
    defs_nav::CHEVRON_UP,
    defs_nav::CHEVRONS_UP_DOWN,
    defs_nav::MORE_HORIZONTAL,
    defs_nav::GRIP_VERTICAL,
    defs_nav::CLOCK,
    defs_nav::MAXIMIZE,
    defs_notify::HELP_CIRCLE,
    // Actions (26)
    defs_actions::REFRESH,
    defs_actions::PLAY,
    defs_actions::PAUSE,
    defs_actions::STOP,
    defs_actions::PLUS,
    defs_actions::MINUS,
    defs_actions::PIN,
    defs_actions::CHECK,
    defs_actions::ALERT_TRIANGLE,
    defs_actions::ALERT_CIRCLE,
    defs_actions::X_CIRCLE,
    defs_actions::EXTERNAL_LINK,
    defs_actions::STAR,
    defs_actions::STAR_FILLED,
    defs_actions::COPY,
    defs_actions::TRASH,
    defs_actions::SAVE,
    defs_actions::FOLDER_OPEN,
    defs_actions::DOWNLOAD,
    defs_actions::UPLOAD,
    defs_actions::LOADER,
    defs_actions::USER_PLUS,
    defs_actions::PAPERCLIP,
    defs_actions::FILE,
    defs_notify::EYE,
    defs_notify::EYE_OFF,
    // Domain (39)
    defs_domain::TERMINAL,
    defs_domain::ACTIVITY,
    defs_domain::THERMOMETER,
    defs_domain::ZAP,
    defs_domain::SHIELD_CHECK,
    defs_domain::LOCK,
    defs_domain::KEY_ROUND,
    defs_domain::SEND,
    defs_domain::MAIL,
    defs_domain::CPU,
    defs_domain::MEMORY,
    defs_domain::GPU,
    defs_domain::NETWORK,
    defs_domain::HARD_DRIVE,
    defs_domain::LIST_TREE,
    defs_domain::TRENDING_UP,
    defs_domain::TV,
    defs_domain::LAYERS,
    defs_audio::MIC,
    defs_audio::MIC_OFF,
    defs_audio::HEADPHONES,
    defs_audio::HEADPHONES_OFF,
    defs_audio::VOLUME,
    defs_audio::VOLUME_MUTE,
    defs_audio::VOLUME_LOW,
    defs_audio::PHONE,
    defs_audio::PHONE_CALL,
    defs_audio::PHONE_OFF,
    defs_audio::PHONE_INCOMING,
    defs_audio::PHONE_MISSED,
    defs_domain::GIT_BRANCH,
    defs_domain::GIT_COMMIT,
    defs_domain::VIDEO,
    defs_domain::FOLDER_GIT,
    defs_domain::IMAGE,
    defs_notify::BELL,
    defs_notify::BELL_OFF,
    defs_notify::MESSAGE_SQUARE,
    defs_notify::PLUG,
    // Lab (13)
    defs_lab::FLASK,
    defs_lab::USERS,
    defs_lab::SWORDS,
    defs_lab::CROSSHAIR,
    defs_lab::BRAIN,
    defs_lab::TROPHY,
    defs_lab::DICE,
    defs_lab::BAR_CHART,
    defs_lab::LINE_CHART,
    defs_lab::SCROLL_TEXT,
    defs_lab::REPEAT,
    defs_lab::SPARKLES,
    defs_lab::BOT,
];

/// Returns the static [`IconSpec`] for the given [`IconId`].
#[must_use]
pub const fn icon_spec(id: IconId) -> &'static IconSpec {
    match id {
        IconId::Settings => &defs_nav::SETTINGS,
        IconId::Sun => &defs_nav::SUN,
        IconId::Moon => &defs_nav::MOON,
        IconId::PanelLeft => &defs_nav::PANEL_LEFT,
        IconId::Close => &defs_nav::CLOSE,
        IconId::Info => &defs_nav::INFO,
        IconId::Search => &defs_nav::SEARCH,
        IconId::LayoutGrid => &defs_nav::LAYOUT_GRID,
        IconId::Home => &defs_nav::HOME,
        IconId::ArrowLeft => &defs_nav::ARROW_LEFT,
        IconId::ArrowRight => &defs_nav::ARROW_RIGHT,
        IconId::ArrowUp => &defs_nav::ARROW_UP,
        IconId::ArrowDown => &defs_nav::ARROW_DOWN,
        IconId::ArrowLeftRight => &defs_nav::ARROW_LEFT_RIGHT,
        IconId::ChevronLeft => &defs_nav::CHEVRON_LEFT,
        IconId::ChevronRight => &defs_nav::CHEVRON_RIGHT,
        IconId::ChevronDown => &defs_nav::CHEVRON_DOWN,
        IconId::ChevronUp => &defs_nav::CHEVRON_UP,
        IconId::ChevronsUpDown => &defs_nav::CHEVRONS_UP_DOWN,
        IconId::MoreHorizontal => &defs_nav::MORE_HORIZONTAL,
        IconId::GripVertical => &defs_nav::GRIP_VERTICAL,
        IconId::Clock => &defs_nav::CLOCK,
        IconId::Maximize => &defs_nav::MAXIMIZE,
        IconId::HelpCircle => &defs_notify::HELP_CIRCLE,
        IconId::Refresh => &defs_actions::REFRESH,
        IconId::Play => &defs_actions::PLAY,
        IconId::Pause => &defs_actions::PAUSE,
        IconId::Stop => &defs_actions::STOP,
        IconId::Plus => &defs_actions::PLUS,
        IconId::Minus => &defs_actions::MINUS,
        IconId::Pin => &defs_actions::PIN,
        IconId::Check => &defs_actions::CHECK,
        IconId::AlertTriangle => &defs_actions::ALERT_TRIANGLE,
        IconId::AlertCircle => &defs_actions::ALERT_CIRCLE,
        IconId::XCircle => &defs_actions::X_CIRCLE,
        IconId::ExternalLink => &defs_actions::EXTERNAL_LINK,
        IconId::Star => &defs_actions::STAR,
        IconId::StarFilled => &defs_actions::STAR_FILLED,
        IconId::Copy => &defs_actions::COPY,
        IconId::Trash => &defs_actions::TRASH,
        IconId::Save => &defs_actions::SAVE,
        IconId::FolderOpen => &defs_actions::FOLDER_OPEN,
        IconId::Download => &defs_actions::DOWNLOAD,
        IconId::Upload => &defs_actions::UPLOAD,
        IconId::Loader => &defs_actions::LOADER,
        IconId::UserPlus => &defs_actions::USER_PLUS,
        IconId::Paperclip => &defs_actions::PAPERCLIP,
        IconId::File => &defs_actions::FILE,
        IconId::Eye => &defs_notify::EYE,
        IconId::EyeOff => &defs_notify::EYE_OFF,
        IconId::Terminal => &defs_domain::TERMINAL,
        IconId::Activity => &defs_domain::ACTIVITY,
        IconId::Thermometer => &defs_domain::THERMOMETER,
        IconId::Zap => &defs_domain::ZAP,
        IconId::ShieldCheck => &defs_domain::SHIELD_CHECK,
        IconId::Lock => &defs_domain::LOCK,
        IconId::KeyRound => &defs_domain::KEY_ROUND,
        IconId::Send => &defs_domain::SEND,
        IconId::Mail => &defs_domain::MAIL,
        IconId::Cpu => &defs_domain::CPU,
        IconId::Memory => &defs_domain::MEMORY,
        IconId::Gpu => &defs_domain::GPU,
        IconId::Network => &defs_domain::NETWORK,
        IconId::HardDrive => &defs_domain::HARD_DRIVE,
        IconId::ListTree => &defs_domain::LIST_TREE,
        IconId::TrendingUp => &defs_domain::TRENDING_UP,
        IconId::Tv => &defs_domain::TV,
        IconId::Layers => &defs_domain::LAYERS,
        IconId::Mic => &defs_audio::MIC,
        IconId::MicOff => &defs_audio::MIC_OFF,
        IconId::Headphones => &defs_audio::HEADPHONES,
        IconId::HeadphonesOff => &defs_audio::HEADPHONES_OFF,
        IconId::Volume => &defs_audio::VOLUME,
        IconId::VolumeMute => &defs_audio::VOLUME_MUTE,
        IconId::VolumeLow => &defs_audio::VOLUME_LOW,
        IconId::Phone => &defs_audio::PHONE,
        IconId::PhoneCall => &defs_audio::PHONE_CALL,
        IconId::PhoneOff => &defs_audio::PHONE_OFF,
        IconId::PhoneIncoming => &defs_audio::PHONE_INCOMING,
        IconId::PhoneMissed => &defs_audio::PHONE_MISSED,
        IconId::GitBranch => &defs_domain::GIT_BRANCH,
        IconId::GitCommit => &defs_domain::GIT_COMMIT,
        IconId::Video => &defs_domain::VIDEO,
        IconId::FolderGit => &defs_domain::FOLDER_GIT,
        IconId::Image => &defs_domain::IMAGE,
        IconId::Bell => &defs_notify::BELL,
        IconId::BellOff => &defs_notify::BELL_OFF,
        IconId::MessageSquare => &defs_notify::MESSAGE_SQUARE,
        IconId::Plug => &defs_notify::PLUG,
        IconId::Flask => &defs_lab::FLASK,
        IconId::Users => &defs_lab::USERS,
        IconId::Swords => &defs_lab::SWORDS,
        IconId::Crosshair => &defs_lab::CROSSHAIR,
        IconId::Brain => &defs_lab::BRAIN,
        IconId::Trophy => &defs_lab::TROPHY,
        IconId::Dice => &defs_lab::DICE,
        IconId::BarChart => &defs_lab::BAR_CHART,
        IconId::LineChart => &defs_lab::LINE_CHART,
        IconId::ScrollText => &defs_lab::SCROLL_TEXT,
        IconId::Repeat => &defs_lab::REPEAT,
        IconId::Sparkles => &defs_lab::SPARKLES,
        IconId::Bot => &defs_lab::BOT,
    }
}

static SLUG_INDEX: LazyLock<Box<[(&'static str, IconId)]>> = LazyLock::new(|| {
    let mut entries: Vec<(&'static str, IconId)> =
        ALL_ICONS.iter().map(|spec| (spec.slug, spec.id)).collect();
    entries.sort_unstable_by_key(|(slug, _)| *slug);
    entries.into_boxed_slice()
});

/// Looks up an [`IconId`] by exact lowercase kebab-case slug.
#[must_use]
pub fn from_slug(slug: &str) -> Option<IconId> {
    SLUG_INDEX
        .binary_search_by_key(&slug, |(s, _)| *s)
        .ok()
        .map(|idx| SLUG_INDEX[idx].1)
}

pub(crate) const fn path(d: &'static str, filled: bool) -> SvgPrimitive {
    SvgPrimitive::Path { d, filled }
}

pub(crate) const fn circle(cx: f32, cy: f32, r: f32, filled: bool) -> SvgPrimitive {
    SvgPrimitive::Circle { cx, cy, r, filled }
}

pub(crate) const fn line(x1: f32, y1: f32, x2: f32, y2: f32) -> SvgPrimitive {
    SvgPrimitive::Line { x1, y1, x2, y2 }
}

pub(crate) const fn rect(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    rx: f32,
    filled: bool,
) -> SvgPrimitive {
    SvgPrimitive::Rect {
        x,
        y,
        width,
        height,
        rx,
        filled,
    }
}

pub(crate) const fn polyline(points: &'static str, filled: bool) -> SvgPrimitive {
    SvgPrimitive::Polyline { points, filled }
}

pub(crate) const fn polygon(points: &'static str, filled: bool) -> SvgPrimitive {
    SvgPrimitive::Polygon { points, filled }
}
