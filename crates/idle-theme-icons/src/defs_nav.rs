//! Navigation, shell chrome, arrow, chevron, and overflow icon definitions (23 glyphs).

use crate::group::{IconCategory, IconGroup};
use crate::id::{IconId, IconSize};
use crate::spec::{IconSpec, circle, line, path, polyline, rect};

/// 8-tooth gear outline with inner circle (`r=3`).
pub const SETTINGS: IconSpec = IconSpec {
    id: IconId::Settings,
    slug: "settings",
    category: IconCategory::Nav,
    group: IconGroup::Settings,
    aria_hint: "Settings",
    default_size: IconSize::Sm,
    primitives: &[
        circle(12.0, 12.0, 3.0, false),
        path(
            "M10.5 3.2 L13.5 3.2 L14.1 5.6 L16.2 6.5 L18.3 5.2 L20.4 7.3 L19.1 9.4 \
             L20.0 11.5 L21.8 12.0 L20.0 12.5 L19.1 14.6 L20.4 16.7 \
             L18.3 18.8 L16.2 17.5 L14.1 18.4 L13.5 20.8 L10.5 20.8 L9.9 18.4 \
             L7.8 17.5 L5.7 18.8 L3.6 16.7 L4.9 14.6 L4.0 12.5 L2.2 12.0 L4.0 11.5 \
             L4.9 9.4 L3.6 7.3 L5.7 5.2 L7.8 6.5 L9.9 5.6 Z",
            false,
        ),
    ],
};

/// Sun circle (`r=4`) with 8 radial rays.
pub const SUN: IconSpec = IconSpec {
    id: IconId::Sun,
    slug: "sun",
    category: IconCategory::Nav,
    group: IconGroup::ThemeToggle,
    aria_hint: "Switch to light theme",
    default_size: IconSize::Sm,
    primitives: &[
        circle(12.0, 12.0, 4.0, false),
        line(12.0, 2.5, 12.0, 4.5),
        line(12.0, 19.5, 12.0, 21.5),
        line(2.5, 12.0, 4.5, 12.0),
        line(19.5, 12.0, 21.5, 12.0),
        line(5.3, 5.3, 6.7, 6.7),
        line(17.3, 17.3, 18.7, 18.7),
        line(18.7, 5.3, 17.3, 6.7),
        line(6.7, 17.3, 5.3, 18.7),
    ],
};

/// Single-path crescent moon.
pub const MOON: IconSpec = IconSpec {
    id: IconId::Moon,
    slug: "moon",
    category: IconCategory::Nav,
    group: IconGroup::ThemeToggle,
    aria_hint: "Switch to dark theme",
    default_size: IconSize::Sm,
    primitives: &[path(
        "M12.5 3.2 A8.8 8.8 0 1 0 20.8 14.2 A6.8 6.8 0 0 1 12.5 3.2 Z",
        false,
    )],
};

/// Rounded window frame with left sidebar rail divider.
pub const PANEL_LEFT: IconSpec = IconSpec {
    id: IconId::PanelLeft,
    slug: "panel-left",
    category: IconCategory::Nav,
    group: IconGroup::SidebarToggle,
    aria_hint: "Toggle sidebar",
    default_size: IconSize::Sm,
    primitives: &[
        rect(3.0, 3.0, 18.0, 18.0, 2.5, false),
        line(9.0, 3.0, 9.0, 21.0),
    ],
};

/// Crisp diagonal X (`6,6 -> 18,18`, `18,6 -> 6,18`).
pub const CLOSE: IconSpec = IconSpec {
    id: IconId::Close,
    slug: "close",
    category: IconCategory::Nav,
    group: IconGroup::CloseDismiss,
    aria_hint: "Close",
    default_size: IconSize::Sm,
    primitives: &[line(6.0, 6.0, 18.0, 18.0), line(18.0, 6.0, 6.0, 18.0)],
};

/// Circle (`r=9`) with centered stem and dot `i`.
pub const INFO: IconSpec = IconSpec {
    id: IconId::Info,
    slug: "info",
    category: IconCategory::Nav,
    group: IconGroup::InfoHelp,
    aria_hint: "More information",
    default_size: IconSize::Sm,
    primitives: &[
        circle(12.0, 12.0, 9.0, false),
        line(12.0, 11.0, 12.0, 16.0),
        line(12.0, 8.0, 12.01, 8.0),
    ],
};

/// Magnifying lens circle (`r=7`) with diagonal handle.
pub const SEARCH: IconSpec = IconSpec {
    id: IconId::Search,
    slug: "search",
    category: IconCategory::Nav,
    group: IconGroup::SearchBrowse,
    aria_hint: "Search",
    default_size: IconSize::Sm,
    primitives: &[circle(10.5, 10.5, 7.0, false), line(20.5, 20.5, 15.5, 15.5)],
};

/// 2x2 rounded bento grid representing Overview.
pub const LAYOUT_GRID: IconSpec = IconSpec {
    id: IconId::LayoutGrid,
    slug: "layout-grid",
    category: IconCategory::Nav,
    group: IconGroup::NavigateHomeOverview,
    aria_hint: "Overview",
    default_size: IconSize::Sm,
    primitives: &[
        rect(3.0, 3.0, 7.5, 7.5, 1.5, false),
        rect(13.5, 3.0, 7.5, 7.5, 1.5, false),
        rect(3.0, 13.5, 7.5, 7.5, 1.5, false),
        rect(13.5, 13.5, 7.5, 7.5, 1.5, false),
    ],
};

/// Peaked house outline representing Home.
pub const HOME: IconSpec = IconSpec {
    id: IconId::Home,
    slug: "home",
    category: IconCategory::Nav,
    group: IconGroup::NavigateHomeOverview,
    aria_hint: "Home",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M3 10.5 L12 3 L21 10.5 L21 19.5 A1.5 1.5 0 0 1 19.5 21 L4.5 21 \
             A1.5 1.5 0 0 1 3 19.5 Z",
            false,
        ),
        path("M9 21 L9 14 L15 14 L15 21", false),
    ],
};

/// Left directional arrow.
pub const ARROW_LEFT: IconSpec = IconSpec {
    id: IconId::ArrowLeft,
    slug: "arrow-left",
    category: IconCategory::Nav,
    group: IconGroup::NavigateBackForward,
    aria_hint: "Back",
    default_size: IconSize::Sm,
    primitives: &[
        line(19.0, 12.0, 5.0, 12.0),
        polyline("11 6 5 12 11 18", false),
    ],
};

/// Right directional arrow.
pub const ARROW_RIGHT: IconSpec = IconSpec {
    id: IconId::ArrowRight,
    slug: "arrow-right",
    category: IconCategory::Nav,
    group: IconGroup::NavigateBackForward,
    aria_hint: "Forward",
    default_size: IconSize::Sm,
    primitives: &[
        line(5.0, 12.0, 19.0, 12.0),
        polyline("13 6 19 12 13 18", false),
    ],
};

/// Up directional arrow.
pub const ARROW_UP: IconSpec = IconSpec {
    id: IconId::ArrowUp,
    slug: "arrow-up",
    category: IconCategory::Nav,
    group: IconGroup::ReorderDragArrows,
    aria_hint: "Move up",
    default_size: IconSize::Sm,
    primitives: &[
        line(12.0, 19.0, 12.0, 5.0),
        polyline("6 11 12 5 18 11", false),
    ],
};

/// Down directional arrow.
pub const ARROW_DOWN: IconSpec = IconSpec {
    id: IconId::ArrowDown,
    slug: "arrow-down",
    category: IconCategory::Nav,
    group: IconGroup::ReorderDragArrows,
    aria_hint: "Move down",
    default_size: IconSize::Sm,
    primitives: &[
        line(12.0, 5.0, 12.0, 19.0),
        polyline("6 13 12 19 18 13", false),
    ],
};

/// Bidirectional swap arrows.
pub const ARROW_LEFT_RIGHT: IconSpec = IconSpec {
    id: IconId::ArrowLeftRight,
    slug: "arrow-left-right",
    category: IconCategory::Nav,
    group: IconGroup::ReorderDragArrows,
    aria_hint: "Swap",
    default_size: IconSize::Sm,
    primitives: &[
        polyline("16 4 20 8 16 12", false),
        line(4.0, 8.0, 20.0, 8.0),
        polyline("8 20 4 16 8 12", false),
        line(20.0, 16.0, 4.0, 16.0),
    ],
};

/// Left 90-degree chevron.
pub const CHEVRON_LEFT: IconSpec = IconSpec {
    id: IconId::ChevronLeft,
    slug: "chevron-left",
    category: IconCategory::Nav,
    group: IconGroup::NavigateBackForward,
    aria_hint: "Back",
    default_size: IconSize::Sm,
    primitives: &[polyline("15 6 9 12 15 18", false)],
};

/// Right 90-degree chevron.
pub const CHEVRON_RIGHT: IconSpec = IconSpec {
    id: IconId::ChevronRight,
    slug: "chevron-right",
    category: IconCategory::Nav,
    group: IconGroup::ExpandCollapseChevron,
    aria_hint: "Expand",
    default_size: IconSize::Sm,
    primitives: &[polyline("9 6 15 12 9 18", false)],
};

/// Down 90-degree chevron.
pub const CHEVRON_DOWN: IconSpec = IconSpec {
    id: IconId::ChevronDown,
    slug: "chevron-down",
    category: IconCategory::Nav,
    group: IconGroup::ExpandCollapseChevron,
    aria_hint: "Expand",
    default_size: IconSize::Sm,
    primitives: &[polyline("6 9 12 15 18 9", false)],
};

/// Up 90-degree chevron.
pub const CHEVRON_UP: IconSpec = IconSpec {
    id: IconId::ChevronUp,
    slug: "chevron-up",
    category: IconCategory::Nav,
    group: IconGroup::ExpandCollapseChevron,
    aria_hint: "Collapse",
    default_size: IconSize::Sm,
    primitives: &[polyline("6 15 12 9 18 15", false)],
};

/// Stacked up/down chevrons for unsorted table columns.
pub const CHEVRONS_UP_DOWN: IconSpec = IconSpec {
    id: IconId::ChevronsUpDown,
    slug: "chevrons-up-down",
    category: IconCategory::Nav,
    group: IconGroup::SortDirection,
    aria_hint: "Sort",
    default_size: IconSize::Sm,
    primitives: &[
        polyline("8 9 12 5 16 9", false),
        polyline("8 15 12 19 16 15", false),
    ],
};

/// Three filled horizontal overflow dots (`r=1.5`).
pub const MORE_HORIZONTAL: IconSpec = IconSpec {
    id: IconId::MoreHorizontal,
    slug: "more-horizontal",
    category: IconCategory::Nav,
    group: IconGroup::OverflowMore,
    aria_hint: "More actions",
    default_size: IconSize::Sm,
    primitives: &[
        circle(5.5, 12.0, 1.5, true),
        circle(12.0, 12.0, 1.5, true),
        circle(18.5, 12.0, 1.5, true),
    ],
};

/// 2x3 filled drag-handle dot grid.
pub const GRIP_VERTICAL: IconSpec = IconSpec {
    id: IconId::GripVertical,
    slug: "grip-vertical",
    category: IconCategory::Nav,
    group: IconGroup::ReorderDragArrows,
    aria_hint: "Drag to reorder",
    default_size: IconSize::Sm,
    primitives: &[
        circle(9.0, 6.0, 1.3, true),
        circle(15.0, 6.0, 1.3, true),
        circle(9.0, 12.0, 1.3, true),
        circle(15.0, 12.0, 1.3, true),
        circle(9.0, 18.0, 1.3, true),
        circle(15.0, 18.0, 1.3, true),
    ],
};

/// Circular clock face with hour and minute hands.
pub const CLOCK: IconSpec = IconSpec {
    id: IconId::Clock,
    slug: "clock",
    category: IconCategory::Nav,
    group: IconGroup::ActivityTelemetry,
    aria_hint: "Elapsed time",
    default_size: IconSize::Sm,
    primitives: &[
        circle(12.0, 12.0, 9.0, false),
        polyline("12 7 12 12 15.5 14", false),
    ],
};

/// Opposing diagonal expand arrows representing maximize/fullscreen.
pub const MAXIMIZE: IconSpec = IconSpec {
    id: IconId::Maximize,
    slug: "maximize",
    category: IconCategory::Nav,
    group: IconGroup::ExpandCollapseChevron,
    aria_hint: "Expand",
    default_size: IconSize::Sm,
    primitives: &[
        polyline("15 3.5 20.5 3.5 20.5 9", false),
        polyline("9 20.5 3.5 20.5 3.5 15", false),
        line(20.5, 3.5, 14.0, 10.0),
        line(3.5, 20.5, 10.0, 14.0),
    ],
};
