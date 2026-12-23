//! context-attachments 的数据结构。

use crate::SessionId;
use crate::session::Message;
use core_contracts::ModelRef;
use serde::{Deserialize, Serialize};

/// 用于从附件服务注销静态附件段。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttachmentSectionHandle {
    pub id: u64,
}

/// 内置的提供方类型，作为附件的 `subtype`；其他提供方自行约定自己的 `subtype`。
pub mod attachment_subtype {
    /// 运行中插队（steer）的用户输入。
    pub const STEER: &str = "steer";
    /// 日期变化的自留项。
    pub const DATE_CHANGE: &str = "date_change";
    /// 最近一次响应的输出侧 token 用量（自留项）。
    pub const OUTPUT_TOKEN_USAGE: &str = "output_token_usage";
    /// 当前上下文用量的自留项。
    pub const TOKEN_USAGE: &str = "token_usage";
    /// 团队上下文。
    pub const TEAM_CONTEXT: &str = "team_context";
    /// 团队邮箱里发给当前会话的未读消息。
    pub const TEAMMATE_MAILBOX: &str = "teammate_mailbox";
    /// 当前会话的存活巡检结果。
    pub const TEAMMATE_HEARTBEAT_STATUS: &str = "teammate_heartbeat_status";
    /// 技能清单。
    pub const SKILL_LISTING: &str = "skill_listing";
}

/// 一次附件收集的类型。
#[deprecated(note = "改用 `AttachmentCollectPhase`：收集时机由 `phase` 区分")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectType {
    SessionCreate,
    SessionRestore,
    TurnStart,
    TurnEnd,
}

/// 每次收集静态附件时提供给附件生成函数的会话、模型与请求窗口快照。
///
/// `collect_type` 为兼容旧调用方暂时保留并标记 `deprecated`：静态段提供方需要区分主/子线程
/// 语义时，应改从 [`crate::context::context_attachments::AttachmentCollectPayload::query_source`]
/// 获取，该字段在下一轮契约清理中移除。
#[derive(Clone, Debug)]
pub struct AttachmentContext {
    pub session_id: SessionId,
    #[deprecated(note = "改用 `AttachmentCollectPayload::query_source`")]
    pub collect_type: CollectType,
    pub messages: Vec<Message>,
    pub context_window: u64,
    pub model: ModelRef,
}
