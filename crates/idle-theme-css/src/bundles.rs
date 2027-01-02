//! Zero-bundler static CSS module constants and bundle concatenations.

/// Base `:root, .it-preview-scope` structural tokens and defaults.
pub const TOKENS_BASE_CSS: &str = include_str!("../styles/tokens.css");
/// `[data-it-*]` attribute modifiers (corners, glow, glass, density, reduced modes).
pub const MODIFIERS_CSS: &str = include_str!("../styles/modifiers.css");
/// Combined structural `--it-*` tokens and `data-it-*` modifiers.
pub const TOKENS_CSS: &str = concat!(
    include_str!("../styles/tokens.css"),
    include_str!("../styles/modifiers.css")
);
/// Opt-in Phase 4 Stage A legacy alias bridge (strictly excludes `--status-cliff`).
pub const LEGACY_ALIAS_CSS: &str = include_str!("../styles/legacy_aliases.css");
/// Base utilities, Plane 0 ambient glow, scrollbars, focus ring, and `.it-icon`.
pub const BASE_CSS: &str = include_str!("../styles/base.css");
/// App shell components (`ItTopBar`, `ItSidebar`, `ItStatusFooter`, etc.).
pub const SHELL_CSS: &str = include_str!("../styles/shell.css");
/// Container components (`ItCard`, `ItKpiTile`, `ItDisclosure`, `ItTabBar`).
pub const CONTAINERS_CSS: &str = include_str!("../styles/containers.css");
/// Button, icon-button, segmented, switch, checkbox, and radio-card styles.
pub const CONTROLS_BUTTONS_CSS: &str = include_str!("../styles/controls_buttons.css");
/// Input, textarea, select, slider, and color-picker styles.
pub const CONTROLS_INPUTS_CSS: &str = include_str!("../styles/controls_inputs.css");
/// Masked secret/webhook/token input (`ItSecretInput`) styles.
pub const SECRET_INPUT_CSS: &str = include_str!("../styles/secret_input.css");
/// High-stakes slide-to-confirm track, fill, thumb, and keyboard-assist styles.
pub const SLIDE_CONFIRM_CSS: &str = include_str!("../styles/slide_confirm.css");
/// Combined controls stylesheet.
pub const CONTROLS_CSS: &str = concat!(
    include_str!("../styles/controls_buttons.css"),
    include_str!("../styles/controls_inputs.css"),
    include_str!("../styles/secret_input.css"),
    include_str!("../styles/slide_confirm.css")
);
/// Data and media components (`ItDataTable`, `ItBadge`, `.it-dot`, etc.).
pub const DATA_CSS: &str = include_str!("../styles/data.css");
/// Feedback and overlay components (`ItModal`, `ItDrawer`, `ItInfoTip`, etc.).
pub const OVERLAYS_CSS: &str = include_str!("../styles/overlays.css");
/// Additive Wave 2A overlay styles (`ItInfoTip` v2 heading, trigger, and body slots).
pub const OVERLAYS_EXT_CSS: &str = include_str!("../styles/overlays_ext.css");
/// Unified `ItAppearanceSettingsPanel` layout and `.it-preview-scope` styles.
pub const SETTINGS_PANEL_CSS: &str = concat!(
    "@layer idle-theme {\n",
    include_str!("../styles/settings.css"),
    "\n}\n",
);
/// Lightweight floating toast stylesheet (standalone for `idle-sync` `toast.html`).
pub const TOAST_CSS: &str = include_str!("../styles/toast.css");
/// Additive Wave 3 primitive styles (`ItAppShell`, `ItPanel`, `ItList`, `ItTooltip`, etc.).
pub const PRIMITIVES_EXT_CSS: &str = include_str!("../styles/primitives_ext.css");
/// Wave 2A composable tile, `ItCard` v2, and `ItKpiTile` v2 styles.
pub const TILES_CSS: &str = include_str!("../styles/tiles.css");
/// Wave 2A form layout (`ItField`, `ItSettingRow`, `ItFormGrid`) and compact control styles.
pub const FORMS_CSS: &str = include_str!("../styles/forms.css");
/// Wave 2B flexible enterprise shell slots, topbar layouts, sidebar header, and nav tooltips.
pub const SHELL_EXT_CSS: &str = include_str!("../styles/shell_ext.css");
/// Wave 2B page headers (`ItPageHeader`) and filter/action toolbars (`ItToolbar`).
pub const HEADERS_CSS: &str = include_str!("../styles/headers.css");
/// Wave 2B modal v2 header slots, `ItConfirmModal`, and `ItInlineConfirm` styles.
pub const DIALOGS_CSS: &str = include_str!("../styles/dialogs.css");
/// Wave 2C composable table modifiers, sort header icons, and empty-row styles.
pub const TABLES_CSS: &str = include_str!("../styles/tables.css");
/// Wave 2C chart chrome, composable legend, Y-axis column, and SVG utility styles.
pub const CHARTS_CSS: &str = include_str!("../styles/charts.css");
/// Audio/signal meter, slider detent, avatar, chip, signal ring, and hotkey input styles.
pub const SIGNAL_CSS: &str = include_str!("../styles/signal.css");
/// Right-click context menu Plane 2 overlay and interactive menu row styles.
pub const CONTEXT_MENU_CSS: &str = include_str!("../styles/context_menu.css");
/// Orchestration primitives (`ItTurnStatusBar`, `ItPhasePipeline`, `ItBlockingNotice`, etc.).
pub const ORCHESTRATION_CSS: &str = include_str!("../styles/orchestration.css");
/// Conversation primitives (`ItConversationTimeline`, `ItAgentMessage`, `ItPromptComposer`).
pub const CONVERSATION_CSS: &str = include_str!("../styles/conversation.css");
/// Workspace primitives (`ItRepoNavItem`, `ItDualAgentWorkspace`, `ItComposerTargetBar`, `ItAutoScrollPane`).
pub const WORKSPACE_CSS: &str = include_str!("../styles/workspace.css");
/// Live agent activity primitives (`ItAgentActivityStream`, `ItThinkingBlock`, `ItPlanChecklist`, `ItToolActivityRow`, `ItLiveHeartbeatStrip`).
pub const AGENT_ACTIVITY_CSS: &str = include_str!("../styles/agent_activity.css");
/// Collapsible grouped tool activity accordion (`ItToolActivityGroup`).
pub const TOOL_GROUP_CSS: &str = include_str!("../styles/tool_group.css");
/// XSS-safe Markdown renderer (`ItMarkdownView`) and max-height expandable preview (`ItExpandablePreview`).
pub const MARKDOWN_CSS: &str = include_str!("../styles/markdown.css");
/// Composer attachment dropzone (`ItAttachmentDropZone`) and staged chip strip (`ItAttachmentChip`).
pub const ATTACHMENTS_CSS: &str = include_str!("../styles/attachments.css");
/// Compact status and readiness checklist row (`ItStatusRow`).
pub const STATUS_ROW_CSS: &str = include_str!("../styles/status_row.css");
/// Cross-component WebView2 polish: padding-box clip, optical centering, concentric radii, squircles.
pub const POLISH_CSS: &str = include_str!("../styles/polish.css");

/// Combined component stylesheet across all catalog categories plus toast styles.
pub const COMPONENTS_CSS: &str = concat!(
    "@layer idle-theme {\n",
    include_str!("../styles/base.css"),
    include_str!("../styles/shell.css"),
    include_str!("../styles/shell_ext.css"),
    include_str!("../styles/headers.css"),
    include_str!("../styles/containers.css"),
    include_str!("../styles/controls_buttons.css"),
    include_str!("../styles/controls_inputs.css"),
    include_str!("../styles/secret_input.css"),
    include_str!("../styles/slide_confirm.css"),
    include_str!("../styles/signal.css"),
    include_str!("../styles/data.css"),
    include_str!("../styles/tables.css"),
    include_str!("../styles/charts.css"),
    include_str!("../styles/overlays.css"),
    include_str!("../styles/overlays_ext.css"),
    include_str!("../styles/context_menu.css"),
    include_str!("../styles/dialogs.css"),
    include_str!("../styles/toast.css"),
    include_str!("../styles/primitives_ext.css"),
    include_str!("../styles/tiles.css"),
    include_str!("../styles/forms.css"),
    include_str!("../styles/orchestration.css"),
    include_str!("../styles/conversation.css"),
    include_str!("../styles/workspace.css"),
    include_str!("../styles/agent_activity.css"),
    include_str!("../styles/tool_group.css"),
    include_str!("../styles/markdown.css"),
    include_str!("../styles/attachments.css"),
    include_str!("../styles/status_row.css"),
    include_str!("../styles/polish.css"),
    "\n}\n",
);

/// Full static bundle (`TOKENS_CSS` + `COMPONENTS_CSS` + `SETTINGS_PANEL_CSS`).
pub const BASE_BUNDLE_CSS: &str = concat!(
    include_str!("../styles/tokens.css"),
    include_str!("../styles/modifiers.css"),
    "@layer idle-theme {\n",
    include_str!("../styles/base.css"),
    include_str!("../styles/shell.css"),
    include_str!("../styles/shell_ext.css"),
    include_str!("../styles/headers.css"),
    include_str!("../styles/containers.css"),
    include_str!("../styles/controls_buttons.css"),
    include_str!("../styles/controls_inputs.css"),
    include_str!("../styles/secret_input.css"),
    include_str!("../styles/slide_confirm.css"),
    include_str!("../styles/signal.css"),
    include_str!("../styles/data.css"),
    include_str!("../styles/tables.css"),
    include_str!("../styles/charts.css"),
    include_str!("../styles/overlays.css"),
    include_str!("../styles/overlays_ext.css"),
    include_str!("../styles/context_menu.css"),
    include_str!("../styles/dialogs.css"),
    include_str!("../styles/toast.css"),
    include_str!("../styles/primitives_ext.css"),
    include_str!("../styles/tiles.css"),
    include_str!("../styles/forms.css"),
    include_str!("../styles/orchestration.css"),
    include_str!("../styles/conversation.css"),
    include_str!("../styles/workspace.css"),
    include_str!("../styles/agent_activity.css"),
    include_str!("../styles/tool_group.css"),
    include_str!("../styles/markdown.css"),
    include_str!("../styles/attachments.css"),
    include_str!("../styles/status_row.css"),
    include_str!("../styles/settings.css"),
    include_str!("../styles/polish.css"),
    "\n}\n",
);

/// Lightweight bundle for floating toast windows (`idle-sync` `toast.html`).
pub const TOAST_BUNDLE_CSS: &str = concat!(
    include_str!("../styles/tokens.css"),
    include_str!("../styles/modifiers.css"),
    "@layer idle-theme {\n",
    include_str!("../styles/base.css"),
    include_str!("../styles/controls_buttons.css"),
    include_str!("../styles/controls_inputs.css"),
    include_str!("../styles/toast.css"),
    include_str!("../styles/polish.css"),
    "\n}\n",
);

/// Named list of all 34 static CSS module files for hygiene and lint checks.
pub const STATIC_STYLESHEETS: &[(&str, &str)] = &[
    ("tokens.css", TOKENS_BASE_CSS),
    ("modifiers.css", MODIFIERS_CSS),
    ("legacy_aliases.css", LEGACY_ALIAS_CSS),
    ("base.css", BASE_CSS),
    ("shell.css", SHELL_CSS),
    ("shell_ext.css", SHELL_EXT_CSS),
    ("headers.css", HEADERS_CSS),
    ("containers.css", CONTAINERS_CSS),
    ("controls_buttons.css", CONTROLS_BUTTONS_CSS),
    ("controls_inputs.css", CONTROLS_INPUTS_CSS),
    ("secret_input.css", SECRET_INPUT_CSS),
    ("slide_confirm.css", SLIDE_CONFIRM_CSS),
    ("signal.css", SIGNAL_CSS),
    ("data.css", DATA_CSS),
    ("tables.css", TABLES_CSS),
    ("charts.css", CHARTS_CSS),
    ("overlays.css", OVERLAYS_CSS),
    ("overlays_ext.css", OVERLAYS_EXT_CSS),
    ("context_menu.css", CONTEXT_MENU_CSS),
    ("dialogs.css", DIALOGS_CSS),
    ("settings.css", include_str!("../styles/settings.css")),
    ("toast.css", TOAST_CSS),
    ("primitives_ext.css", PRIMITIVES_EXT_CSS),
    ("tiles.css", TILES_CSS),
    ("forms.css", FORMS_CSS),
    ("orchestration.css", ORCHESTRATION_CSS),
    ("conversation.css", CONVERSATION_CSS),
    ("workspace.css", WORKSPACE_CSS),
    ("agent_activity.css", AGENT_ACTIVITY_CSS),
    ("tool_group.css", TOOL_GROUP_CSS),
    ("markdown.css", MARKDOWN_CSS),
    ("attachments.css", ATTACHMENTS_CSS),
    ("status_row.css", STATUS_ROW_CSS),
    ("polish.css", POLISH_CSS),
];
