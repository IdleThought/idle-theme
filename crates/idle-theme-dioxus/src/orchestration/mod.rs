//! Autonomous orchestration and multi-agent conversation primitives for `idle-theme-dioxus`.

pub mod activity;
pub mod activity_tools;
pub mod auto_scroll;
pub mod bar;
pub mod composer;
pub mod dual_workspace;
pub mod media;
pub mod message;
pub mod notice;
pub mod pipeline;
pub mod repo_nav;
pub mod repos;
pub mod target_bar;
pub mod timeline;

pub use activity::{
    ItAgentActivityStream, ItPlanChecklist, ItPlanStep, ItPlanStepStatus, ItThinkingBlock,
};
pub use activity_tools::{
    ItFileDiffStat, ItLiveHeartbeatStrip, ItToolActivityRow, ItToolKind, ItToolStatus,
    format_duration_compact,
};
pub use auto_scroll::{
    DEFAULT_STICKY_THRESHOLD_PX, ItAutoScrollPane, is_near_scroll_bottom, next_scroll_paused_state,
};
pub use bar::{ItAgentRole, ItTurnPhaseState, ItTurnStatusBar};
pub use composer::{ItComposerAttachment, ItComposerSubmitMode, ItPromptComposer};
pub use dual_workspace::{
    ItAgentPaneHeader, ItAgentPaneStatus, ItDualAgentWorkspace, ItPaneAccent, ItWorkspaceActivePane,
};
pub use media::{ItClipUploadState, ItVideoClipPreview};
pub use message::{ItAgentMessage, ItMessageAttachment, ItMessageStatus, ItRoutingBadge};
pub use notice::{ItBlockingDetailItem, ItBlockingNotice, ItBlockingSeverity};
pub use pipeline::{
    ItPhasePipeline, ItPhaseStep, ItPhaseStepStatus, ItPipelineOrientation,
    next_enabled_phase_step_id,
};
pub use repo_nav::{ItRepoMetaPill, ItRepoNavItem, LONG_REPO_NAME_THRESHOLD};
pub use repos::{ItPinnedRepoItem, ItRepoHealthTone, ItRepoPinSidebar};
pub use target_bar::{ItComposerTargetBar, ItComposerTargetOption, next_enabled_target_id};
pub use timeline::{ItConversationTimeline, ItTimelineJumpMode};
