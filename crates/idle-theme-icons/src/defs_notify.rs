//! Notification, visibility, integration, and guide icon definitions (7 glyphs).

use crate::group::{IconCategory, IconGroup};
use crate::id::{IconId, IconSize};
use crate::spec::{IconSpec, circle, line, path};

/// Circle (`r=9`) with question mark stem and dot representing contextual help.
pub const HELP_CIRCLE: IconSpec = IconSpec {
    id: IconId::HelpCircle,
    slug: "help-circle",
    category: IconCategory::Nav,
    group: IconGroup::InfoHelp,
    aria_hint: "Help",
    default_size: IconSize::Sm,
    primitives: &[
        circle(12.0, 12.0, 9.0, false),
        path(
            "M9.2 9.2 A2.8 2.8 0 0 1 14.8 9.2 C14.8 11.2 12 11.6 12 13.5",
            false,
        ),
        line(12.0, 17.0, 12.01, 17.0),
    ],
};

/// Open eye outline representing reveal/show visibility.
pub const EYE: IconSpec = IconSpec {
    id: IconId::Eye,
    slug: "eye",
    category: IconCategory::Actions,
    group: IconGroup::SafetyShield,
    aria_hint: "Show",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M2.5 12 C4.8 7.5 8.1 5.5 12 5.5 C15.9 5.5 19.2 7.5 21.5 12 \
             C19.2 16.5 15.9 18.5 12 18.5 C8.1 18.5 4.8 16.5 2.5 12 Z",
            false,
        ),
        circle(12.0, 12.0, 3.0, false),
    ],
};

/// Crossed-out eye outline representing hide/mask visibility.
pub const EYE_OFF: IconSpec = IconSpec {
    id: IconId::EyeOff,
    slug: "eye-off",
    category: IconCategory::Actions,
    group: IconGroup::SafetyShield,
    aria_hint: "Hide",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M9.9 5.8 C10.6 5.6 11.3 5.5 12 5.5 C15.9 5.5 19.2 7.5 21.5 12 \
             C20.7 13.5 19.7 14.8 18.5 15.8",
            false,
        ),
        path(
            "M5.6 8.2 C4.4 9.2 3.3 10.5 2.5 12 C4.8 16.5 8.1 18.5 12 18.5 \
             C12.9 18.5 13.7 18.4 14.5 18.2",
            false,
        ),
        path("M9.9 9.9 A3 3 0 0 0 14.1 14.1", false),
        line(3.0, 3.0, 21.0, 21.0),
    ],
};

/// Classic notification bell outline.
pub const BELL: IconSpec = IconSpec {
    id: IconId::Bell,
    slug: "bell",
    category: IconCategory::Domain,
    group: IconGroup::InboxNotifications,
    aria_hint: "Notifications",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M6 8.5 A6 6 0 0 1 18 8.5 C18 14.5 20.5 16.5 20.5 16.5 L3.5 16.5 \
             C3.5 16.5 6 14.5 6 8.5 Z",
            false,
        ),
        path("M10.3 20 A2 2 0 0 0 13.7 20", false),
    ],
};

/// Muted notification bell with diagonal slash.
pub const BELL_OFF: IconSpec = IconSpec {
    id: IconId::BellOff,
    slug: "bell-off",
    category: IconCategory::Domain,
    group: IconGroup::InboxNotifications,
    aria_hint: "Notifications muted",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M8.6 3.5 A6 6 0 0 1 18 8.5 C18 11.2 18.6 13.1 19.3 14.4",
            false,
        ),
        path("M6.1 9.5 C5.8 14.4 3.5 16.5 3.5 16.5 L16.5 16.5", false),
        path("M10.3 20 A2 2 0 0 0 13.7 20", false),
        line(3.0, 3.0, 21.0, 21.0),
    ],
};

/// Rounded speech bubble representing chat messages or webhook alerts.
pub const MESSAGE_SQUARE: IconSpec = IconSpec {
    id: IconId::MessageSquare,
    slug: "message-square",
    category: IconCategory::Domain,
    group: IconGroup::InboxNotifications,
    aria_hint: "Messages",
    default_size: IconSize::Sm,
    primitives: &[path(
        "M20.5 15 A2 2 0 0 1 18.5 17 L7.5 17 L3.5 21 L3.5 5.5 A2 2 0 0 1 5.5 3.5 \
         L18.5 3.5 A2 2 0 0 1 20.5 5.5 Z",
        false,
    )],
};

/// Two-prong plug outline representing integrations and webhooks.
pub const PLUG: IconSpec = IconSpec {
    id: IconId::Plug,
    slug: "plug",
    category: IconCategory::Domain,
    group: IconGroup::SendShare,
    aria_hint: "Integration",
    default_size: IconSize::Sm,
    primitives: &[
        line(9.0, 3.0, 9.0, 8.0),
        line(15.0, 3.0, 15.0, 8.0),
        path("M6 8 L18 8 L18 11.5 A6 6 0 0 1 6 11.5 Z", false),
        line(12.0, 17.5, 12.0, 21.0),
    ],
};
