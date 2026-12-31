//! Action, media playback, feedback, and file operation icon definitions (23 glyphs).

use crate::group::{IconCategory, IconGroup};
use crate::id::{IconId, IconSize};
use crate::spec::{IconSpec, circle, line, path, polygon, polyline, rect};

/// Circular reload arrow (270-degree arc plus chevron head).
pub const REFRESH: IconSpec = IconSpec {
    id: IconId::Refresh,
    slug: "refresh",
    category: IconCategory::Actions,
    group: IconGroup::RefreshReload,
    aria_hint: "Refresh",
    default_size: IconSize::Sm,
    primitives: &[
        path("M19.5 9.5 A8 8 0 1 0 20 12.5", false),
        polyline("19.5 4.5 19.5 9.5 14.5 9.5", false),
    ],
};

/// Solid filled rounded play triangle.
pub const PLAY: IconSpec = IconSpec {
    id: IconId::Play,
    slug: "play",
    category: IconCategory::Actions,
    group: IconGroup::PlayResume,
    aria_hint: "Play",
    default_size: IconSize::Sm,
    primitives: &[polygon("7 4.5 19.5 12 7 19.5", true)],
};

/// Two rounded vertical pause bars.
pub const PAUSE: IconSpec = IconSpec {
    id: IconId::Pause,
    slug: "pause",
    category: IconCategory::Actions,
    group: IconGroup::Pause,
    aria_hint: "Pause",
    default_size: IconSize::Sm,
    primitives: &[
        rect(6.5, 4.5, 4.0, 15.0, 1.0, false),
        rect(13.5, 4.5, 4.0, 15.0, 1.0, false),
    ],
};

/// Solid filled rounded stop square inset 6px.
pub const STOP: IconSpec = IconSpec {
    id: IconId::Stop,
    slug: "stop",
    category: IconCategory::Actions,
    group: IconGroup::StopCancel,
    aria_hint: "Stop",
    default_size: IconSize::Sm,
    primitives: &[rect(6.0, 6.0, 12.0, 12.0, 2.0, true)],
};

/// Symmetric plus cross.
pub const PLUS: IconSpec = IconSpec {
    id: IconId::Plus,
    slug: "plus",
    category: IconCategory::Actions,
    group: IconGroup::AddPinCreate,
    aria_hint: "Add",
    default_size: IconSize::Sm,
    primitives: &[line(12.0, 5.0, 12.0, 19.0), line(5.0, 12.0, 19.0, 12.0)],
};

/// Symmetric horizontal minus bar.
pub const MINUS: IconSpec = IconSpec {
    id: IconId::Minus,
    slug: "minus",
    category: IconCategory::Actions,
    group: IconGroup::DecrementIncrement,
    aria_hint: "Decrease",
    default_size: IconSize::Sm,
    primitives: &[line(5.0, 12.0, 19.0, 12.0)],
};

/// Angled pushpin outline.
pub const PIN: IconSpec = IconSpec {
    id: IconId::Pin,
    slug: "pin",
    category: IconCategory::Actions,
    group: IconGroup::AddPinCreate,
    aria_hint: "Pin",
    default_size: IconSize::Sm,
    primitives: &[
        path("M12 17 L12 21.5", false),
        path(
            "M9 3.5 L15 3.5 L14.2 10 L17.5 13 L17.5 15 L6.5 15 L6.5 13 L9.8 10 Z",
            false,
        ),
    ],
};

/// Crisp checkmark (`5,12 -> 10,17 -> 19,7`).
pub const CHECK: IconSpec = IconSpec {
    id: IconId::Check,
    slug: "check",
    category: IconCategory::Actions,
    group: IconGroup::ConfirmCheck,
    aria_hint: "Confirmed",
    default_size: IconSize::Sm,
    primitives: &[polyline("5 12 10 17 19 7", false)],
};

/// Rounded warning triangle with exclamation bar and dot.
pub const ALERT_TRIANGLE: IconSpec = IconSpec {
    id: IconId::AlertTriangle,
    slug: "alert-triangle",
    category: IconCategory::Actions,
    group: IconGroup::WarningAlert,
    aria_hint: "Warning",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M10.3 4.2 L2.9 17.5 A2 2 0 0 0 4.6 20.5 L19.4 20.5 \
             A2 2 0 0 0 21.1 17.5 L13.7 4.2 A2 2 0 0 0 10.3 4.2 Z",
            false,
        ),
        line(12.0, 9.2, 12.0, 13.5),
        line(12.0, 16.8, 12.01, 16.8),
    ],
};

/// Circle (`r=9`) with exclamation bar and dot.
pub const ALERT_CIRCLE: IconSpec = IconSpec {
    id: IconId::AlertCircle,
    slug: "alert-circle",
    category: IconCategory::Actions,
    group: IconGroup::ErrorDanger,
    aria_hint: "Error",
    default_size: IconSize::Sm,
    primitives: &[
        circle(12.0, 12.0, 9.0, false),
        line(12.0, 7.5, 12.0, 12.5),
        line(12.0, 16.0, 12.01, 16.0),
    ],
};

/// Circle (`r=9`) with diagonal X for halted/failed states.
pub const X_CIRCLE: IconSpec = IconSpec {
    id: IconId::XCircle,
    slug: "x-circle",
    category: IconCategory::Actions,
    group: IconGroup::ErrorDanger,
    aria_hint: "Error",
    default_size: IconSize::Sm,
    primitives: &[
        circle(12.0, 12.0, 9.0, false),
        line(9.0, 9.0, 15.0, 15.0),
        line(15.0, 9.0, 9.0, 15.0),
    ],
};

/// Open square with northeast launch arrow.
pub const EXTERNAL_LINK: IconSpec = IconSpec {
    id: IconId::ExternalLink,
    slug: "external-link",
    category: IconCategory::Actions,
    group: IconGroup::ExternalLink,
    aria_hint: "Opens in external browser",
    default_size: IconSize::Sm,
    primitives: &[
        path("M15 3.5 L20.5 3.5 L20.5 9", false),
        line(10.5, 13.5, 20.5, 3.5),
        path(
            "M18.5 13.5 L18.5 18.5 A2 2 0 0 1 16.5 20.5 L5.5 20.5 \
             A2 2 0 0 1 3.5 18.5 L3.5 7.5 A2 2 0 0 1 5.5 5.5 L10.5 5.5",
            false,
        ),
    ],
};

/// 5-point outlined favorite star.
pub const STAR: IconSpec = IconSpec {
    id: IconId::Star,
    slug: "star",
    category: IconCategory::Actions,
    group: IconGroup::FavoriteStar,
    aria_hint: "Favorite",
    default_size: IconSize::Sm,
    primitives: &[polygon(
        "12 3 14.8 8.7 21 9.6 16.5 14 17.6 20.2 12 17.2 6.4 20.2 7.5 14 3 9.6 9.2 8.7",
        false,
    )],
};

/// 5-point solid filled favorite star.
pub const STAR_FILLED: IconSpec = IconSpec {
    id: IconId::StarFilled,
    slug: "star-filled",
    category: IconCategory::Actions,
    group: IconGroup::FavoriteStar,
    aria_hint: "Favorited",
    default_size: IconSize::Sm,
    primitives: &[polygon(
        "12 3 14.8 8.7 21 9.6 16.5 14 17.6 20.2 12 17.2 6.4 20.2 7.5 14 3 9.6 9.2 8.7",
        true,
    )],
};

/// Overlapping rounded rectangles representing clipboard copy.
pub const COPY: IconSpec = IconSpec {
    id: IconId::Copy,
    slug: "copy",
    category: IconCategory::Actions,
    group: IconGroup::CopyClipboard,
    aria_hint: "Copy to clipboard",
    default_size: IconSize::Sm,
    primitives: &[
        rect(8.5, 8.5, 12.0, 12.0, 2.0, false),
        path(
            "M15.5 8.5 L15.5 5.5 A2 2 0 0 0 13.5 3.5 L5.5 3.5 \
             A2 2 0 0 0 3.5 5.5 L3.5 13.5 A2 2 0 0 0 5.5 15.5 L8.5 15.5",
            false,
        ),
    ],
};

/// Trash can with lid and vertical slats.
pub const TRASH: IconSpec = IconSpec {
    id: IconId::Trash,
    slug: "trash",
    category: IconCategory::Actions,
    group: IconGroup::DeleteClear,
    aria_hint: "Delete",
    default_size: IconSize::Sm,
    primitives: &[
        line(3.5, 6.5, 20.5, 6.5),
        path(
            "M8.5 6.5 L8.5 4.5 A1.5 1.5 0 0 1 10 3 L14 3 A1.5 1.5 0 0 1 15.5 4.5 L15.5 6.5",
            false,
        ),
        path(
            "M18.5 6.5 L17.6 19 A2 2 0 0 1 15.6 21 L8.4 21 A2 2 0 0 1 6.4 19 L5.5 6.5",
            false,
        ),
        line(10.0, 11.0, 10.0, 16.5),
        line(14.0, 11.0, 14.0, 16.5),
    ],
};

/// Floppy disk outline representing Save.
pub const SAVE: IconSpec = IconSpec {
    id: IconId::Save,
    slug: "save",
    category: IconCategory::Actions,
    group: IconGroup::SaveExportImport,
    aria_hint: "Save",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M5 3.5 L16.5 3.5 L20.5 7.5 L20.5 18.5 A2 2 0 0 1 18.5 20.5 \
             L5.5 20.5 A2 2 0 0 1 3.5 18.5 L3.5 5.5 A2 2 0 0 1 5.5 3.5 Z",
            false,
        ),
        rect(7.5, 13.0, 9.0, 7.5, 0.0, false),
        path("M7.5 3.5 L7.5 8 L15 8 L15 3.5", false),
    ],
};

/// Open folder outline.
pub const FOLDER_OPEN: IconSpec = IconSpec {
    id: IconId::FolderOpen,
    slug: "folder-open",
    category: IconCategory::Actions,
    group: IconGroup::SaveExportImport,
    aria_hint: "Open folder",
    default_size: IconSize::Sm,
    primitives: &[path(
        "M3 18.5 L3 6.5 A2 2 0 0 1 5 4.5 L9.5 4.5 L11.5 7 L19 7 \
         A2 2 0 0 1 21 9 L21 10 L5.8 10 L3 18.5 Z M3 18.5 L18.2 18.5 \
         A2 2 0 0 0 20.1 17 L21.5 11.5 A1.2 1.2 0 0 0 20.3 10",
        false,
    )],
};

/// Tray with downward arrow representing Export/Download.
pub const DOWNLOAD: IconSpec = IconSpec {
    id: IconId::Download,
    slug: "download",
    category: IconCategory::Actions,
    group: IconGroup::SaveExportImport,
    aria_hint: "Export",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M20.5 15 L20.5 18.5 A2 2 0 0 1 18.5 20.5 L5.5 20.5 A2 2 0 0 1 3.5 18.5 L3.5 15",
            false,
        ),
        polyline("7.5 10.5 12 15 16.5 10.5", false),
        line(12.0, 15.0, 12.0, 3.5),
    ],
};

/// Tray with upward arrow representing Import/Upload.
pub const UPLOAD: IconSpec = IconSpec {
    id: IconId::Upload,
    slug: "upload",
    category: IconCategory::Actions,
    group: IconGroup::SaveExportImport,
    aria_hint: "Import",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M20.5 15 L20.5 18.5 A2 2 0 0 1 18.5 20.5 L5.5 20.5 A2 2 0 0 1 3.5 18.5 L3.5 15",
            false,
        ),
        polyline("7.5 8 12 3.5 16.5 8", false),
        line(12.0, 3.5, 12.0, 15.0),
    ],
};

/// Open 270-degree arc spinner glyph.
pub const LOADER: IconSpec = IconSpec {
    id: IconId::Loader,
    slug: "loader",
    category: IconCategory::Actions,
    group: IconGroup::LoadingSpinner,
    aria_hint: "Loading",
    default_size: IconSize::Sm,
    primitives: &[path("M20.5 12 A8.5 8.5 0 1 1 12 3.5", false)],
};

/// User silhouette with plus mark representing adding/inviting a participant.
pub const USER_PLUS: IconSpec = IconSpec {
    id: IconId::UserPlus,
    slug: "user-plus",
    category: IconCategory::Actions,
    group: IconGroup::AddPinCreate,
    aria_hint: "Add participant",
    default_size: IconSize::Sm,
    primitives: &[
        circle(9.0, 7.5, 3.5, false),
        path(
            "M3 20 L3 18 A4 4 0 0 1 7 14 L11 14 A4 4 0 0 1 15 18 L15 20",
            false,
        ),
        line(18.5, 8.0, 18.5, 14.0),
        line(15.5, 11.0, 21.5, 11.0),
    ],
};

/// Diagonal paperclip representing file attachments.
pub const PAPERCLIP: IconSpec = IconSpec {
    id: IconId::Paperclip,
    slug: "paperclip",
    category: IconCategory::Actions,
    group: IconGroup::SaveExportImport,
    aria_hint: "Attach file",
    default_size: IconSize::Sm,
    primitives: &[path(
        "M20.5 11.2 L11.4 20.3 A5.5 5.5 0 0 1 3.6 12.5 L12.7 3.4 \
         A3.7 3.7 0 0 1 17.9 8.6 L8.8 17.7 A1.8 1.8 0 0 1 6.3 15.2 L14.5 7",
        false,
    )],
};

/// Generic folded-corner document representing a file attachment.
pub const FILE: IconSpec = IconSpec {
    id: IconId::File,
    slug: "file",
    category: IconCategory::Actions,
    group: IconGroup::SaveExportImport,
    aria_hint: "File",
    default_size: IconSize::Sm,
    primitives: &[
        path(
            "M14 3 L6 3 A2 2 0 0 0 4 5 L4 19 A2 2 0 0 0 6 21 L18 21 A2 2 0 0 0 20 19 L20 9 Z",
            false,
        ),
        polyline("14 3 14 9 20 9", false),
    ],
};
