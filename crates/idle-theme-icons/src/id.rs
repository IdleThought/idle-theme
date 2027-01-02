//! Canonical [`IconId`] enum, [`IconSize`] optical tokens, and parsing helpers.

use core::fmt;
use core::str::FromStr;

use crate::render::{render_inner_svg, render_svg};
use crate::spec::{IconSpec, SvgPrimitive, from_slug, icon_spec};

/// Optical icon size tokens matching `--it-icon-*` CSS variables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum IconSize {
    /// `14px` — dense `24px` icon buttons and micro indicators.
    Xs,
    /// `16px` — default size for buttons, inputs, tabs, and nav rows.
    #[default]
    Sm,
    /// `20px` — section headers and prominent toolbar actions.
    Md,
    /// `24px` — empty states and hero tiles.
    Lg,
}

impl IconSize {
    /// All optical icon sizes in ascending order.
    pub const ALL: [Self; 4] = [Self::Xs, Self::Sm, Self::Md, Self::Lg];

    /// Returns the square pixel dimension (`14`, `16`, `20`, or `24`).
    #[must_use]
    pub const fn px(self) -> u16 {
        match self {
            Self::Xs => 14,
            Self::Sm => 16,
            Self::Md => 20,
            Self::Lg => 24,
        }
    }

    /// Returns the corresponding `--it-icon-*` CSS custom property name.
    #[must_use]
    pub const fn css_var(self) -> &'static str {
        match self {
            Self::Xs => "--it-icon-xs",
            Self::Sm => "--it-icon-sm",
            Self::Md => "--it-icon-md",
            Self::Lg => "--it-icon-lg",
        }
    }
}

/// Error returned when parsing an unknown kebab-case icon slug.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseIconIdError {
    input: String,
}

impl ParseIconIdError {
    /// Returns the unrecognized slug string that failed to parse.
    #[must_use]
    pub fn input(&self) -> &str {
        &self.input
    }
}

impl fmt::Display for ParseIconIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown icon slug '{}'", self.input)
    }
}

impl std::error::Error for ParseIconIdError {}

/// Canonical identifier for all 102 monochrome SVG glyphs across 35 SVG semantic groups.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "kebab-case"))]
pub enum IconId {
    // Nav (24)
    Settings,
    Sun,
    Moon,
    PanelLeft,
    Close,
    Info,
    Search,
    LayoutGrid,
    Home,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    ArrowLeftRight,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    ChevronsUpDown,
    MoreHorizontal,
    GripVertical,
    Clock,
    Maximize,
    HelpCircle,
    // Actions (26)
    Refresh,
    Play,
    Pause,
    Stop,
    Plus,
    Minus,
    Pin,
    Check,
    AlertTriangle,
    AlertCircle,
    XCircle,
    ExternalLink,
    Star,
    StarFilled,
    Copy,
    Trash,
    Save,
    FolderOpen,
    Download,
    Upload,
    Loader,
    UserPlus,
    Paperclip,
    File,
    Eye,
    EyeOff,
    // Domain (39)
    Terminal,
    Activity,
    Thermometer,
    Zap,
    ShieldCheck,
    Lock,
    KeyRound,
    Send,
    Mail,
    Cpu,
    Memory,
    Gpu,
    Network,
    HardDrive,
    ListTree,
    TrendingUp,
    Tv,
    Layers,
    Mic,
    MicOff,
    Headphones,
    HeadphonesOff,
    Volume,
    VolumeMute,
    VolumeLow,
    Phone,
    PhoneCall,
    PhoneOff,
    PhoneIncoming,
    PhoneMissed,
    GitBranch,
    GitCommit,
    Video,
    FolderGit,
    Image,
    Bell,
    BellOff,
    MessageSquare,
    Plug,
    // Lab (13)
    Flask,
    Users,
    Swords,
    Crosshair,
    Brain,
    Trophy,
    Dice,
    BarChart,
    LineChart,
    ScrollText,
    Repeat,
    Sparkles,
    Bot,
}

impl IconId {
    /// Complete ordered list of all 102 canonical icon identifiers.
    pub const ALL: [Self; 102] = [
        // Nav (24)
        Self::Settings,
        Self::Sun,
        Self::Moon,
        Self::PanelLeft,
        Self::Close,
        Self::Info,
        Self::Search,
        Self::LayoutGrid,
        Self::Home,
        Self::ArrowLeft,
        Self::ArrowRight,
        Self::ArrowUp,
        Self::ArrowDown,
        Self::ArrowLeftRight,
        Self::ChevronLeft,
        Self::ChevronRight,
        Self::ChevronDown,
        Self::ChevronUp,
        Self::ChevronsUpDown,
        Self::MoreHorizontal,
        Self::GripVertical,
        Self::Clock,
        Self::Maximize,
        Self::HelpCircle,
        // Actions (26)
        Self::Refresh,
        Self::Play,
        Self::Pause,
        Self::Stop,
        Self::Plus,
        Self::Minus,
        Self::Pin,
        Self::Check,
        Self::AlertTriangle,
        Self::AlertCircle,
        Self::XCircle,
        Self::ExternalLink,
        Self::Star,
        Self::StarFilled,
        Self::Copy,
        Self::Trash,
        Self::Save,
        Self::FolderOpen,
        Self::Download,
        Self::Upload,
        Self::Loader,
        Self::UserPlus,
        Self::Paperclip,
        Self::File,
        Self::Eye,
        Self::EyeOff,
        // Domain (39)
        Self::Terminal,
        Self::Activity,
        Self::Thermometer,
        Self::Zap,
        Self::ShieldCheck,
        Self::Lock,
        Self::KeyRound,
        Self::Send,
        Self::Mail,
        Self::Cpu,
        Self::Memory,
        Self::Gpu,
        Self::Network,
        Self::HardDrive,
        Self::ListTree,
        Self::TrendingUp,
        Self::Tv,
        Self::Layers,
        Self::Mic,
        Self::MicOff,
        Self::Headphones,
        Self::HeadphonesOff,
        Self::Volume,
        Self::VolumeMute,
        Self::VolumeLow,
        Self::Phone,
        Self::PhoneCall,
        Self::PhoneOff,
        Self::PhoneIncoming,
        Self::PhoneMissed,
        Self::GitBranch,
        Self::GitCommit,
        Self::Video,
        Self::FolderGit,
        Self::Image,
        Self::Bell,
        Self::BellOff,
        Self::MessageSquare,
        Self::Plug,
        // Lab (13)
        Self::Flask,
        Self::Users,
        Self::Swords,
        Self::Crosshair,
        Self::Brain,
        Self::Trophy,
        Self::Dice,
        Self::BarChart,
        Self::LineChart,
        Self::ScrollText,
        Self::Repeat,
        Self::Sparkles,
        Self::Bot,
    ];

    /// Returns the canonical kebab-case slug for this icon.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        self.spec().slug
    }

    /// Resolves a canonical kebab-case slug to an [`IconId`].
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        from_slug(slug)
    }

    /// Returns the static metadata and typed SVG primitives for this icon.
    #[must_use]
    pub fn spec(self) -> &'static IconSpec {
        icon_spec(self)
    }

    /// Returns the ordered slice of typed SVG primitives for this icon.
    #[must_use]
    pub fn primitives(self) -> &'static [SvgPrimitive] {
        self.spec().primitives
    }

    /// Renders only the inner self-closing SVG primitive elements.
    #[must_use]
    pub fn inner_svg(self) -> String {
        render_inner_svg(self)
    }

    /// Renders a complete standalone `<svg ...>...</svg>` element.
    #[must_use]
    pub fn render_svg(self, size: IconSize, aria_label: Option<&str>) -> String {
        render_svg(self, size, aria_label)
    }
}

impl fmt::Display for IconId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for IconId {
    type Err = ParseIconIdError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_slug(s).ok_or_else(|| ParseIconIdError {
            input: s.to_string(),
        })
    }
}
