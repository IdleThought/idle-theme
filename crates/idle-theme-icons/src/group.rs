//! Semantic icon categories and all 37 audited action groups from `003-component-icon-catalog.md`.

use crate::id::IconId;

/// Broad icon organization category matching `defs_*.rs` modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum IconCategory {
    /// Navigation, shell chrome, arrows, chevrons, and overflow controls.
    Nav,
    /// Direct user actions, playback, feedback, and file operations.
    Actions,
    /// Hardware monitors, telemetry, safety, messaging, and views.
    Domain,
    /// Experimentation, strategy, and analytical lab metaphors.
    Lab,
}

impl IconCategory {
    /// All four icon categories.
    pub const ALL: [Self; 4] = [Self::Nav, Self::Actions, Self::Domain, Self::Lab];

    /// Returns the lowercase category identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Nav => "nav",
            Self::Actions => "actions",
            Self::Domain => "domain",
            Self::Lab => "lab",
        }
    }
}

/// Resolution target for a semantic action group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconGroupDisposition {
    /// Represented by one or more monochrome [`IconId`] SVG glyphs.
    Svg,
    /// Represented by the pure-CSS `.it-dot` indicator instead of SVG.
    CssStatusDot,
    /// App-owned brand/favicon/tray bitmap outside `idle-theme-icons`.
    AppOwnedBrand,
}

/// All 37 audited semantic action groups (`003-component-icon-catalog.md` §1.3 + `audio_voice`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum IconGroup {
    Settings,
    ThemeToggle,
    SidebarToggle,
    CloseDismiss,
    InfoHelp,
    SearchBrowse,
    RefreshReload,
    PlayResume,
    Pause,
    StopCancel,
    NavigateHomeOverview,
    NavigateBackForward,
    ExpandCollapseChevron,
    OverflowMore,
    ReorderDragArrows,
    AddPinCreate,
    DecrementIncrement,
    ConfirmCheck,
    WarningAlert,
    ErrorDanger,
    ExternalLink,
    FavoriteStar,
    CopyClipboard,
    DeleteClear,
    SaveExportImport,
    ConsoleTerminal,
    ActivityTelemetry,
    LabExperiments,
    SafetyShield,
    SendShare,
    InboxNotifications,
    SortDirection,
    StatusPresenceDot,
    LoadingSpinner,
    HardwareMonitors,
    AppBrandingTray,
    AudioVoice,
}

impl IconGroup {
    /// Complete ordered list of all 37 semantic action groups.
    pub const ALL: [Self; 37] = [
        Self::Settings,
        Self::ThemeToggle,
        Self::SidebarToggle,
        Self::CloseDismiss,
        Self::InfoHelp,
        Self::SearchBrowse,
        Self::RefreshReload,
        Self::PlayResume,
        Self::Pause,
        Self::StopCancel,
        Self::NavigateHomeOverview,
        Self::NavigateBackForward,
        Self::ExpandCollapseChevron,
        Self::OverflowMore,
        Self::ReorderDragArrows,
        Self::AddPinCreate,
        Self::DecrementIncrement,
        Self::ConfirmCheck,
        Self::WarningAlert,
        Self::ErrorDanger,
        Self::ExternalLink,
        Self::FavoriteStar,
        Self::CopyClipboard,
        Self::DeleteClear,
        Self::SaveExportImport,
        Self::ConsoleTerminal,
        Self::ActivityTelemetry,
        Self::LabExperiments,
        Self::SafetyShield,
        Self::SendShare,
        Self::InboxNotifications,
        Self::SortDirection,
        Self::StatusPresenceDot,
        Self::LoadingSpinner,
        Self::HardwareMonitors,
        Self::AppBrandingTray,
        Self::AudioVoice,
    ];

    /// Returns the exact audited `snake_case` group identifier from `003` §1.3.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Settings => "settings",
            Self::ThemeToggle => "theme_toggle",
            Self::SidebarToggle => "sidebar_toggle",
            Self::CloseDismiss => "close_dismiss",
            Self::InfoHelp => "info_help",
            Self::SearchBrowse => "search_browse",
            Self::RefreshReload => "refresh_reload",
            Self::PlayResume => "play_resume",
            Self::Pause => "pause",
            Self::StopCancel => "stop_cancel",
            Self::NavigateHomeOverview => "navigate_home_overview",
            Self::NavigateBackForward => "navigate_back_forward",
            Self::ExpandCollapseChevron => "expand_collapse_chevron",
            Self::OverflowMore => "overflow_more",
            Self::ReorderDragArrows => "reorder_drag_arrows",
            Self::AddPinCreate => "add_pin_create",
            Self::DecrementIncrement => "decrement_increment",
            Self::ConfirmCheck => "confirm_check",
            Self::WarningAlert => "warning_alert",
            Self::ErrorDanger => "error_danger",
            Self::ExternalLink => "external_link",
            Self::FavoriteStar => "favorite_star",
            Self::CopyClipboard => "copy_clipboard",
            Self::DeleteClear => "delete_clear",
            Self::SaveExportImport => "save_export_import",
            Self::ConsoleTerminal => "console_terminal",
            Self::ActivityTelemetry => "activity_telemetry",
            Self::LabExperiments => "lab_experiments",
            Self::SafetyShield => "safety_shield",
            Self::SendShare => "send_share",
            Self::InboxNotifications => "inbox_notifications",
            Self::SortDirection => "sort_direction",
            Self::StatusPresenceDot => "status_presence_dot",
            Self::LoadingSpinner => "loading_spinner",
            Self::HardwareMonitors => "hardware_monitors",
            Self::AppBrandingTray => "app_branding_tray",
            Self::AudioVoice => "audio_voice",
        }
    }

    /// Returns how this group is satisfied across the design system.
    #[must_use]
    pub const fn disposition(self) -> IconGroupDisposition {
        match self {
            Self::StatusPresenceDot => IconGroupDisposition::CssStatusDot,
            Self::AppBrandingTray => IconGroupDisposition::AppOwnedBrand,
            _ => IconGroupDisposition::Svg,
        }
    }

    /// Returns the canonical [`IconId`] variants assigned to this semantic group.
    ///
    /// Shared glyphs (such as `ChevronRight`, `ChevronUp`, `ChevronDown`, and `Plus`)
    /// appear in each group they serve per `003-component-icon-catalog.md` §1.3.
    #[must_use]
    pub const fn icons(self) -> &'static [IconId] {
        match self {
            Self::Settings => &[IconId::Settings],
            Self::ThemeToggle => &[IconId::Sun, IconId::Moon],
            Self::SidebarToggle => &[IconId::PanelLeft],
            Self::CloseDismiss => &[IconId::Close],
            Self::InfoHelp => &[IconId::Info, IconId::HelpCircle],
            Self::SearchBrowse => &[IconId::Search],
            Self::RefreshReload => &[IconId::Refresh],
            Self::PlayResume => &[IconId::Play],
            Self::Pause => &[IconId::Pause],
            Self::StopCancel => &[IconId::Stop],
            Self::NavigateHomeOverview => &[IconId::LayoutGrid, IconId::Home],
            Self::NavigateBackForward => &[
                IconId::ArrowLeft,
                IconId::ArrowRight,
                IconId::ChevronLeft,
                IconId::ChevronRight,
            ],
            Self::ExpandCollapseChevron => &[
                IconId::ChevronDown,
                IconId::ChevronUp,
                IconId::ChevronRight,
                IconId::Maximize,
            ],
            Self::OverflowMore => &[IconId::MoreHorizontal],
            Self::ReorderDragArrows => &[
                IconId::GripVertical,
                IconId::ArrowUp,
                IconId::ArrowDown,
                IconId::ArrowLeftRight,
            ],
            Self::AddPinCreate => &[IconId::Plus, IconId::Pin, IconId::UserPlus],
            Self::DecrementIncrement => &[IconId::Minus, IconId::Plus],
            Self::ConfirmCheck => &[IconId::Check],
            Self::WarningAlert => &[IconId::AlertTriangle],
            Self::ErrorDanger => &[IconId::AlertCircle, IconId::XCircle],
            Self::ExternalLink => &[IconId::ExternalLink],
            Self::FavoriteStar => &[IconId::Star, IconId::StarFilled],
            Self::CopyClipboard => &[IconId::Copy],
            Self::DeleteClear => &[IconId::Trash],
            Self::SaveExportImport => &[
                IconId::Save,
                IconId::FolderOpen,
                IconId::Download,
                IconId::Upload,
                IconId::Paperclip,
                IconId::File,
            ],
            Self::ConsoleTerminal => &[
                IconId::Terminal,
                IconId::GitBranch,
                IconId::GitCommit,
                IconId::FolderGit,
            ],
            Self::ActivityTelemetry => &[
                IconId::Activity,
                IconId::Thermometer,
                IconId::Zap,
                IconId::Clock,
            ],
            Self::LabExperiments => &[
                IconId::Flask,
                IconId::Users,
                IconId::Swords,
                IconId::Crosshair,
                IconId::Brain,
                IconId::Trophy,
                IconId::Dice,
                IconId::BarChart,
                IconId::LineChart,
                IconId::ScrollText,
                IconId::Repeat,
                IconId::Sparkles,
                IconId::Bot,
            ],
            Self::SafetyShield => &[
                IconId::ShieldCheck,
                IconId::Lock,
                IconId::KeyRound,
                IconId::Eye,
                IconId::EyeOff,
            ],
            Self::SendShare => &[IconId::Send, IconId::Plug],
            Self::InboxNotifications => &[
                IconId::Mail,
                IconId::Bell,
                IconId::BellOff,
                IconId::MessageSquare,
            ],
            Self::SortDirection => &[
                IconId::ChevronUp,
                IconId::ChevronDown,
                IconId::ChevronsUpDown,
            ],
            Self::StatusPresenceDot => &[],
            Self::LoadingSpinner => &[IconId::Loader],
            Self::HardwareMonitors => &[
                IconId::Cpu,
                IconId::Memory,
                IconId::Gpu,
                IconId::Network,
                IconId::HardDrive,
                IconId::ListTree,
                IconId::TrendingUp,
                IconId::Tv,
                IconId::Layers,
                IconId::Video,
                IconId::Image,
            ],
            Self::AppBrandingTray => &[],
            Self::AudioVoice => &[
                IconId::Mic,
                IconId::MicOff,
                IconId::Headphones,
                IconId::HeadphonesOff,
                IconId::Volume,
                IconId::VolumeMute,
                IconId::VolumeLow,
                IconId::Phone,
                IconId::PhoneCall,
                IconId::PhoneOff,
                IconId::PhoneIncoming,
                IconId::PhoneMissed,
            ],
        }
    }
}
