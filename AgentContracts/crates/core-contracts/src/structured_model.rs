//! Provider-facing model requests and streamed replies.

use crate::{
    CacheTtl, CancellationToken, ErrorCategory, LegacyModelEventSink, MediaType, ModelFailure,
    ModelFailureDetail, ModelUsage, PublicModelError,
};
use futures_core::Stream;
use serde_json::Value;
use std::{fmt, num::NonZeroU32, pin::Pin, sync::Arc, time::Instant};

pub const INVALID_PREPARED_CALL: &str = "INVALID_PREPARED_CALL";

/// 准备句柄的两个调用入口共用的请求载荷。
///
/// 调用方在准备阶段提供生成控制项。集合无条目时可传空集合，无需元数据时可使用
/// [`CallMetadata`] 的默认值。
#[derive(Clone)]
pub struct AdapterCall {
    /// 按顺序提供给模型的会话消息。
    pub messages: Vec<AdapterMessage>,
    /// 本次请求的有序系统提示块。
    pub system: Vec<SystemBlock>,
    /// 在路由支持调用方自定义工具时，提供给模型的工具定义。
    pub tools: Vec<ToolSchema>,
    /// 宿主元数据，可包含追踪信息和已知的可信 token 数。
    pub metadata: CallMetadata,
    /// 调用用途，供宿主选择调用策略。
    pub purpose: CallPurpose,
    /// 本次调用的可选尝试次数和截止时间限制。
    pub budget: Option<CallBudget>,
    /// 所属任务的可选预算，视运行时支持情况而定。
    pub task_budget: Option<TaskBudget>,
    /// 控制本次分发的必填取消令牌。
    pub signal: CancellationToken,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// 调用方可为一次逻辑调用提供的预算限制。
pub struct CallBudget {
    /// 尝试次数上限，含首次尝试。
    pub max_attempts: NonZeroU32,
    /// 基于宿主单调时钟的绝对截止时间。
    pub deadline: Instant,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// 所属任务的预算信息，视运行时支持情况而定。
pub struct TaskBudget {
    /// 任务总预算。
    pub total: u64,
    /// 已知时提供的任务剩余预算。
    pub remaining: Option<u64>,
}

#[derive(Clone, Default)]
#[non_exhaustive]
/// 供宿主或使用这些字段的协议投影读取的可选元数据。
pub struct CallMetadata {
    /// 请求来源。
    pub query_source: Option<String>,
    /// 用于关联追踪记录的标识。
    pub trace_id: Option<String>,
    /// 发起请求的 Agent 标识。
    pub agent_id: Option<String>,
    /// 发起请求的会话标识；调用方没有绑定会话时为空。
    ///
    /// 模型的请求级 hook 载荷默认不带会话归属，订阅方据此把请求归到具体会话。
    pub session_id: Option<String>,
    /// 发起请求的 Agent 类型。
    pub agent_type: Option<String>,
    /// 接收从模型输出投影出的兼容事件。
    pub legacy_event_sink: Option<Arc<dyn LegacyModelEventSink>>,
    /// 投影后请求的精确 token 数，由可信宿主在掌握时提供。
    /// 该值不写入上游请求。
    pub input_token_count: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
/// 发起调用的用途。宿主可据此选择截止时间和重试策略。
pub enum CallPurpose {
    Auxiliary,
    Primary,
    Title,
    Compaction,
    AutoClassifier,
    Probe,
}

#[derive(Clone, Debug, PartialEq)]
/// 一条会话消息及模型可见的内容。
pub struct AdapterMessage {
    /// 模型看到的消息发送方角色。
    pub role: Role,
    /// 纯文本或有序的内容块。
    pub content: MessageContent,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Role {
    User,
    Assistant,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MessageContent {
    Text(String),
    Blocks(Vec<ContentBlock>),
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ContentBlock {
    Text {
        text: String,
        citations: Option<Value>,
        cache_control: Option<CacheControl>,
    },
    Image {
        source: ImageSource,
        cache_control: Option<CacheControl>,
    },
    Thinking {
        thinking: String,
        signature: Option<String>,
    },
    RedactedThinking {
        data: String,
    },
    ToolUse {
        id: String,
        name: String,
        input: Value,
        caller: Option<Value>,
        cache_control: Option<CacheControl>,
    },
    ToolResult {
        tool_use_id: String,
        content: Option<MessageContent>,
        is_error: Option<bool>,
        cache_control: Option<CacheControl>,
    },
    Extension {
        block_type: String,
        payload: Value,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ImageSource {
    Base64 { data: String, media_type: MediaType },
    Url { url: String },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CacheControl {
    pub ttl: CacheTtl,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SystemBlock {
    pub text: String,
    pub cache_control: Option<CacheControl>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolSchema {
    pub name: String,
    pub description: Option<String>,
    pub input_schema: Value,
    pub cache_control: Option<CacheControl>,
    pub allowed_callers: Option<Vec<String>>,
    pub defer_loading: Option<bool>,
    pub eager_input_streaming: Option<bool>,
    pub strict: Option<bool>,
}

/// 可跨线程传递的标准化模型事件流。
pub type ChunkStream = Pin<Box<dyn Stream<Item = Chunk> + Send>>;

#[derive(Debug)]
#[non_exhaustive]
/// 标准化模型事件。准备句柄返回的流以 [`Chunk::Finish`] 结束。
///
/// 在准备句柄的流中，每次可见尝试以 [`Chunk::Start`] 开始。每个内容块按
/// `block_index` 关联开始、增量及完成分片。重试可重新使用块索引。
pub enum Chunk {
    /// 携带尝试标识和模型标识的头部。
    Start(BlockHeader),
    /// 每次尝试中每个内容块的开始，在同索引的增量或完成块之前交付一次。
    BlockStart {
        block_index: u32,
        r#type: ContentBlockType,
    },
    /// 指定内容块的可见文本增量。
    TextDelta {
        /// 接收增量的内容块索引。
        block_index: u32,
        /// 此内容块新增的可见文本。
        text: String,
    },
    /// 路由开放推理内容时，指定内容块的推理增量。
    ReasoningDelta {
        block_index: u32,
        delta: ReasoningDelta,
    },
    /// 指定内容块的工具输入增量。
    ToolCallDelta {
        block_index: u32,
        delta: ToolCallDelta,
    },
    /// 指定索引处已完成的内容块。
    BlockCompleted {
        block_index: u32,
        block: ContentBlock,
    },
    /// 用量更新。最终结算读取终态结果中的用量。
    Usage(ModelUsage),
    /// 成功或失败终态，两者均可携带本次调用的用量。
    Finish(Result<ModelReply, CallFailure>),
    /// 命名扩展事件，可关联到指定内容块。
    Extension {
        block_index: Option<u32>,
        kind: String,
        payload: Value,
    },
}

/// 内容块开始时可获得的类型和初始元数据。
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ContentBlockType {
    Text,
    Reasoning,
    RedactedThinking,
    ToolUse {
        /// 首片提供的调用 ID。完整值由完成块交付。
        id: Option<String>,
        /// 首片提供的工具名称。完整值由完成块交付。
        name: Option<String>,
    },
    Image,
    ToolResult,
    Extension,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockHeader {
    pub attempt_id: u32,
    /// Local identity of the model reply. Adapters may leave this unset.
    pub message_id: Option<String>,
    pub model_request_id: Option<String>,
    pub generation: Option<[u8; 32]>,
    pub resolved_model_id: String,
    pub resolved_model_name: Option<String>,
    pub logical_model_id: Option<String>,
    pub logical_model_name: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReasoningDelta {
    Thinking {
        text: String,
        signature: Option<String>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolCallDelta {
    pub id: Option<String>,
    pub name: Option<String>,
    pub partial_json: String,
}

#[derive(Debug, PartialEq)]
/// 准备调用的成功终态结果。
pub struct ModelReply {
    /// Same local reply identity as the stream header, when assigned by the runtime.
    pub message_id: Option<String>,
    /// 最终的有序内容块，包含模型返回的工具调用。
    pub content: Vec<ContentBlock>,
    /// 本次已完成调用所报告的用量。
    pub usage: ModelUsage,
    /// 模型停止生成的原因。
    pub finish: StopReason,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum StopReason {
    EndTurn,
    MaxTokens,
    StopSequence,
    ToolUse,
    PauseTurn,
    Compaction,
    Refusal,
    ContextWindowExceeded,
    Other(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum LimitKind {
    Rate,
    Token,
    Quota,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum TerminalRecoveryHint {
    Rebind,
    CompactContext,
}

/// 调用进入分发阶段后的失败终态，可携带失败前累积的已知用量。
///
/// 通过 [`CallFailure::to_public_error`] 获取面向客户端的错误码、状态和消息。
pub struct CallFailure {
    /// 归一后的错误类别。
    pub category: ErrorCategory,
    /// 失败调用可结算的已知用量。`None` 表示用量未知。
    pub usage: Option<ModelUsage>,
    /// 已知时提供的建议最早重试时间。
    pub retry_after: Option<Instant>,
    /// 已知时提供的触发限制类型。
    pub limit_kind: Option<LimitKind>,
    /// 是否建议重试，在收到明确建议时提供。
    pub retry_advice: Option<bool>,
    /// 来源是否请求切换到另一模型。
    pub switch_requested: bool,
    /// 上游返回的扣留内容原文，若有。
    pub withheld: Option<String>,
    /// 可选的归一化推理失败码。
    pub error_code: Option<String>,
    /// 可选的来源专用错误码。
    pub upstream_error_code: Option<String>,
    /// 调用方可在重新准备调用前考虑的恢复操作。
    pub recovery_hint: Option<TerminalRecoveryHint>,
    /// 实际收到的上游 HTTP 状态，若有。
    pub status_code: Option<u16>,
    /// 由宿主或编解码器保留的上游响应头。
    pub headers: Vec<(String, String)>,
    /// 供宿主诊断使用的可选原始错误内容。
    pub raw_error: Option<String>,
    detail: Option<ModelFailureDetail>,
    diagnostics: Option<Box<crate::ModelFailureDiagnostics>>,
}

impl fmt::Debug for CallFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallFailure")
            .field("category", &self.category)
            .field("status_code", &self.status_code)
            .finish_non_exhaustive()
    }
}

impl From<ErrorCategory> for CallFailure {
    fn from(category: ErrorCategory) -> Self {
        ModelFailure::from(category).into()
    }
}

impl From<ModelFailure> for CallFailure {
    fn from(failure: ModelFailure) -> Self {
        let detail = failure.detail();
        Self {
            category: failure.category,
            usage: failure.usage,
            retry_after: None,
            limit_kind: None,
            retry_advice: None,
            switch_requested: false,
            withheld: None,
            error_code: detail.map(|_| failure.public_code().to_owned()),
            upstream_error_code: None,
            recovery_hint: match detail {
                Some(ModelFailureDetail::ContextWindowExceeded) => {
                    Some(TerminalRecoveryHint::CompactContext)
                }
                _ => None,
            },
            status_code: failure.upstream_status(),
            headers: Vec::new(),
            raw_error: None,
            diagnostics: failure.diagnostics().copied().map(Box::new),
            detail,
        }
    }
}

impl CallFailure {
    pub fn set_diagnostics(&mut self, value: crate::ModelFailureDiagnostics) {
        self.diagnostics = Some(Box::new(value));
    }
    pub fn diagnostics(&self) -> Option<&crate::ModelFailureDiagnostics> {
        self.diagnostics.as_deref()
    }

    pub fn with_diagnostics(mut self, value: crate::ModelFailureDiagnostics) -> Self {
        self.diagnostics = Some(Box::new(value));
        self
    }

    /// 将错误类别、已知用量、可用的内核错误细节和状态转换成内核失败类型。
    pub fn into_kernel_failure(self) -> ModelFailure {
        self.kernel_failure()
    }

    /// Suggested status for diagnostics. The actual upstream status is unchanged.
    pub fn public_http_status(&self) -> u16 {
        if self.error_code.as_deref() == Some(INVALID_PREPARED_CALL) {
            return 409;
        }
        self.kernel_failure().public_http_status()
    }

    /// 返回面向客户端的失败投影，省略上游原始诊断内容。
    pub fn to_public_error(&self) -> PublicModelError {
        if self.error_code.as_deref() == Some(INVALID_PREPARED_CALL) {
            return PublicModelError {
                code: INVALID_PREPARED_CALL,
                status: None,
                message: "模型调用已分发",
            };
        }
        self.kernel_failure().to_public_error()
    }

    fn kernel_failure(&self) -> ModelFailure {
        let mut failure = self
            .detail
            .map_or_else(|| self.category.into(), ModelFailure::from_detail)
            .with_usage(self.usage);
        failure.category = self.category;
        if let Some(d) = self.diagnostics() {
            failure = failure.with_diagnostics(*d);
        }
        if let Some(status) = self.status_code {
            failure = failure.with_upstream_status(status);
        }
        failure
    }
}
