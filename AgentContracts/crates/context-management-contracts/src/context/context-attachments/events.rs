//! context-attachments 的事件契约。
//!
//! 附件收集统一使用一个累加式 Cordis waterfall 事件：`AttachmentCollectPayload.attachments`
//! 是累加器，订阅方以 Mapper 形式追加自己的附件并返回更新后的载荷；终端返回最终累加列表。
//! 发生时机由 `phase` 区分，主/子线程等语义由订阅方按 `query_source` 自行判断。
//!
//! 旧的 `AttachmentsCollectPayload` / `AttachmentCollectScope` 与两个会话通知载荷暂时保留并标记
//! `deprecated`，只为让尚未迁移的调用方继续编译；新代码一律使用下面的新载荷。

use super::types::CollectType;
use crate::SessionId;
use crate::context::QuerySource;
use crate::session::{AttachmentMessage, Message};
use core_contracts::{CallContext, CancellationToken, ModelRef, TurnId};
use std::{any::Any, sync::Arc};

/// 本轮用户输入及其结构化片段；定义归 agent-runtime，这里重新导出供订阅方使用。
pub use agent_runtime_contracts::runtime::Prompt;

/// 一次附件收集发生的时机；变体只携带该时机真正可用的数据。
#[derive(Clone, Debug)]
pub enum AttachmentCollectPhase {
    /// agentloop 启动前：本轮用户输入已提交、上下文尚未组装。
    UserPromptSubmit { prompt: Prompt },
    /// 轮次开始。
    TurnStart { turn_id: TurnId },
    /// 轮次结束。
    TurnEnd { turn_id: TurnId },
    /// 上下文组装：context 主动调用，紧接静态附件段求值之前。
    ContextAssembly {
        context_window: u64,
        max_input: u64,
        max_output: u64,
    },
}

/// 附件收集事件的载荷：公共收集请求信息 + `phase` + 附件消息累加器。
///
/// 订阅方不得替换已有累加结果，只能把自己的附件消息追加进去后返回载荷；
/// 追加的附件消息由订阅方自己构造，收集到的附件消息由调用方原样写入会话。
#[derive(Clone)]
pub struct AttachmentCollectPayload {
    pub session_id: SessionId,
    /// 请求来源（main / subagent / compact…）；语义由订阅方自行判断。
    pub query_source: QuerySource,
    pub model: ModelRef,
    pub messages: Vec<Message>,
    /// 本次收集所属的取消信号；已取消时编排层不发起收集。
    pub cancellation: CancellationToken,
    pub phase: AttachmentCollectPhase,
    /// 累加器：订阅方追加附件后原样返回。
    pub attachments: Vec<AttachmentMessage>,
}

/// 一次收集的触发请求：执行侧在生命周期节点上发出，交给上下文侧发起收集。
///
/// 触发与收集分成两个事件，是为了让执行侧的载荷保持稳定：这里只携带发起收集所需的最小信息，
/// 消息、工具与累加器由上下文侧在收到触发后自行准备。
#[derive(Clone, Debug)]
pub struct AttachmentCollectRequest {
    pub session_id: SessionId,
    pub query_source: QuerySource,
    pub model: ModelRef,
    /// 本次 Run 的取消信号；已取消时上下文侧不发起收集。
    pub cancellation: CancellationToken,
    pub phase: AttachmentCollectPhase,
}

/// 一次附件收集所属的阶段。
#[deprecated(note = "改用 `AttachmentCollectPhase`：收集时机由 `phase` 区分")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttachmentCollectScope {
    /// 阶段一：用户输入提到的文件与代理。
    UserInput,
    /// 阶段二：所有线程可用的附件。
    AllThread,
    /// 阶段二：仅主线程可用的附件（IDE、诊断、任务等）。
    MainThread,
}

/// 附件收集事件的载荷：收集请求信息 + 附件消息累加器。
///
/// 订阅方不得替换已有累加结果，只能把自己的附件消息追加进去后返回载荷。
#[deprecated(note = "改用 `AttachmentCollectPayload`：时机用 `phase`、来源用 `query_source`")]
#[derive(Clone)]
pub struct AttachmentsCollectPayload {
    pub session_id: SessionId,
    pub scope: AttachmentCollectScope,
    pub collect_type: CollectType,
    pub messages: Vec<Message>,
    /// 用户输入阶段携带请求来源；会话创建/恢复阶段为空。
    pub query_source: Option<QuerySource>,
    /// 主线程阶段携带工具调用上下文；其他阶段为空。
    pub tool_use_context: Option<CallContext>,
    /// 用户输入阶段的输入文本。
    pub input: Option<String>,
    pub ide_selection: Option<Arc<dyn Any + Send + Sync>>,
    /// 累加器：订阅方追加附件后原样返回。
    pub attachments: Vec<AttachmentMessage>,
}

/// 会话创建通知进入附件收集时的载荷，collect_type 为 SessionCreate。
#[deprecated(note = "会话创建不再单独收集附件；请改用 `AttachmentCollectRequest`")]
#[derive(Clone, Debug)]
pub struct SessionCreateEvent {
    pub session_id: SessionId,
    pub messages: Vec<Message>,
    pub collect_type: CollectType,
}

/// 会话恢复通知进入附件收集时的载荷，collect_type 为 SessionRestore。
#[deprecated(note = "会话恢复不再单独收集附件；请改用 `AttachmentCollectRequest`")]
#[derive(Clone, Debug)]
pub struct SessionRestoreEvent {
    pub session_id: SessionId,
    pub messages: Vec<Message>,
    pub collect_type: CollectType,
}
