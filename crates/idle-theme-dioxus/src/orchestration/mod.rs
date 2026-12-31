//! Autonomous orchestration and multi-agent conversation primitives for `idle-theme-dioxus`.

pub mod activity;
pub mod activity_tools;
pub mod attachments;
pub mod auto_scroll;
mod auto_scroll_runtime;
pub mod bar;
pub mod composer;
pub mod dual_workspace;
pub mod expandable_preview;
pub mod markdown;
mod markdown_inline;
pub mod markdown_parse;
pub mod media;
pub mod message;
pub mod notice;
pub mod pipeline;
pub mod receipt;
pub mod repo_nav;
pub mod repos;
pub mod target_bar;
pub mod timeline;
pub mod tool_group;

pub use activity::{
    ItAgentActivityStream, ItPlanChecklist, ItPlanStep, ItPlanStepStatus, ItThinkingBlock,
};
pub use activity_tools::{
    ItFileDiffStat, ItLiveHeartbeatStrip, ItToolActivityRow, ItToolKind, ItToolStatus,
    format_duration_compact,
};
pub use attachments::{
    ItAttachmentChip, ItAttachmentDropZone, ItAttachmentKind, is_safe_thumbnail_src,
};
pub use auto_scroll::{
    AUTO_SCROLL_RUNTIME_JS, DEFAULT_REATTACH_THRESHOLD_PX, DEFAULT_STICKY_THRESHOLD_PX,
    ItAutoScrollPane, effective_reattach_threshold_px, is_near_scroll_bottom,
    next_scroll_paused_state, scroll_pane_overflows, should_show_jump_to_latest,
};
pub use bar::{ItAgentRole, ItTurnPhaseState, ItTurnStatusBar};
pub use composer::{ItComposerAttachment, ItComposerSubmitMode, ItPromptComposer};
pub use dual_workspace::{
    ItAgentPaneHeader, ItAgentPaneStatus, ItDualAgentWorkspace, ItPaneAccent, ItWorkspaceActivePane,
};
pub use expandable_preview::{ItExpandablePreview, preview_content_overflows};
pub use markdown::ItMarkdownView;
pub use markdown_parse::{
    MdBlock, MdInline, MdTableAlign, parse_markdown, parse_markdown_inlines, sanitize_markdown_href,
};
pub use media::{ItClipUploadState, ItVideoClipPreview};
pub use message::{ItAgentMessage, ItMessageAttachment, ItMessageStatus, ItRoutingBadge};
pub use notice::{ItBlockingDetailItem, ItBlockingNotice, ItBlockingSeverity};
pub use pipeline::{
    ItPhasePipeline, ItPhaseStep, ItPhaseStepStatus, ItPipelineOrientation,
    next_enabled_phase_step_id,
};
pub use receipt::ItDeliveryReceipt;
pub use repo_nav::{ItRepoMetaPill, ItRepoNavItem, LONG_REPO_NAME_THRESHOLD};
pub use repos::{ItPinnedRepoItem, ItRepoHealthTone, ItRepoPinSidebar};
pub use target_bar::{ItComposerTargetBar, ItComposerTargetOption, next_enabled_target_id};
pub use timeline::{ItConversationTimeline, ItTimelineJumpMode};
pub use tool_group::ItToolActivityGroup;
