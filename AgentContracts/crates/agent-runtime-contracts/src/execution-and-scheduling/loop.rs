//! 单 Run 的执行、观测和结算数据；句柄与工厂接口位于本 crate 的 `services` 模块。

use super::ids::{AgentInstanceId, RunId, RuntimeId, SubmissionId};
use super::{AgentContext, Prompt, ToolResult};
use core_contracts::SessionId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

/// 句柄的瞬时执行状态；Run 的终态由 `LoopReport::outcome` 保存。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum LoopStatus {
    #[default]
    Idle,
    Running,
    Interrupting,
    Completed,
    Stopped,
    Failed,
}

/// 同一 Run 某一时刻的状态及已开启的 Turn 数。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct LoopSnapshot {
    pub run_id: RunId,
    pub status: LoopStatus,
    pub turn_count: u32,
}

/// 句柄对本次取消请求的答复，清理完成后才能取得最终报告。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Default)]
pub enum AbortResult {
    #[default]
    Accepted,
    AlreadyCompleted,
    AlreadyStopping,
    Rejected,
}

/// 已知的模型请求、输入输出 token 和工具调用计数，按 Run 累加。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct UsageSummary {
    /// 按实际提交计数，提交后失败的模型请求也计入。
    pub model_requests: u32,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    /// 按发给工具服务的调用槽位计数，包括无法正常完成的项。
    pub tool_calls: u32,
}

/// 一个已开启 Turn 的结算记录，失败或中断时仍保留已提交工作。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct TurnSummary {
    pub turn_id: core_contracts::TurnId,
    /// 本轮结算后无错误、未触发停止时为真。
    pub succeeded: bool,
    /// 仅本轮归集的用量；整次运行的合计在 LoopReport 中。
    pub usage: UsageSummary,
    /// 模型适配器报告请求实际发出后为真，失败也可能已提交。
    pub model_submitted: bool,
    /// 本轮交给工具适配器的调用槽位数，含执行失败的槽位。
    pub tools_submitted: u32,
    /// 所有 Finalize 钩子均正常完成时为真。
    pub finalize_complete: bool,
    /// 按三个业务阶段的先后顺序记录，未执行阶段也留有原因。
    #[serde(default)]
    pub phases: Vec<PhaseRecord>,
    pub stop_reason: Option<StopReason>,
    pub errors: Vec<LoopError>,
}

/// 记录扩展的续推决定，以及引擎最终是否实际开启下一轮。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContinuationRecord {
    pub turn_id: core_contracts::TurnId,
    /// 仅在下一轮通过预算与取消检查、实际开启后置位。
    pub started_next_turn: bool,
    pub reason: String,
    /// 首个提出续推的扩展标识，便于追溯原因。
    pub source: String,
    /// 扩展链提出的续推意愿，最终是否执行另见 started_next_turn。
    pub is_continue: bool,
}

/// 归集同一 Run 全部清理监听器的结果，供实例决定能否执行队列中的下一项。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CleanupReport {
    /// 已等待所有相关监听器退出，即使其中某些返回错误。
    pub completed: bool,
    /// 清理确认资源可释放。调用方还须检查 completed 与 errors。
    pub safe_to_release: bool,
    pub errors: Vec<LoopError>,
}

/// 区分自然完成、预算或主动停止、外部中断和执行失败。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Default)]
pub enum LoopOutcome {
    #[default]
    Completed,
    Stopped,
    Interrupted,
    Failed,
}

/// Loop 的唯一终态报告，通过运行时、会话、代次、提交和 Run 标识校验归属。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct LoopReport {
    pub runtime_id: RuntimeId,
    pub session_id: SessionId,
    pub agent_instance_id: AgentInstanceId,
    pub submission_id: SubmissionId,
    pub run_id: RunId,
    pub outcome: LoopOutcome,
    /// 成功结束时最后一轮模型交付的回复正文。
    #[serde(default)]
    pub reply: Option<String>,
    pub stop_reason: Option<StopReason>,
    /// 按实际执行顺序保存的已结算轮次。
    pub turns: Vec<TurnSummary>,
    pub usage: UsageSummary,
    /// 这次 Run 的输入写入会话后得到的消息标识（会话消息的 `uuid`）；没有会话服务或写入失败时为空。
    ///
    /// 监听器用它从会话里定位这次 Run 的消息。
    #[serde(default)]
    pub first_message_id: Option<String>,
    pub errors: Vec<LoopError>,
    /// TurnEnd 后实际评估过的续推决策。
    pub continuation_history: Vec<ContinuationRecord>,
    pub cleanup: CleanupReport,
}
impl LoopReport {
    /// 以传入的身份构造没有待清理资源的成功报告。
    pub fn completed(
        runtime_id: RuntimeId,
        session_id: SessionId,
        agent_instance_id: AgentInstanceId,
        submission_id: SubmissionId,
        run_id: RunId,
    ) -> Self {
        Self {
            runtime_id,
            session_id,
            agent_instance_id,
            submission_id,
            run_id,
            outcome: LoopOutcome::Completed,
            cleanup: CleanupReport {
                completed: true,
                safe_to_release: true,
                errors: Vec::new(),
            },
            ..Self::default()
        }
    }
}

/// 句柄创建失败，当前输入可以按启动失败结算。
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error("{reason}")]
pub struct LoopCreateError {
    pub reason: String,
}
/// 记录阻止后续业务阶段或下一 Turn 的首个原因。
///
/// 本枚举会随运行时演进新增取值；下游匹配时必须保留通配分支，
/// 不得假设当前取值已经穷尽。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum StopReason {
    /// 已开启的 Turn 数达到上限。
    MaxTurns,
    /// 已知输入输出 token 总量达到上限。
    MaxTokens,
    /// 已提交的工具调用数达到上限。
    MaxToolCalls,
    /// 初始 Turn 之后的续推次数达到上限。
    MaxContinuations,
    /// 已提交的模型请求没有报告用量，无法保证预算可控。
    UnknownUsage,
    /// 上下文超过模型容量，且压缩未启用或压缩失败。
    ContextLimitReached,
    /// 依赖模块的恢复手段重试耗尽，例如循环检测或结构化输出反复非法。
    RecoveryExhausted,
    /// Stop Hook 拦截了正常结束，且重试次数已用完。
    StopHookBlocked,
    /// 扩展或内部逻辑要求停止，并附带提出方的标识或说明。
    Requested(String),
}
/// 标识业务处理、扩展回调或清理中发生错误的具体位置。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ErrorPhase {
    LoopStart,
    TurnStart,
    ContextAssembly,
    ModelRequest,
    ToolExecution,
    Finalize,
    TurnEnd,
    Continuation,
    Cleanup,
    LoopEnd,
}

/// 供上层按原因处理错误，避免依赖可读消息文本。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum LoopErrorReason {
    HandlerFailed,
    ContextLimitExceeded,
    Transient,
    InvalidRequest,
    Cancelled,
    BeforeHook,
    AfterHook,
    Event,
    FinalizeIncomplete,
    ContinuationFailed,
    CleanupFailed,
    HandleAlreadyStarted,
}
/// 错误归属与恢复提示。跨 Turn 的清理错误可以没有 turn_id。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LoopError {
    /// 在具体轮次中发生时填写，Loop 级事件和清理可以为空。
    pub turn_id: Option<core_contracts::TurnId>,
    pub phase: ErrorPhase,
    pub reason: LoopErrorReason,
    pub message: String,
    /// 扩展可据此判断能否恢复，是否续推仍须经过引擎预算检查。
    pub retryable: bool,
}
impl std::fmt::Display for LoopError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}/{:?}: {}", self.phase, self.reason, self.message)
    }
}
/// 普通业务阶段按上下文装配、模型请求、工具执行的顺序推进。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Phase {
    ContextAssembly,
    ModelRequest,
    ToolExecution,
}

/// 扩展可订阅的执行边界，事件接收方只能观察当前上下文。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum LoopEvent {
    LoopStart,
    TurnStart,
    Before(Phase),
    After(Phase),
    TurnEnd,
    LoopEnd,
}

/// 记录阶段处理器的实际执行情况，供后置钩子和报告使用。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PhaseResult {
    NotExecuted,
    Completed,
    Failed,
}

/// 给引擎的续推建议，记录提出请求的来源和原因。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Continuation {
    pub is_continue: bool,
    pub source: String,
    pub reason: String,
    /// 扩展要求继续时，附带交给下一轮模型请求的一段文字；不要求继续时忽略。
    #[serde(default)]
    pub input: Option<String>,
}

/// 单次 Run 的共享预算。未设置的项不施加对应上限。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct LoopLimits {
    pub max_turns: Option<u32>,
    /// 累计模型输入和输出 token 达到该值时禁止后续请求。
    pub max_tokens: Option<u64>,
    /// 按原始工具批次中的调用数累计。
    pub max_tool_calls: Option<u32>,
    /// 只统计首轮之后实际启动的轮数。
    pub max_continuations: Option<u32>,
}

/// 外部监听器发出的 Loop 停止请求。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StopSignal {
    pub stop_reason: StopReason,
    /// 发出停止请求的模块或监听器标识。
    pub source: String,
}

/// Loop 在 Waterfall 各边界传递的实例快照、停止请求与工作数据。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LoopPayload {
    /// 本次 Run 共享的 Agent 实例快照。
    #[serde(default)]
    pub agent_context: Arc<AgentContext>,
    /// 已弃用：请改用 `LoopPromptWaterfall`；它是用户输入写入会话前的明确改写入口。
    ///
    /// 旧实现会在阶段或生命周期瀑布中写入该字段，Loop 采纳返回的 payload 时替换本次
    /// Run 的输入；覆盖被采纳后会被取走，后续 Waterfall 不再看到它。新监听器不应使用
    /// 该字段读取或改写用户输入；读取历史实现传出的 payload 时仍按 `None` 处理。
    #[deprecated(note = "use LoopPromptWaterfall to rewrite the prompt before session append")]
    pub prompt: Option<Prompt>,
    /// 外部监听器请求停止时设置。
    pub stop_signal: Option<StopSignal>,
    /// 当前轮的消息、模型回复、工具调用和工具结果。
    pub turn: LoopTurn,
    /// 同一 Run 内供多个扩展共享的键值数据，跨 Turn 保留。
    pub extras: BTreeMap<String, String>,
}

/// 一个 Turn 内的工作数据：三个普通 Phase 的输入与产出，按执行顺序逐步填充。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LoopTurn {
    /// 发送给模型的消息，由 Context Assembly 生成，其后的 Phase 按此顺序读取。
    pub messages: Vec<core_contracts::KernelMessage>,
    /// 本轮模型输出文本，供后续阶段或下一 Turn 装配上下文。
    pub model_response: String,
    /// 模型返回的工具调用，保持原始顺序；Tool Execution 按相同顺序提交。
    pub tool_calls: Vec<String>,
    /// 每项与本轮同一位置的 tool_calls 相对应。
    pub tool_results: Vec<ToolResult>,
}

impl From<Phase> for ErrorPhase {
    fn from(phase: Phase) -> Self {
        match phase {
            Phase::ContextAssembly => Self::ContextAssembly,
            Phase::ModelRequest => Self::ModelRequest,
            Phase::ToolExecution => Self::ToolExecution,
        }
    }
}
impl From<LoopEvent> for ErrorPhase {
    fn from(event: LoopEvent) -> Self {
        match event {
            LoopEvent::LoopStart => Self::LoopStart,
            LoopEvent::TurnStart => Self::TurnStart,
            LoopEvent::Before(p) | LoopEvent::After(p) => p.into(),
            LoopEvent::TurnEnd => Self::TurnEnd,
            LoopEvent::LoopEnd => Self::LoopEnd,
        }
    }
}
/// 阶段执行审计，跳过时额外保留具体原因。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PhaseRecord {
    pub phase: Phase,
    pub result: PhaseResult,
    pub skipped: Option<SkipReason>,
}
/// 区分用户取消、运行限制和前置阶段错误。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SkipReason {
    Cancelled,
    Stopped(StopReason),
    PriorError(LoopErrorReason),
}
