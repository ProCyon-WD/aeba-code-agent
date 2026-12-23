//! agent-runtime 的进程内事件：通知（`Event`，`Output = ()`）和拦截（`Waterfall`）。
//!
//! 事件名统一为 `agent-runtime/<聚合>.<动作>`。每个事件由 `core-domain-events` 定义的统一外层
//! `EventEnvelope` 包装，业务载荷放在外层的 `properties` 里，只使用领域类型，不依赖传输层；
//! 对外协议需要的结构由消费方从这些载荷转换得到。

use crate::execution_and_scheduling::{
    AgentContext, InputOrigin, LoopLimits, Prompt, RunReport, UsageSummary,
};
use crate::execution_and_scheduling::{
    AgentError, AgentIdentity, AgentKind, AgentOptions, AgentState, LoopError, LoopErrorReason,
    LoopOutcome, RunId, StopReason, SubmissionId, ToolResult, VisibilityStatus,
};
use crate::execution_and_scheduling::{Continuation, LoopPayload};
use crate::services::execution_and_scheduling::loop_events::{
    LoopContinuationInput, LoopLifecycleHook, LoopPhaseHook, LoopStageNotification,
};
use cordis_rs::Event;
use core_contracts::{
    CancellationToken, ModelRef, RequestId, SessionId, TurnId,
    structured_model::{AdapterMessage, SystemBlock, ToolSchema},
};
pub use core_domain_events::{EventEnvelope, EventMeta, EventVisibility};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, sync::Arc};

/// agent-runtime 事件在外层里填写的来源。
pub const SOURCE: &str = "agent-runtime";

/// 定义一个通知事件：监听器只读取事实，返回值被忽略。载荷带统一的外层。
///
/// 通知事件默认是对内事件，可见性为 [`EventVisibility::Internal`]；会转换成对外事件的通知在定义时
/// 末尾加 `EventVisibility::Public`。每个通知事件类型都带 `VISIBILITY` 常量，发布方构造外层时取这个值，
/// 不自行决定。
macro_rules! notification {
    ($(#[$meta:meta])* $name:ident => $event:literal, $args:ty, $visibility:expr) => {
        $(#[$meta])*
        pub struct $name;

        impl $name {
            /// 这个事件属于哪一层，由事件定义决定。
            pub const VISIBILITY: EventVisibility = $visibility;
        }

        impl Event for $name {
            const NAME: &'static str = $event;
            type Args = EventEnvelope<$args>;
            type Output = ();
        }
    };
    ($(#[$meta:meta])* $name:ident => $event:literal, $args:ty) => {
        notification!($(#[$meta])* $name => $event, $args, EventVisibility::Internal);
    };
}

/// 定义一个 waterfall：监听器可以修改载荷或做出决策，返回值写回运行。
macro_rules! waterfall {
    ($(#[$meta:meta])* $name:ident => $event:literal, $args:ty, $output:ty) => {
        $(#[$meta])*
        pub struct $name;

        impl Event for $name {
            const NAME: &'static str = $event;
            type Args = $args;
            type Output = $output;
        }
    };
}

// ---------- Agent 实例 ----------

/// Agent 生命周期事件的载荷：实例身份、迁移后的完整状态，以及这次迁移涉及的 Run。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentLifecycle {
    pub identity: AgentIdentity,
    pub agent_state: AgentState,
    pub run_id: Option<RunId>,
    /// 代理形态；`None` 表示主代理，旧载荷未声明时同样读成 `None`。
    #[serde(default)]
    pub agent_kind: Option<AgentKind>,
}

notification!(
    /// `agent-runtime/agent.created`：Agent 实例已创建。
    AgentCreatedEvent => "agent-runtime/agent.created", AgentLifecycle
);
notification!(
    /// `agent-runtime/agent.started`：Agent 开始执行一次受理的输入。
    AgentStartedEvent => "agent-runtime/agent.started", AgentLifecycle
);
notification!(
    /// `agent-runtime/agent.asked`：权限请求已发出，实例进入等待用户回复的状态。
    AgentAskedEvent => "agent-runtime/agent.asked", AgentLifecycle
);
notification!(
    /// `agent-runtime/agent.replied`：待审批的请求已全部回复，实例恢复运行。
    AgentRepliedEvent => "agent-runtime/agent.replied", AgentLifecycle
);
notification!(
    /// `agent-runtime/agent.aborting`：Agent 受理了中止请求，正在停止。
    AgentAbortingEvent => "agent-runtime/agent.aborting", AgentLifecycle
);
notification!(
    /// `agent-runtime/agent.disposing`：Agent 进入关闭流程，不再受理新输入。
    AgentDisposingEvent => "agent-runtime/agent.disposing", AgentLifecycle
);
notification!(
    /// `agent-runtime/agent.disposed`：Agent 已关闭，worker 已退出。
    AgentDisposedEvent => "agent-runtime/agent.disposed", AgentLifecycle
);
notification!(
    /// `agent-runtime/loop.started`：这次运行的 Loop 开始执行；由实例状态机发布。
    LoopStartedEvent => "agent-runtime/loop.started", AgentLifecycle
);
notification!(
    /// `agent-runtime/loop.aborting`：Loop 收到中止，正在中断；由实例状态机发布。
    LoopAbortingEvent => "agent-runtime/loop.aborting", AgentLifecycle
);

/// `agent-runtime/agent.status_changed` 的载荷。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentStatusChanged {
    pub identity: AgentIdentity,
    pub status: VisibilityStatus,
}

notification!(
    /// `agent-runtime/agent.status_changed`：Agent 的对外状态变了。
    AgentStatusChangedEvent => "agent-runtime/agent.status_changed", AgentStatusChanged, EventVisibility::Public
);

/// `agent-runtime/agent.completed` 的载荷：一次运行结束并给出结果。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentCompleted {
    pub identity: AgentIdentity,
    pub run_id: RunId,
    pub outcome: LoopOutcome,
    pub stop_reason: Option<StopReason>,
    /// 这次运行结束前是否收到过中止请求。结果可能仍然是完成：中止和自然结束同时发生时，
    /// 对外按中止报告，和改造前一致。
    pub abort_requested: bool,
    /// 这次运行中 Loop 记录的错误，按发生顺序排列。
    pub errors: Vec<LoopError>,
    /// 实例级故障；映射对外错误时优先取 `errors`，其中没有错误时才取它。
    pub instance_error: Option<AgentError>,
    /// 结算后的 Agent 状态。
    pub agent_state: AgentState,
    /// 这次运行的用量合计；旧载荷没有该字段时按全零读取。
    #[serde(default)]
    pub usage: UsageSummary,
    /// 这次运行的输入来源；旧载荷没有该字段时按用户提交读取。
    #[serde(default)]
    pub input_origin: InputOrigin,
}

notification!(
    /// `agent-runtime/agent.completed`：Agent 这次执行结束，结果已确定。名称表示结束，不表示成功。
    AgentCompletedEvent => "agent-runtime/agent.completed", AgentCompleted, EventVisibility::Public
);

/// `agent-runtime/agent.loop_start` 的载荷：一次 Run 即将进入 Loop 时的实例上下文。
///
/// 订阅方按会话和提交标识归因，其余业务字段从 [`AgentContext`] 读取：受理时冻结的
/// 呈现快照在 `agent_context.presenter` 里，`None` 表示调用方没有声明。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentLoopStart {
    /// 本次 Run 所属的会话。
    pub session_id: SessionId,
    /// 触发这次 Run 的提交标识。
    pub submission_id: SubmissionId,
    /// 本次 Run 的实例上下文；同一实例的多个 Run 共享同一份快照。
    pub agent_context: AgentContext,
}

notification!(
    /// `agent-runtime/agent.loop_start`：Loop 即将开始执行。业务订阅方读取实例上下文，自行处理需要的字段。
    AgentLoopStartEvent => "agent-runtime/agent.loop_start", AgentLoopStart
);

/// `agent-runtime/input.admission` 的载荷：实例当前生效的配置与本次请求声明的配置。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentInputAdmission {
    /// 实例当前生效的配置。
    pub current: AgentOptions,
    /// 本次请求声明的配置；已做字符串规范化，但未补工具名单默认值。
    pub requested: AgentOptions,
}

waterfall!(
    /// `agent-runtime/input.admission`：把一条输入落到已有实例上之前的准入 waterfall。
    AgentInputAdmissionWaterfall => "agent-runtime/input.admission", AgentInputAdmission, Result<(), AgentError>
);

// ---------- Loop 阶段与 waterfall ----------

notification!(
    /// `agent-runtime/loop.stage`：Loop 推进到一个执行阶段。
    LoopStageEvent => "agent-runtime/loop.stage", LoopStageNotification
);

waterfall!(
    /// `agent-runtime/loop.lifecycle`：Loop 开始前、每轮开始前、每轮结束后、Loop 结束前。
    LoopLifecycleWaterfall => "agent-runtime/loop.lifecycle", LoopLifecycleHook, LoopPayload
);
waterfall!(
    /// `agent-runtime/loop.phase`：每个业务阶段的前置链和后置链。该瀑布用于阶段事实
    /// 观察与载荷扩展；`LoopPayload.prompt` 已弃用，输入写入会话前的改写应使用
    /// `LoopPromptWaterfall`。
    LoopPhaseWaterfall => "agent-runtime/loop.phase", LoopPhaseHook, LoopPayload
);
waterfall!(
    /// `agent-runtime/loop.continuation`：轮次结算后询问是否开启下一轮。
    /// 监听器可以直接返回续推决定，也可以调用 `next.run(input)` 交给下一个监听器。
    /// 链尾默认停止续推。
    LoopContinuationWaterfall => "agent-runtime/loop.continuation", LoopContinuationInput, Continuation
);

/// `agent-runtime/loop.prompt` 的入参：用户输入写入会话前的只读身份与可改写正文。
#[derive(Clone, Debug, PartialEq)]
pub struct LoopPromptArgs {
    /// 本次 Run 所属的会话。
    pub session_id: SessionId,
    /// 本次 Run 的固定运行标识。
    pub run_id: RunId,
    /// 本次输入的提交标识，用于审计与定位。
    pub submission_id: SubmissionId,
    /// 本次输入的来源。
    pub origin: InputOrigin,
    /// 当前生效的用户输入；监听器可返回完整替换后的 Prompt。
    pub prompt: Prompt,
}

/// `agent-runtime/loop.prompt` 的决策：继续使用改写后的输入，或在落库前拒绝本次输入。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoopPromptOutput {
    /// 继续执行，并使用该 Prompt 作为本次 Run 的最终用户输入。
    Continue {
        /// 最终生效的用户输入。
        prompt: Prompt,
    },
    /// 拒绝本次输入，Loop 在输入写入会话前结束。
    Abort {
        /// 拒绝原因，用于报告与日志。
        reason: Option<String>,
    },
}

waterfall!(
    /// `agent-runtime/loop.prompt`：用户输入写入会话前允许改写或拒绝本次 Run 的输入。
    LoopPromptWaterfall => "agent-runtime/loop.prompt", LoopPromptArgs, LoopPromptOutput
);

/// `agent-runtime/loop.llm_request_pre_waterfall` 的入参：本轮模型请求提交前的可改写投影。
#[derive(Clone, Debug, PartialEq)]
pub struct LoopLlmRequestPreArgs {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn_id: TurnId,
    pub request: LoopLlmRequestView,
}

/// Loop 内部 `LlmRequest` 的公共投影；身份、来源与模型只读，改写后的完整请求由输出返回。
#[derive(Clone, Debug, PartialEq)]
pub struct LoopLlmRequestView {
    pub request_id: RequestId,
    pub query_source: String,
    pub model: Option<ModelRef>,
    pub system_prompt: Vec<SystemBlock>,
    pub messages: Vec<AdapterMessage>,
    pub tools: Vec<ToolSchema>,
    pub options: LoopLlmOptions,
}

/// 本次模型请求的输出限制。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoopLlmOptions {
    pub max_output_tokens: Option<u64>,
}

/// `agent-runtime/loop.llm_request_pre_waterfall` 的决策；错误优先于中止。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoopLlmRequestPreOutput {
    pub abort: bool,
    pub error: Option<String>,
    pub request: Option<LoopLlmRequestView>,
}

waterfall!(
    /// `agent-runtime/loop.llm_request_pre_waterfall`：模型请求提交前允许改写本轮请求投影。
    LoopLlmRequestPreWaterfall => "agent-runtime/loop.llm_request_pre_waterfall", LoopLlmRequestPreArgs, LoopLlmRequestPreOutput
);

/// `agent-runtime/run.continuation` 的载荷：Runtime 交给监听器的事实，是结算时刻的快照。
#[derive(Clone)]
pub struct RunContinuationInput {
    pub session_id: SessionId,
    /// 刚结束的 Run。
    pub run_id: RunId,
    pub agent_context: Arc<AgentContext>,
    /// 刚结束的 Run 的报告。
    pub report: RunReport,
    /// 这次 Run 结束前是否收到过中止请求。
    pub abort_requested: bool,
    /// 结算时刻还在排队的输入数。它不为零时 Runtime 不会执行续推。
    pub queued_inputs: usize,
    /// 这次 Run 的第一条消息在会话里的标识；没有会话服务或写入失败时为空。
    ///
    /// 监听器用它从会话里定位这次 Run 的消息。
    pub first_message_id: Option<String>,
    /// 刚结束的 Run 的输入来源：用户提交，还是某个插件生成。
    pub input_origin: InputOrigin,
    /// 刚结束的 Run 的取消令牌。询问期间用户请求中断时它被取消，监听器据此提前结束评估。
    pub cancellation: CancellationToken,
}

/// 监听器对续推询问的决定。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunContinuation {
    /// 不开启下一 Run。
    Stop,
    /// 以这条输入开启下一 Run。Runtime 持锁后复核队列与中断标记，仍可能放弃续推。
    Continue {
        prompt: Prompt,
        /// 随这条输入透传的结构化数据。Runtime 读取两个键来填写下一 Run 的输入来源：
        /// `inputPlugin`（插件标识）和 `inputKind`（插件自己定义的类别）；其余键原样保留。
        meta: BTreeMap<String, Value>,
        /// 下一 Run 的限额；未设置的项不施加对应上限。
        limits: LoopLimits,
    },
}

waterfall!(
    /// `agent-runtime/run.continuation`：Run 结算后、取队首之前发布；监听器决定是否以新输入开启下一 Run。
    RunContinuationWaterfall => "agent-runtime/run.continuation", RunContinuationInput, RunContinuation
);

// ---------- 上下文组装 ----------

/// `agent-runtime/loop.context_assembly_started` 的载荷。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextAssemblyStarted {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn_id: TurnId,
}

/// 上下文组装的结果。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContextAssemblyOutcome {
    /// 组装成功；`message_count` 是组装得到的上下文里的消息条数，不含系统提示。
    Completed { message_count: usize },
    Failed {
        reason: LoopErrorReason,
        message: String,
    },
}

/// `agent-runtime/loop.context_assembly_completed` 的载荷。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextAssemblyCompleted {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn_id: TurnId,
    pub outcome: ContextAssemblyOutcome,
}

notification!(
    /// `agent-runtime/loop.context_assembly_started`：这一轮开始组装模型请求的上下文。
    ContextAssemblyStartedEvent => "agent-runtime/loop.context_assembly_started", ContextAssemblyStarted
);
notification!(
    /// `agent-runtime/loop.context_assembly_completed`：这一轮的上下文组装结束。
    ContextAssemblyCompletedEvent => "agent-runtime/loop.context_assembly_completed", ContextAssemblyCompleted
);

// ---------- 模型回复 ----------

/// `agent-runtime/loop.llm_reply_started` 的载荷。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmReplyStarted {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn_id: TurnId,
    /// 这条助手消息的标识；同一次回复的所有内容块共用它。
    pub message_id: String,
    pub provider_id: String,
    /// 本次运行没有指定模型时，取模型服务实际解析到的模型。
    pub model_id: String,
    pub mode: String,
}

/// 一次模型回复的结束方式。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LlmReplyOutcome {
    /// 模型流成功结束。
    Completed,
    /// 这次尝试在成功结束前被放弃，已有内容作废。
    Abandoned { reason: String },
    /// 模型流出错、运行被中止，或模型流没有给出结果就结束。
    Failed { error: String },
}

/// `agent-runtime/loop.llm_reply_completed` 的载荷。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmReplyCompleted {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn_id: TurnId,
    pub message_id: String,
    pub provider_id: String,
    pub model_id: String,
    pub mode: String,
    /// 这条回复被认定的时间，Unix 纪元起的毫秒数。
    pub created_at_ms: u64,
    pub outcome: LlmReplyOutcome,
}

notification!(
    /// `agent-runtime/loop.llm_reply_started`：模型开始回复，这条助手消息的标识已确定。
    LlmReplyStartedEvent => "agent-runtime/loop.llm_reply_started", LlmReplyStarted, EventVisibility::Public
);
notification!(
    /// `agent-runtime/loop.llm_reply_completed`：这次模型回复结束，每次尝试都发布。
    LlmReplyCompletedEvent => "agent-runtime/loop.llm_reply_completed", LlmReplyCompleted, EventVisibility::Public
);

/// 收到的一个小块属于内容块的哪一部分。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LlmChunkField {
    Text,
    Thinking,
    /// 工具入参的增量，内容是部分 JSON 文本。
    ToolInput,
}

/// 一个内容块此刻的完整状态。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LlmBlock {
    pub message_id: String,
    /// 内容块在消息内的标识，形如 `prt_<块索引>`。
    pub part_id: String,
    /// 这个内容块的第一个分片到达的时间，Unix 纪元起的毫秒数。
    pub started_at_ms: u64,
    /// 内容块完成的时间；只开始未完成时为空。
    pub ended_at_ms: Option<u64>,
    pub content: LlmBlockContent,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum LlmBlockContent {
    Text {
        text: String,
    },
    Reasoning {
        text: String,
        signature: Option<String>,
    },
    /// 模型输出完一次工具调用时的内容块；`call_id` 与工具调用事件里的标识相同。
    Tool {
        call_id: String,
        tool: String,
        input: Value,
    },
}

/// `agent-runtime/loop.llm_block_received` 的载荷：收到一大块。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LlmBlockReceived {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn_id: TurnId,
    pub block: LlmBlock,
}

/// `agent-runtime/loop.llm_chunk_received` 的载荷：收到一小块，按顺序拼接可得到内容块的完整内容。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmChunkReceived {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn_id: TurnId,
    pub message_id: String,
    pub part_id: String,
    pub field: LlmChunkField,
    pub chunk: String,
    /// MessageDisplay hook 替换后的展示文本；`None` 表示保留原 delta 展示。
    /// 只影响客户端渲染，不写转录、不进模型上下文。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_delta: Option<String>,
}

/// MessageDisplay 准入/变换输入：一个文本增量或消息结束批次。
#[derive(Clone, Debug)]
pub struct MessageDisplayInput {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn_id: TurnId,
    pub message_id: String,
    pub part_id: String,
    /// 本块文本增量；final 批次时为整块文本。
    pub delta: String,
    /// 是否为消息/内容块结束批次。
    pub final_batch: bool,
}

waterfall!(
    /// `agent-runtime/message.display`：流式文本展示前的可等待变换。
    /// 监听方返回 `Some(displayContent)` 替换展示文本；`None` 保留原展示。
    MessageDisplayWaterfall => "agent-runtime/message.display", MessageDisplayInput, Option<String>
);

notification!(
    /// `agent-runtime/loop.llm_block_received`：收到一个内容块的完整状态。
    LlmBlockReceivedEvent => "agent-runtime/loop.llm_block_received", LlmBlockReceived, EventVisibility::Public
);
notification!(
    /// `agent-runtime/loop.llm_chunk_received`：收到内容块的一小块增量。
    LlmChunkReceivedEvent => "agent-runtime/loop.llm_chunk_received", LlmChunkReceived, EventVisibility::Public
);

// ---------- 工具调用 ----------

/// 工具调用在模型回复里对应的内容块的位置。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockLocation {
    pub message_id: String,
    pub part_id: String,
    pub started_at_ms: u64,
}

/// `agent-runtime/loop.tool_call_started` 的载荷。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolCallStarted {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn_id: TurnId,
    /// 模型给出的工具调用标识。
    pub call_id: String,
    pub tool: String,
    pub input: Value,
    pub block: BlockLocation,
}

/// `agent-runtime/loop.tool_call_completed` 的载荷。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolCallCompleted {
    pub session_id: SessionId,
    pub run_id: RunId,
    pub turn_id: TurnId,
    pub call_id: String,
    pub tool: String,
    pub input: Value,
    pub block: BlockLocation,
    pub result: ToolResult,
    /// 这次调用结束的时间，Unix 纪元起的毫秒数。
    pub ended_at_ms: u64,
}

notification!(
    /// `agent-runtime/loop.tool_call_started`：某一个工具调用开始执行，每个调用一条。
    ToolCallStartedEvent => "agent-runtime/loop.tool_call_started", ToolCallStarted
);
notification!(
    /// `agent-runtime/loop.tool_call_completed`：某一个工具调用结束，每个调用一条。
    ToolCallCompletedEvent => "agent-runtime/loop.tool_call_completed", ToolCallCompleted, EventVisibility::Public
);

/// `agent-runtime/loop.tool_call_progress` 的载荷：运行中调用的一个进度快照。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolCallProgress {
    pub session_id: SessionId,
    /// 进度对应的消息。
    pub message_id: String,
    pub call_id: String,
    /// 自调用开始以来的增量输出。
    pub output: String,
    /// 截至本快照的完整输出。
    pub full_output: String,
    /// 自调用开始经过的秒数。
    pub elapsed_time: f64,
    pub line_count: u64,
    pub byte_count: u64,
}

/// 一次工具调用对某个文件的变更方式。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum FileEditOperation {
    /// 调用前文件不存在。
    Add,
    /// 调用替换了已存在文件的内容。
    Change,
}

/// `agent-runtime/loop.tool_file_edited` 与 `agent-runtime/loop.tool_file_watcher_updated` 的载荷：
/// 一次工具调用改动了一个文件；后者是同一变更的文件系统视角。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolCallFileEdit {
    pub session_id: SessionId,
    pub call_id: String,
    pub tool_name: String,
    pub path: String,
    pub operation: FileEditOperation,
}

notification!(
    /// `agent-runtime/loop.tool_call_progress`：运行中的调用上报进度快照，可多次。
    ToolCallProgressEvent => "agent-runtime/loop.tool_call_progress", ToolCallProgress, EventVisibility::Public
);
notification!(
    /// `agent-runtime/loop.tool_file_edited`：一次工具调用改动了某个文件。
    ToolCallFileEditedEvent => "agent-runtime/loop.tool_file_edited", ToolCallFileEdit, EventVisibility::Public
);
notification!(
    /// `agent-runtime/loop.tool_file_watcher_updated`：同一变更的文件系统视角通知。
    ToolCallFileWatcherUpdatedEvent => "agent-runtime/loop.tool_file_watcher_updated", ToolCallFileEdit, EventVisibility::Public
);
