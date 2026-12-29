//! Lab, strategy, analytics, and experimentation icon definitions (13 glyphs, Group 28).

use crate::group::{IconCategory, IconGroup};
use crate::id::{IconId, IconSize};
use crate::spec::{IconSpec, circle, line, path, polyline, rect};

/// Conical lab flask outline.
pub const FLASK: IconSpec = IconSpec {
    id: IconId::Flask,
    slug: "flask",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "Experiments",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M9.5 3.5 L14.5 3.5 M10 3.5 L10 9.5 L4.5 18 A2 2 0 0 0 6.2 21 \
             L17.8 21 A2 2 0 0 0 19.5 18 L14 9.5 L14 3.5",
            false,
        ),
        line(7.5, 15.0, 16.5, 15.0),
    ],
};

/// Two user silhouettes representing roster/team.
pub const USERS: IconSpec = IconSpec {
    id: IconId::Users,
    slug: "users",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "Roster",
    default_size: IconSize::Sm,
    primitives: &[
        circle(9.0, 8.0, 3.5, false),
        path(
            "M3 20 L3 18 A4 4 0 0 1 7 14 L11 14 A4 4 0 0 1 15 18 L15 20",
            false,
        ),
        circle(16.5, 8.5, 2.5, false),
        path("M21 20 L21 18.5 A3.5 3.5 0 0 0 18 15", false),
    ],
};

/// Crossed blades representing combat/arena matchups.
pub const SWORDS: IconSpec = IconSpec {
    id: IconId::Swords,
    slug: "swords",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "Combat",
    default_size: IconSize::Sm,
    primitives: &[
        line(14.5, 14.5, 20.0, 20.0),
        line(18.0, 14.0, 14.0, 18.0),
        path("M4 4 L7 4 L15.5 12.5 L12.5 15.5 L4 7 Z", false),
        path("M20 4 L17 4 L13 8 M8.5 12.5 L4 20 M6 14 L10 18", false),
    ],
};

/// Targeting reticle with four tick marks.
pub const CROSSHAIR: IconSpec = IconSpec {
    id: IconId::Crosshair,
    slug: "crosshair",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "Target",
    default_size: IconSize::Sm,
    primitives: &[
        circle(12.0, 12.0, 8.0, false),
        line(12.0, 2.5, 12.0, 6.5),
        line(12.0, 17.5, 12.0, 21.5),
        line(2.5, 12.0, 6.5, 12.0),
        line(17.5, 12.0, 21.5, 12.0),
    ],
};

/// Stylized dual-lobe brain outline for AI/strategy views.
pub const BRAIN: IconSpec = IconSpec {
    id: IconId::Brain,
    slug: "brain",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "Strategy",
    default_size: IconSize::Sm,
    primitives: &[
        line(12.0, 5.0, 12.0, 19.5),
        path(
            "M12 6 C11 3.5 7 3.5 6 6 C3.5 6.5 3 10 4.5 12 C3 14.5 4.5 18 7.5 18 \
             C8 20.5 11.5 20.5 12 18.5",
            false,
        ),
        path(
            "M12 6 C13 3.5 17 3.5 18 6 C20.5 6.5 21 10 19.5 12 C21 14.5 19.5 18 16.5 18 \
             C16 20.5 12.5 20.5 12 18.5",
            false,
        ),
    ],
};

/// Trophy cup with handles and base.
pub const TROPHY: IconSpec = IconSpec {
    id: IconId::Trophy,
    slug: "trophy",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "Rankings",
    default_size: IconSize::Sm,
    primitives: &[
        path("M7 4 L17 4 L17 10 A5 5 0 0 1 7 10 Z", false),
        path(
            "M7 6 L4.5 6 A2 2 0 0 0 4.5 10 L7 10 M17 6 L19.5 6 A2 2 0 0 1 19.5 10 L17 10",
            false,
        ),
        line(12.0, 15.0, 12.0, 20.0),
        line(8.0, 20.0, 16.0, 20.0),
    ],
};

/// Rounded six-sided die with pips.
pub const DICE: IconSpec = IconSpec {
    id: IconId::Dice,
    slug: "dice",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "Simulation",
    default_size: IconSize::Sm,
    primitives: &[
        rect(3.5, 3.5, 17.0, 17.0, 3.0, false),
        line(8.5, 8.5, 8.51, 8.5),
        line(15.5, 8.5, 15.51, 8.5),
        line(12.0, 12.0, 12.01, 12.0),
        line(8.5, 15.5, 8.51, 15.5),
        line(15.5, 15.5, 15.51, 15.5),
    ],
};

/// Vertical bar chart inside L-axes.
pub const BAR_CHART: IconSpec = IconSpec {
    id: IconId::BarChart,
    slug: "bar-chart",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "Bar chart",
    default_size: IconSize::Sm,
    primitives: &[
        polyline("3.5 4 3.5 20 20.5 20", false),
        line(8.5, 16.5, 8.5, 11.5),
        line(13.0, 16.5, 13.0, 7.0),
        line(17.5, 16.5, 17.5, 10.0),
    ],
};

/// Multi-point line chart inside L-axes.
pub const LINE_CHART: IconSpec = IconSpec {
    id: IconId::LineChart,
    slug: "line-chart",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "Line chart",
    default_size: IconSize::Sm,
    primitives: &[
        polyline("3.5 4 3.5 20 20.5 20", false),
        polyline("7 14.5 11.5 10 15 13 19.5 7.5", false),
    ],
};

/// Document scroll with text lines representing logs/reports.
pub const SCROLL_TEXT: IconSpec = IconSpec {
    id: IconId::ScrollText,
    slug: "scroll-text",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "Logs",
    default_size: IconSize::Sm,
    primitives: &[
        rect(5.0, 3.0, 14.0, 18.0, 2.0, false),
        line(8.5, 8.0, 15.5, 8.0),
        line(8.5, 12.0, 15.5, 12.0),
        line(8.5, 16.0, 12.5, 16.0),
    ],
};

/// Paired looping arrows representing repeat/replay.
pub const REPEAT: IconSpec = IconSpec {
    id: IconId::Repeat,
    slug: "repeat",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "Repeat",
    default_size: IconSize::Sm,
    primitives: &[
        polyline("16.5 3.5 20 7 16.5 10.5", false),
        path("M4 12 L4 9.5 A2.5 2.5 0 0 1 6.5 7 L20 7", false),
        polyline("7.5 20.5 4 17 7.5 13.5", false),
        path("M20 12 L20 14.5 A2.5 2.5 0 0 1 17.5 17 L4 17", false),
    ],
};

/// Paired four-point stars representing AI model/reasoning roles.
pub const SPARKLES: IconSpec = IconSpec {
    id: IconId::Sparkles,
    slug: "sparkles",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "AI model",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M10 3 L11.6 8.4 L17 10 L11.6 11.6 L10 17 L8.4 11.6 L3 10 L8.4 8.4 Z",
            false,
        ),
        path(
            "M18 14 L18.9 16.6 L21.5 17.5 L18.9 18.4 L18 21 L17.1 18.4 L14.5 17.5 L17.1 16.6 Z",
            false,
        ),
    ],
};

/// Minimal robot head representing autonomous coding agents.
pub const BOT: IconSpec = IconSpec {
    id: IconId::Bot,
    slug: "bot",
    category: IconCategory::Lab,
    group: IconGroup::LabExperiments,
    aria_hint: "Agent",
    default_size: IconSize::Sm,
    primitives: &[
        line(12.0, 3.5, 12.0, 7.0),
        rect(4.0, 7.0, 16.0, 12.5, 2.5, false),
        line(2.0, 12.5, 4.0, 12.5),
        line(20.0, 12.5, 22.0, 12.5),
        line(9.0, 12.0, 9.0, 14.0),
        line(15.0, 12.0, 15.0, 14.0),
    ],
};
