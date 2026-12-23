//! context 请求组装的 hook 载荷与决策。
//!
//! `pre/context` 在装配之前发布：载荷是本次装配的输入，订阅方可改写输入，也可用
//! [`PreContextDecision::Return`] 直接返回上下文。`post/context` 在装配完成后发布：返回
//! `Final` 时以其覆盖项为最终结果并停止轮询，`Abort` 被忽略。无订阅方返回时执行默认流程。

use super::RequestContext;
use crate::SessionId;
use crate::context::QuerySource;
use crate::session::{Message, MessageRevision};
use crate::{DecisionAction, session::AttachmentMessage};
use core_contracts::ModelRef;
use model_access_contracts::inference::{AdapterMessage, SystemBlock, ToolSchema};

/// `pre/context` 的载荷，在组装请求前按查询语义发布。
#[derive(Clone, Debug)]
pub struct PreContextPayload {
    pub session_id: SessionId,
    /// 本次请求的目标修订；只读，订阅方改写不影响结果。
    pub revision: Option<MessageRevision>,
    pub model: ModelRef,
    pub query_source: QuerySource,
    /// 装配前读取的原始会话消息，订阅方可据此改写本次请求。
    pub messages: Vec<Message>,
    /// 当前请求的工具清单。
    pub tools: Vec<ToolSchema>,
}

/// 对系统提示词段落按顺序执行的修改。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SystemMessageEdit {
    Append(Vec<SystemBlock>),
    Override(Vec<SystemBlock>),
}

/// `pre/context` 的决策：继续用输入装配，或直接返回上下文。
#[derive(Clone)]
pub enum PreContextDecision {
    /// 用该载荷继续装配；载荷可能已被 mapper 改写。
    Continue(PreContextPayload),
    /// 直接返回该上下文：跳过装配、请求级覆盖项与 `post/context`。
    Return(RequestContext),
}

/// `post/context` 的载荷，在请求组装完成后按查询语义发布。
#[derive(Clone, Debug)]
pub struct PostContextPayload {
    pub session_id: SessionId,
    pub messages: Vec<AdapterMessage>,
    pub model: ModelRef,
    pub query_source: QuerySource,
    pub context: RequestContext,
}

/// 此阶段接受 Final，用覆盖项更新组装后的请求上下文。
#[derive(Clone)]
pub struct PostContextDecision {
    pub action: DecisionAction,
    pub system_message_edits: Vec<SystemMessageEdit>,
    /// 追加到本次请求的附件消息，由订阅方自己构造；它们只进入本次请求，不写入会话。
    pub additional_attachments: Vec<AttachmentMessage>,
    pub tools_override: Option<Vec<ToolSchema>>,
}

pub type OnPreContext = fn(PreContextPayload) -> PreContextDecision;
pub type OnPostContext = fn(PostContextPayload) -> PostContextDecision;
