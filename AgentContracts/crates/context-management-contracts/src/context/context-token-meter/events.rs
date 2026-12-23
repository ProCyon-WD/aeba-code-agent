//! token 估算的 waterfall 载荷与决策。

use crate::DecisionAction;
use crate::SessionId;
use crate::session::Message;

/// `pre/context-usage` 的载荷，在 token 估算链开始前通过 `waterfall` 发布。
#[derive(Clone, Debug)]
pub struct PreUsagePayload {
    pub session_id: SessionId,
    pub messages: Vec<Message>,
    pub input_only: bool,
}

/// Abort 返回零 token，Final 使用此处的计量结果。
#[derive(Clone, Debug)]
pub struct PreUsageDecision {
    pub action: DecisionAction,
    pub total_tokens: u64,
    pub method: String,
}

/// `post/context-usage` 的载荷，在 token 估算链完成后通过 `waterfall` 发布。
#[derive(Clone, Debug)]
pub struct PostUsagePayload {
    pub session_id: SessionId,
    pub messages: Vec<Message>,
    pub input_only: bool,
    pub total_tokens: u64,
    pub method: String,
}

/// 此阶段接受 Final，用此处的计量结果覆盖估算结果。
#[derive(Clone, Debug)]
pub struct PostUsageDecision {
    pub action: DecisionAction,
    pub total_tokens: u64,
    pub method: String,
}

pub type OnPreUsage = fn(PreUsagePayload) -> PreUsageDecision;
pub type OnPostUsage = fn(PostUsagePayload) -> PostUsageDecision;
