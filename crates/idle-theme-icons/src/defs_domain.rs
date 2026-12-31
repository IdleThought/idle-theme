//! Hardware monitor, telemetry, safety, messaging, and view icon definitions (22 glyphs).

use crate::group::{IconCategory, IconGroup};
use crate::id::{IconId, IconSize};
use crate::spec::{IconSpec, circle, line, path, polygon, polyline, rect};

/// Rounded terminal box with `>_` prompt.
pub const TERMINAL: IconSpec = IconSpec {
    id: IconId::Terminal,
    slug: "terminal",
    category: IconCategory::Domain,
    group: IconGroup::ConsoleTerminal,
    aria_hint: "Console",
    default_size: IconSize::Sm,
    primitives: &[
        rect(3.0, 4.0, 18.0, 16.0, 2.5, false),
        polyline("7 9.5 10.5 12.5 7 15.5", false),
        line(12.5, 15.5, 17.0, 15.5),
    ],
};

/// ECG pulse waveform.
pub const ACTIVITY: IconSpec = IconSpec {
    id: IconId::Activity,
    slug: "activity",
    category: IconCategory::Domain,
    group: IconGroup::ActivityTelemetry,
    aria_hint: "Activity",
    default_size: IconSize::Sm,
    primitives: &[polyline(
        "2.5 12 6.5 12 9.5 4.5 14.5 19.5 17.5 12 21.5 12",
        false,
    )],
};

/// Vertical thermometer stem and bulb.
pub const THERMOMETER: IconSpec = IconSpec {
    id: IconId::Thermometer,
    slug: "thermometer",
    category: IconCategory::Domain,
    group: IconGroup::ActivityTelemetry,
    aria_hint: "Temperature",
    default_size: IconSize::Sm,
    primitives: &[path(
        "M14 13.6 L14 5 A2 2 0 0 0 10 5 L10 13.6 A4 4 0 1 0 14 13.6 Z",
        false,
    )],
};

/// Lightning bolt representing hardware acceleration or power.
pub const ZAP: IconSpec = IconSpec {
    id: IconId::Zap,
    slug: "zap",
    category: IconCategory::Domain,
    group: IconGroup::ActivityTelemetry,
    aria_hint: "Hardware acceleration",
    default_size: IconSize::Sm,
    primitives: &[polygon(
        "13 2.5 4.5 13.5 11.5 13.5 11 21.5 19.5 10.5 12.5 10.5",
        false,
    )],
};

/// Shield with checkmark representing safety/verification.
pub const SHIELD_CHECK: IconSpec = IconSpec {
    id: IconId::ShieldCheck,
    slug: "shield-check",
    category: IconCategory::Domain,
    group: IconGroup::SafetyShield,
    aria_hint: "Safety",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M12 21 C12 21 19.5 17.5 19.5 11.5 L19.5 5.5 L12 3 L4.5 5.5 \
             L4.5 11.5 C4.5 17.5 12 21 12 21 Z",
            false,
        ),
        polyline("8.8 11.8 11 14 15.5 9.2", false),
    ],
};

/// Padlock outline representing authentication/lock.
pub const LOCK: IconSpec = IconSpec {
    id: IconId::Lock,
    slug: "lock",
    category: IconCategory::Domain,
    group: IconGroup::SafetyShield,
    aria_hint: "Locked",
    default_size: IconSize::Sm,
    primitives: &[
        rect(4.5, 10.5, 15.0, 10.5, 2.0, false),
        path("M8 10.5 L8 7.5 A4 4 0 0 1 16 7.5 L16 10.5", false),
    ],
};

/// Round key representing API keys or authentication tokens.
pub const KEY_ROUND: IconSpec = IconSpec {
    id: IconId::KeyRound,
    slug: "key-round",
    category: IconCategory::Domain,
    group: IconGroup::SafetyShield,
    aria_hint: "Authentication",
    default_size: IconSize::Sm,
    primitives: &[
        circle(8.0, 15.5, 4.0, false),
        line(11.0, 12.5, 20.0, 3.5),
        line(17.0, 6.5, 19.5, 9.0),
    ],
};

/// Angled paper plane representing Send/Share.
pub const SEND: IconSpec = IconSpec {
    id: IconId::Send,
    slug: "send",
    category: IconCategory::Domain,
    group: IconGroup::SendShare,
    aria_hint: "Send",
    default_size: IconSize::Sm,
    primitives: &[
        polygon("21 3 14.5 21 10.5 13.5 3 9.5", false),
        line(21.0, 3.0, 10.5, 13.5),
    ],
};

/// Rounded envelope with V-flap representing Inbox/Notifications.
pub const MAIL: IconSpec = IconSpec {
    id: IconId::Mail,
    slug: "mail",
    category: IconCategory::Domain,
    group: IconGroup::InboxNotifications,
    aria_hint: "Inbox",
    default_size: IconSize::Sm,
    primitives: &[
        rect(3.0, 5.0, 18.0, 14.0, 2.0, false),
        polyline("3.5 6.5 12 13 20.5 6.5", false),
    ],
};

/// Processor die with pins representing CPU.
pub const CPU: IconSpec = IconSpec {
    id: IconId::Cpu,
    slug: "cpu",
    category: IconCategory::Domain,
    group: IconGroup::HardwareMonitors,
    aria_hint: "CPU",
    default_size: IconSize::Sm,
    primitives: &[
        rect(6.0, 6.0, 12.0, 12.0, 2.0, false),
        rect(9.5, 9.5, 5.0, 5.0, 0.8, false),
        line(9.5, 3.0, 9.5, 6.0),
        line(14.5, 3.0, 14.5, 6.0),
        line(9.5, 18.0, 9.5, 21.0),
        line(14.5, 18.0, 14.5, 21.0),
        line(3.0, 9.5, 6.0, 9.5),
        line(3.0, 14.5, 6.0, 14.5),
        line(18.0, 9.5, 21.0, 9.5),
        line(18.0, 14.5, 21.0, 14.5),
    ],
};

/// DIMM memory module with contact notches.
pub const MEMORY: IconSpec = IconSpec {
    id: IconId::Memory,
    slug: "memory",
    category: IconCategory::Domain,
    group: IconGroup::HardwareMonitors,
    aria_hint: "Memory",
    default_size: IconSize::Sm,
    primitives: &[
        rect(3.0, 7.0, 18.0, 8.5, 1.5, false),
        line(7.0, 15.5, 7.0, 18.5),
        line(12.0, 15.5, 12.0, 18.5),
        line(17.0, 15.5, 17.0, 18.5),
        line(7.5, 10.0, 7.5, 12.5),
        line(12.0, 10.0, 12.0, 12.5),
        line(16.5, 10.0, 16.5, 12.5),
    ],
};

/// Graphics card shroud with cooling fan circle.
pub const GPU: IconSpec = IconSpec {
    id: IconId::Gpu,
    slug: "gpu",
    category: IconCategory::Domain,
    group: IconGroup::HardwareMonitors,
    aria_hint: "GPU",
    default_size: IconSize::Sm,
    primitives: &[
        rect(3.0, 6.5, 18.0, 11.0, 2.0, false),
        circle(9.5, 12.0, 3.0, false),
        line(15.0, 10.0, 18.0, 10.0),
        line(15.0, 14.0, 18.0, 14.0),
    ],
};

/// Connected node topology representing Network.
pub const NETWORK: IconSpec = IconSpec {
    id: IconId::Network,
    slug: "network",
    category: IconCategory::Domain,
    group: IconGroup::HardwareMonitors,
    aria_hint: "Network",
    default_size: IconSize::Sm,
    primitives: &[
        rect(9.5, 3.0, 5.0, 5.0, 1.0, false),
        rect(3.5, 16.0, 5.0, 5.0, 1.0, false),
        rect(15.5, 16.0, 5.0, 5.0, 1.0, false),
        path("M12 8 L12 12 M6 16 L6 12 L18 12 L18 16", false),
    ],
};

/// Storage drive bay with status indicator line.
pub const HARD_DRIVE: IconSpec = IconSpec {
    id: IconId::HardDrive,
    slug: "hard-drive",
    category: IconCategory::Domain,
    group: IconGroup::HardwareMonitors,
    aria_hint: "Storage",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M3 13 L5.2 6 A2 2 0 0 1 7.1 4.5 L16.9 4.5 A2 2 0 0 1 18.8 6 L21 13 \
             L21 18 A2 2 0 0 1 19 20 L5 20 A2 2 0 0 1 3 18 Z",
            false,
        ),
        line(3.5, 13.0, 20.5, 13.0),
        line(7.0, 16.5, 7.01, 16.5),
        line(10.5, 16.5, 10.51, 16.5),
    ],
};

/// Indented hierarchical list tree for processes.
pub const LIST_TREE: IconSpec = IconSpec {
    id: IconId::ListTree,
    slug: "list-tree",
    category: IconCategory::Domain,
    group: IconGroup::HardwareMonitors,
    aria_hint: "Processes",
    default_size: IconSize::Sm,
    primitives: &[
        line(4.0, 6.0, 20.0, 6.0),
        path("M6 6 L6 18 L10 18", false),
        line(6.0, 12.0, 10.0, 12.0),
        line(13.0, 12.0, 20.0, 12.0),
        line(13.0, 18.0, 20.0, 18.0),
    ],
};

/// Rising trend line with northeast arrowhead.
pub const TRENDING_UP: IconSpec = IconSpec {
    id: IconId::TrendingUp,
    slug: "trending-up",
    category: IconCategory::Domain,
    group: IconGroup::HardwareMonitors,
    aria_hint: "Market trend",
    default_size: IconSize::Sm,
    primitives: &[
        polyline("3 17 9 11 13.5 15.5 21 7.5", false),
        polyline("15.5 7.5 21 7.5 21 13", false),
    ],
};

/// Monitor/TV frame with stand.
pub const TV: IconSpec = IconSpec {
    id: IconId::Tv,
    slug: "tv",
    category: IconCategory::Domain,
    group: IconGroup::HardwareMonitors,
    aria_hint: "Stream",
    default_size: IconSize::Sm,
    primitives: &[
        rect(3.0, 5.0, 18.0, 12.5, 2.0, false),
        line(8.5, 20.5, 15.5, 20.5),
        line(12.0, 17.5, 12.0, 20.5),
    ],
};

/// Three stacked isometric layers.
pub const LAYERS: IconSpec = IconSpec {
    id: IconId::Layers,
    slug: "layers",
    category: IconCategory::Domain,
    group: IconGroup::HardwareMonitors,
    aria_hint: "Layers",
    default_size: IconSize::Sm,
    primitives: &[
        polygon("12 3.5 21 8.5 12 13.5 3 8.5", false),
        polyline("3 12.5 12 17.5 21 12.5", false),
        polyline("3 16.5 12 21 21 16.5", false),
    ],
};

/// Branching git graph with trunk line and forked node.
pub const GIT_BRANCH: IconSpec = IconSpec {
    id: IconId::GitBranch,
    slug: "git-branch",
    category: IconCategory::Domain,
    group: IconGroup::ConsoleTerminal,
    aria_hint: "Git branch",
    default_size: IconSize::Sm,
    primitives: &[
        line(6.0, 3.5, 6.0, 15.0),
        circle(18.0, 6.0, 2.5, false),
        circle(6.0, 18.0, 2.5, false),
        path("M18 8.5 A9 9 0 0 1 9 17.5", false),
    ],
};

/// Git commit node centered on a horizontal history line.
pub const GIT_COMMIT: IconSpec = IconSpec {
    id: IconId::GitCommit,
    slug: "git-commit",
    category: IconCategory::Domain,
    group: IconGroup::ConsoleTerminal,
    aria_hint: "Git commit",
    default_size: IconSize::Sm,
    primitives: &[
        circle(12.0, 12.0, 3.5, false),
        line(3.0, 12.0, 8.5, 12.0),
        line(15.5, 12.0, 21.0, 12.0),
    ],
};

/// Video camera outline representing recorded QA clips.
pub const VIDEO: IconSpec = IconSpec {
    id: IconId::Video,
    slug: "video",
    category: IconCategory::Domain,
    group: IconGroup::HardwareMonitors,
    aria_hint: "Video clip",
    default_size: IconSize::Sm,
    primitives: &[
        rect(2.5, 6.0, 13.0, 12.0, 2.0, false),
        polygon("15.5 10.5 21.5 7 21.5 17 15.5 13.5", false),
    ],
};

/// Folder outline with embedded git commit emblem.
pub const FOLDER_GIT: IconSpec = IconSpec {
    id: IconId::FolderGit,
    slug: "folder-git",
    category: IconCategory::Domain,
    group: IconGroup::ConsoleTerminal,
    aria_hint: "Git repository",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M3 18.5 L3 6 A2 2 0 0 1 5 4 L9.5 4 L11.5 6.5 L19 6.5 \
             A2 2 0 0 1 21 8.5 L21 18.5 A2 2 0 0 1 19 20.5 L5 20.5 \
             A2 2 0 0 1 3 18.5 Z",
            false,
        ),
        circle(12.0, 13.5, 2.0, false),
        line(7.0, 13.5, 10.0, 13.5),
        line(14.0, 13.5, 17.0, 13.5),
    ],
};

/// Framed mountain landscape representing image attachments and previews.
pub const IMAGE: IconSpec = IconSpec {
    id: IconId::Image,
    slug: "image",
    category: IconCategory::Domain,
    group: IconGroup::HardwareMonitors,
    aria_hint: "Image",
    default_size: IconSize::Sm,
    primitives: &[
        rect(3.0, 4.0, 18.0, 16.0, 2.0, false),
        circle(8.5, 9.5, 1.5, false),
        polyline("21 15 16 10 6 20", false),
    ],
};
