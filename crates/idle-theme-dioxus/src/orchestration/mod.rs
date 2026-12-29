//! Autonomous orchestration and multi-agent conversation primitives for `idle-theme-dioxus`.

pub mod bar;
pub mod composer;
pub mod media;
pub mod message;
pub mod notice;
pub mod pipeline;
pub mod repos;
pub mod timeline;

pub use bar::{ItAgentRole, ItTurnPhaseState, ItTurnStatusBar};
pub use composer::{ItComposerAttachment, ItComposerSubmitMode, ItPromptComposer};
pub use media::{ItClipUploadState, ItVideoClipPreview};
pub use message::{ItAgentMessage, ItMessageAttachment, ItMessageStatus, ItRoutingBadge};
pub use notice::{ItBlockingDetailItem, ItBlockingNotice, ItBlockingSeverity};
pub use pipeline::{
    ItPhasePipeline, ItPhaseStep, ItPhaseStepStatus, ItPipelineOrientation,
    next_enabled_phase_step_id,
};
pub use repos::{ItPinnedRepoItem, ItRepoHealthTone, ItRepoPinSidebar};
pub use timeline::{ItConversationTimeline, ItTimelineJumpMode};
