//! Audio, voice, calling, and volume control icon definitions (12 glyphs).

use crate::group::{IconCategory, IconGroup};
use crate::id::{IconId, IconSize};
use crate::spec::{IconSpec, line, path, polygon, polyline, rect};

const HANDSET_PATH: &str = "M5.2 3.5 L8.5 3.5 L10.2 7.5 L8.3 9.4 C9.6 12 12 14.4 14.6 15.7 \
    L16.5 13.8 L20.5 15.5 L20.5 18.8 A2.2 2.2 0 0 1 18.3 20.8 \
    C10.4 20 4 13.6 3.2 5.7 A2.2 2.2 0 0 1 5.2 3.5 Z";

/// Condenser microphone capsule on stand.
pub const MIC: IconSpec = IconSpec {
    id: IconId::Mic,
    slug: "mic",
    category: IconCategory::Domain,
    group: IconGroup::AudioVoice,
    aria_hint: "Microphone",
    default_size: IconSize::Sm,
    primitives: &[
        rect(9.0, 2.5, 6.0, 11.0, 3.0, false),
        path(
            "M5.5 10.5 L5.5 11.5 A6.5 6.5 0 0 0 18.5 11.5 L18.5 10.5",
            false,
        ),
        line(12.0, 18.0, 12.0, 21.5),
        line(8.5, 21.5, 15.5, 21.5),
    ],
};

/// Muted microphone with diagonal slash.
pub const MIC_OFF: IconSpec = IconSpec {
    id: IconId::MicOff,
    slug: "mic-off",
    category: IconCategory::Domain,
    group: IconGroup::AudioVoice,
    aria_hint: "Microphone muted",
    default_size: IconSize::Sm,
    primitives: &[
        path("M9 5.5 A3 3 0 0 1 15 5.5 L15 10", false),
        path("M9 9.5 L9 10.5 A3 3 0 0 0 14.1 12.6", false),
        path("M5.5 10.5 L5.5 11.5 A6.5 6.5 0 0 0 16.2 16.4", false),
        path("M18.5 10.5 L18.5 11.5 A6.5 6.5 0 0 1 18.2 13.5", false),
        line(12.0, 18.0, 12.0, 21.5),
        line(8.5, 21.5, 15.5, 21.5),
        line(3.0, 3.0, 21.0, 21.0),
    ],
};

/// Over-ear headphones outline.
pub const HEADPHONES: IconSpec = IconSpec {
    id: IconId::Headphones,
    slug: "headphones",
    category: IconCategory::Domain,
    group: IconGroup::AudioVoice,
    aria_hint: "Headphones",
    default_size: IconSize::Sm,
    primitives: &[
        path("M3.5 14 L3.5 12 A8.5 8.5 0 0 1 20.5 12 L20.5 14", false),
        rect(3.5, 13.5, 4.0, 6.5, 2.0, false),
        rect(16.5, 13.5, 4.0, 6.5, 2.0, false),
    ],
};

/// Deafened headphones with diagonal slash.
pub const HEADPHONES_OFF: IconSpec = IconSpec {
    id: IconId::HeadphonesOff,
    slug: "headphones-off",
    category: IconCategory::Domain,
    group: IconGroup::AudioVoice,
    aria_hint: "Deafened",
    default_size: IconSize::Sm,
    primitives: &[
        path("M8.2 4.4 A8.5 8.5 0 0 1 20.5 12 L20.5 16", false),
        path("M3.5 14 L3.5 12 A8.5 8.5 0 0 1 4.8 7.5", false),
        rect(3.5, 13.5, 4.0, 6.5, 2.0, false),
        path(
            "M16.5 13.5 L18.5 13.5 A2 2 0 0 1 20.5 15.5 L20.5 16.5",
            false,
        ),
        line(3.0, 3.0, 21.0, 21.0),
    ],
};

/// Speaker cone with two sound wave arcs.
pub const VOLUME: IconSpec = IconSpec {
    id: IconId::Volume,
    slug: "volume",
    category: IconCategory::Domain,
    group: IconGroup::AudioVoice,
    aria_hint: "Volume",
    default_size: IconSize::Sm,
    primitives: &[
        polygon("3.5 9.5 7.5 9.5 12.5 5 12.5 19 7.5 14.5 3.5 14.5", false),
        path("M15.8 8.8 A4.5 4.5 0 0 1 15.8 15.2", false),
        path("M18.4 6.2 A8.2 8.2 0 0 1 18.4 17.8", false),
    ],
};

/// Speaker cone with mute cross.
pub const VOLUME_MUTE: IconSpec = IconSpec {
    id: IconId::VolumeMute,
    slug: "volume-mute",
    category: IconCategory::Domain,
    group: IconGroup::AudioVoice,
    aria_hint: "Volume muted",
    default_size: IconSize::Sm,
    primitives: &[
        polygon("3.5 9.5 7.5 9.5 12.5 5 12.5 19 7.5 14.5 3.5 14.5", false),
        line(16.0, 9.5, 21.0, 14.5),
        line(21.0, 9.5, 16.0, 14.5),
    ],
};

/// Speaker cone with single low-volume sound wave arc.
pub const VOLUME_LOW: IconSpec = IconSpec {
    id: IconId::VolumeLow,
    slug: "volume-low",
    category: IconCategory::Domain,
    group: IconGroup::AudioVoice,
    aria_hint: "Low volume",
    default_size: IconSize::Sm,
    primitives: &[
        polygon("3.5 9.5 7.5 9.5 12.5 5 12.5 19 7.5 14.5 3.5 14.5", false),
        path("M15.8 8.8 A4.5 4.5 0 0 1 15.8 15.2", false),
    ],
};

/// Classic handset outline representing voice calling.
pub const PHONE: IconSpec = IconSpec {
    id: IconId::Phone,
    slug: "phone",
    category: IconCategory::Domain,
    group: IconGroup::AudioVoice,
    aria_hint: "Call",
    default_size: IconSize::Sm,
    primitives: &[path(HANDSET_PATH, false)],
};

/// Handset with two active signal arcs representing an active call.
pub const PHONE_CALL: IconSpec = IconSpec {
    id: IconId::PhoneCall,
    slug: "phone-call",
    category: IconCategory::Domain,
    group: IconGroup::AudioVoice,
    aria_hint: "Active call",
    default_size: IconSize::Sm,
    primitives: &[
        path(HANDSET_PATH, false),
        path("M14.5 6.5 A3 3 0 0 1 17.5 9.5", false),
        path("M14.5 3.5 A6 6 0 0 1 20.5 9.5", false),
    ],
};

/// Broken handset with diagonal slash representing call hangup or disconnect.
pub const PHONE_OFF: IconSpec = IconSpec {
    id: IconId::PhoneOff,
    slug: "phone-off",
    category: IconCategory::Domain,
    group: IconGroup::AudioVoice,
    aria_hint: "End call",
    default_size: IconSize::Sm,
    primitives: &[
        path("M6.6 3.5 L8.5 3.5 L10.2 7.5", false),
        path("M16.5 13.8 L20.5 15.5 L20.5 17.8", false),
        path("M8.8 10 C10 12.3 12.1 14.3 14.3 15.5", false),
        path("M3.4 6.2 C4.3 13.8 10.5 20 18.2 20.8", false),
        line(3.0, 3.0, 21.0, 21.0),
    ],
};

/// Handset with inward arrow representing an incoming call.
pub const PHONE_INCOMING: IconSpec = IconSpec {
    id: IconId::PhoneIncoming,
    slug: "phone-incoming",
    category: IconCategory::Domain,
    group: IconGroup::AudioVoice,
    aria_hint: "Incoming call",
    default_size: IconSize::Sm,
    primitives: &[
        path(HANDSET_PATH, false),
        polyline("14.5 4.5 14.5 9.5 19.5 9.5", false),
        line(20.5, 3.5, 14.5, 9.5),
    ],
};

/// Handset with cross mark representing a missed call.
pub const PHONE_MISSED: IconSpec = IconSpec {
    id: IconId::PhoneMissed,
    slug: "phone-missed",
    category: IconCategory::Domain,
    group: IconGroup::AudioVoice,
    aria_hint: "Missed call",
    default_size: IconSize::Sm,
    primitives: &[
        path(HANDSET_PATH, false),
        line(15.0, 4.5, 20.0, 9.5),
        line(20.0, 4.5, 15.0, 9.5),
    ],
};
