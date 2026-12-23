//! 进程内对话调度契约。提交回执描述受理状态，最终结果通过同一实例的句柄领取。

use super::{
    AgentId, AgentInstanceId, LoopLimits, LoopOutcome, LoopStatus, RunId, RuntimeId, SubmissionId,
    UsageSummary,
};
use core_contracts::CancellationToken;
use core_contracts::SessionId;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc, time::Duration};

/// 一次实例代次使用的模型配置，区分提供方、模型名和请求参数。
///
/// 与模型域的 [`core_contracts::ModelRef`] 不是同一个类型：这个类型承载运行期的
/// 请求旋钮（推理强度、单次上限），模型域那个只标识路由。二者在模型调用边界转换。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelRef {
    /// 提供方标识。空串表示"未指定"：此时只声明了模型名，由模型接入层在调用作用域内
    /// 按模型标识唯一匹配解析；显式非空值仍按该提供方路由。
    pub provider: String,
    /// 上游模型标识，必填。
    pub model: String,
    /// 推理强度；未指定时为 `None`。
    pub reasoning_effort: Option<String>,
    /// 提供给模型请求的参数；Loop 另行维护整个 Run 的累计预算。
    pub max_tokens: Option<u64>,
}
impl ModelRef {
    /// 选定提供方与模型，其余请求参数由适配器采用默认值。
    pub fn new(provider: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            provider: provider.into(),
            model: model.into(),
            ..Self::default()
        }
    }
}

/// 用户的一次输入。正文与结构化片段在排队时一起保留。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Prompt {
    pub text: String,
    /// 随输入透传的结构化片段；Runtime 与 Loop 只保留，不解释其内容。
    #[serde(default)]
    pub parts: Vec<PromptPart>,
}
impl Prompt {
    /// 构造仅含正文的输入，结构化片段列表为空。
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }
}

/// 协议无关的输入片段。Runtime 与 Loop 不解析内容，由装配器或扩展按需读取。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PromptPart {
    Text {
        text: String,
    },
    File {
        id: Option<String>,
        media_type: String,
        filename: Option<String>,
        url: String,
        source: Option<AgentExtras>,
    },
    Agent {
        name: String,
        prompt: Option<String>,
        extras: AgentExtras,
    },
    Subtask {
        description: Option<String>,
        extras: AgentExtras,
    },
}

/// 实例的工具名单与工具能力。显式空白名单表示禁用全部工具，黑名单优先。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolPolicy {
    /// 省略时不施加白名单限制；空列表和省略具有不同含义。
    pub allow: Option<Vec<String>>,
    /// 显式禁止的工具名，覆盖白名单中的同名项。
    #[serde(default)]
    pub deny: Vec<String>,
    /// 本次实例的调用能否把工作转到后台；未声明表示允许。派发层对后台与继承型 fork
    /// 子代理写入 `Some(false)`，运行时据此关闭 `CallContext.allow_background`。
    #[serde(default)]
    pub allow_background: Option<bool>,
}
/// 按键稳定排序的扩展配置，参与同一实例的配置一致性比较。
pub type AgentExtras = BTreeMap<String, serde_json::Value>;

/// 代理形态：`None` 表示主代理，三种子代理形态由派发层在派发时写入。
///
/// 它是实例身份的一部分：同一实例的形态在存续期内不变，运行时把它写进
/// [`AgentContext::agent_kind`] 与生命周期事件，供后台能力判定与事件消费方区分。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentKind {
    /// 同步子代理：跟随父回合阻塞等待。
    Sync,
    /// 后台（异步）子代理：独立任务，父级不等待。
    Background,
    /// 继承型 fork：从父会话分叉、强制后台。
    InheritFork,
}

/// 呈现快照里的一个 MCP 服务器：按名称引用已配置的服务器，或者内联定义。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AgentPresenterMcpServer {
    /// 按名称引用一个已配置的服务器。
    Named(String),
    /// 内联定义一个只供这个代理使用的服务器；键是字段名，值保持定义里的原样。
    Inline(BTreeMap<String, serde_json::Value>),
}

/// 呈现快照里的推理强度：命名级别，或者一个正整数级别。
///
/// 两种写法都能出现在 `agent.md` 的 frontmatter 里，因此这里保留定义中的形状，
/// 不提前把它统一成字符串。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AgentPresenterEffort {
    /// 命名级别，例如 `low`、`high`、`xhigh`。
    Name(String),
    /// 数字级别。
    Level(u32),
}

/// 可供订阅方呈现的代理配置快照，也是实例配置的唯一载体。
///
/// 字段与 `agent.md` 的 frontmatter 同名，全部可选：`None` 表示定义或请求没有声明，
/// 订阅方不得把它当成空值。工具策略与模型参与运行期决策，其余字段只承载展示所需的事实。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentPresenter {
    /// 生效的工具策略；未声明时为空，由运行时的默认工具名单裁决。
    pub tool_policy: Option<ToolPolicy>,
    /// 生效的模型快照；未声明时由模型服务解析会话选择或部署默认模型。
    pub model: Option<ModelRef>,
    /// 这个代理启用的 MCP 服务器；每一项是按名称引用或内联定义。
    pub mcp_servers: Option<Vec<AgentPresenterMcpServer>>,
    /// 启动时预加载的技能名称。
    pub skills: Option<Vec<String>>,
    /// 生命周期 hooks；键是事件名，值保持定义里的原样。
    pub hooks: Option<BTreeMap<String, serde_json::Value>>,
    /// 推理强度，取命名级别或正整数级别。
    pub effort: Option<AgentPresenterEffort>,
    /// 记忆作用域，取 `user`、`project` 或 `local`。
    pub memory: Option<String>,
    /// 权限模式，取值与定义文件一致。
    pub permission_mode: Option<String>,
    /// 停止前的最大轮数；未声明表示不限制。
    pub max_turns: Option<u32>,
    /// 首个用户回合前附加的初始提示。
    pub initial_prompt: Option<String>,
}

/// 同一会话复用实例时，规范化后的选项必须与首次受理时一致。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct AgentOptions {
    pub agent_id: AgentId,
    pub parent_agent_id: Option<AgentId>,
    pub agent_name: String,
    pub agent_type: String,
    /// 代理形态；为空表示主代理。派发层为同步、后台与继承型 fork 子代理写入对应取值。
    #[serde(default)]
    pub agent_kind: Option<AgentKind>,
    pub system_prompt: String,
    /// 实例复用检查也会比较这些扩展值。
    #[serde(default)]
    pub extras: AgentExtras,
    /// 实例配置快照：工具策略、模型与定义里的展示字段都放在这里；未声明时各字段为空。
    #[serde(default)]
    pub presenter: AgentPresenter,
    /// 发起来源的标识，例如 `compact`；为空表示未声明。该值参与实例复用比较。
    #[serde(default)]
    pub source: String,
}
impl AgentOptions {
    /// 创建未指定类型的配置：`agent_type` 默认是空串，工具策略和模型由运行时补全。
    pub fn new(agent_id: AgentId, name: impl Into<String>) -> Self {
        Self {
            agent_id,
            agent_name: name.into(),
            ..Self::default()
        }
    }
}
/// 代理实例的身份：继承位置 + 运行时定位。
///
/// 类型定义在 [`core_contracts`]（`CallContext` 要携带它），这里保留原路径的转出，调用方的
/// `use` 不需要改动。字段与语义见该类型自己的文档。
pub use core_contracts::AgentIdentity;
/// 实例发布时冻结的配置快照，同代次的多个 Run 共享它。
///
/// 调用方没有声明或旧快照没有保存的可选字段保持 `None`，读取方不得把
/// "未声明" 当成空值：模型、工具名单与扩展的语义由使用它们的模块定义。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AgentContext {
    pub identity: AgentIdentity,
    /// 运行时分配的实例序号，同一会话重新建实例时会获得新代次。
    pub generation: u64,
    pub agent_id: AgentId,
    pub parent_agent_id: Option<AgentId>,
    pub agent_name: String,
    pub agent_type: String,
    #[serde(default)]
    pub mode: Option<String>,
    /// 与受理时的 `AgentOptions::agent_kind` 一致；为空表示主代理或旧快照未声明。
    #[serde(default)]
    pub agent_kind: Option<AgentKind>,
    pub system_prompt: String,
    /// 实例级扩展配置；未声明时为空。
    #[serde(default)]
    pub extras: Option<AgentExtras>,
    /// 与受理时的 `AgentOptions::source` 一致；为空表示未声明。
    #[serde(default)]
    pub source: Option<String>,
    /// 受理时解析出的交互式语义，同一实例的多个 Run 共享该决定；它不属于单次运行请求，
    /// 由 Runtime 从宿主给出的进程级事实解析。
    ///
    /// 来源没有给出时按 `true` 解析；旧快照没有该字段时同样按 `true` 解析。
    #[serde(default = "default_interactive")]
    pub interactive: bool,
    #[serde(default)]
    pub presenter: AgentPresenter,
}
/// 一条输入的来源。
///
/// `User` 是用户提交的输入；`System` 是插件生成的输入，`plugin` 是插件标识，
/// `kind` 是插件自己定义的类别。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum InputOrigin {
    #[default]
    User,
    System {
        plugin: String,
        kind: String,
    },
}

/// 向指定会话提交一条输入，同时声明希望复用的实例配置。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RunAgentRequest {
    pub session_id: SessionId,
    pub prompt: Prompt,
    pub agent_options: AgentOptions,
    /// 本次输入是否插队（steer）：`Some(false)` 表示排队等待当前 Run 结束，
    /// 其余取值（含未声明时的 `None`）由 Runtime 按插队受理。
    #[serde(default)]
    pub steer: Option<bool>,
    /// 本次 Run 的限额；未声明时各项均不设上限。
    #[serde(default)]
    pub limits: LoopLimits,
    /// 本次输入是否静音：消息照常写入会话并供模型读取，
    /// 但不向客户端广播消息事件。
    ///
    /// `None` 与 `Some(false)` 等价，都表示普通可见输入；Runtime 只对
    /// 明确要求静音的输入写入 `Some(true)`。
    #[serde(default)]
    pub is_mute: Option<bool>,
}

impl RunAgentRequest {
    /// 将路由、输入与配置组合成一次独立提交；未声明插队语义，由 Runtime 取缺省值。
    pub fn new(session_id: SessionId, prompt: Prompt, agent_options: AgentOptions) -> Self {
        Self {
            session_id,
            prompt,
            agent_options,
            steer: None,
            limits: LoopLimits::default(),
            is_mute: None,
        }
    }
}

/// 绑定一次 Run 的进程内输入。克隆后共享实例快照和该 Run 的取消信号。
#[derive(Clone, Debug)]
pub struct LoopInput {
    pub runtime_id: RuntimeId,
    pub session_id: SessionId,
    pub agent_instance_id: AgentInstanceId,
    pub submission_id: SubmissionId,
    pub run_id: RunId,
    pub prompt: Prompt,
    /// 本次输入由 Runtime 自己产生（任务通知），不是用户发起的话。
    ///
    /// 写入会话时放进 `Message.is_mute`：消息照常落盘，但会话服务不广播它的消息事件。
    /// 可选：`None` 与 `Some(false)` 等价，都表示用户输入；Runtime 只在自己产生的输入上
    /// 给出 `Some(true)`。
    pub is_mute: Option<bool>,
    /// 同代次各 Run 共享该不可变快照。
    pub agent_context: Arc<AgentContext>,
    /// 每个新 Run 使用独立令牌，前一次中断不会传给队列中的下一项。
    pub cancellation: CancellationToken,
    /// 本条输入的来源：用户提交，还是某个插件生成。
    pub origin: InputOrigin,
    /// 本次 Run 的限额；未设置的项不施加对应上限。
    pub limits: LoopLimits,
}
impl LoopInput {
    /// 获取同一取消信号的句柄，供等待中的服务协作退出。
    pub fn cancellation_token(&self) -> CancellationToken {
        self.cancellation.clone()
    }
}

/// 受理瞬间的调度状态。排队输入在出队时才分配 RunId。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunDisposition {
    Started { run_id: RunId },
    Queued { position: usize },
}
/// 调用方使用 submission_id 在对应实例上等待终态。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunAgentReceipt {
    /// 即使暂在队列中，也可用此标识等待输入终态。
    pub submission_id: SubmissionId,
    /// 提交所属的实例代次，便于与会话重建区分。
    pub instance_id: AgentInstanceId,
    pub disposition: RunDisposition,
}
/// Runtime 从身份匹配的 Loop 报告提取的运行结果。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunReport {
    pub run_id: RunId,
    pub outcome: LoopOutcome,
    /// 成功结算的助手正文，旧报告反序列化时允许缺省。
    #[serde(default)]
    pub reply: Option<String>,
    /// 预算耗尽或扩展请求停止等原因从 Loop 原样传递。
    pub stop_reason: Option<super::StopReason>,
    /// 该 Run 实际结算的 Turn 数。
    pub turn_count: usize,
    pub usage: UsageSummary,
    /// 这次 Run 的输入写入会话后得到的消息标识（会话消息的 `uuid`）；没有会话服务或写入失败时为空。
    ///
    /// 监听器用它从会话里定位这次 Run 的消息。
    #[serde(default)]
    pub first_message_id: Option<String>,
    /// 清理已完成、允许释放且无清理错误时为真。
    pub safe_exit: bool,
    pub errors: Vec<super::LoopError>,
}
/// 每个已受理输入都有终态，包括从未进入 Loop 的输入。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubmissionOutcome {
    Executed(RunReport),
    CancelledBeforeStart,
    NotProcessed(NotProcessedReason),
}
/// 说明输入为何没有执行；前一 Run 失败时携带其标识和原始错误。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotProcessedReason {
    Failed {
        run_id: RunId,
        errors: Vec<super::LoopError>,
    },
    StartFailed,
    Faulted,
    Closing,
}
/// 宿主持久 Turn 在实例活动槽内执行后交给调度层的业务结算结果。
///
/// 该结构只描述业务执行本身；`LoopReport` 的归属标识与清理结果由 Runtime 补全。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistentTurnReport {
    /// 持久化、审批等待、协作中断和失败的运行结果。
    pub outcome: LoopOutcome,
    /// 已持久提交的助手正文。
    pub reply: Option<String>,
    /// 应用执行器可以确认的本次用量。
    pub usage: UsageSummary,
}

/// 按提交标识交付的终态，记录执行结果和用户取消请求。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubmissionReport {
    pub submission_id: SubmissionId,
    /// 输入在队列中直接结算时为空；已占用活动槽的输入具有标识。
    pub run_id: Option<RunId>,
    pub outcome: SubmissionOutcome,
    /// 显式 abort 请求的受理事实，与最终执行结果分开记录。
    pub abort_requested: bool,
    pub errors: Vec<AgentError>,
}

/// 取消请求的受理结果。运行是否结束仍由最终报告确认。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AbortDisposition {
    Accepted,
    AlreadyInterrupting,
    NotRunning,
    StaleRun,
}
/// 返回本次取消所观察到的实例和活动 Run，便于判断目标是否已轮换。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbortReceipt {
    pub instance_id: AgentInstanceId,
    pub run_id: Option<RunId>,
    pub disposition: AbortDisposition,
}

/// Agent 实例的原始状态。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentStatus {
    Creating,
    Running,
    Pending,
    Aborting,
    Idle,
    Disposing,
    Disposed,
}
/// 对外呈现的会话状态。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VisibilityStatus {
    Idle,
    Busy,
    /// 等待用户回复或审批（`ask` 已发出、`reply` 尚未到达）。
    RequiresAction,
}
/// 状态机保存的状态：对外 status（派生）、Loop 状态与 Agent 原始状态。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentState {
    /// 对外呈现的 idle / busy / requires_action，由实例事实与 Run/Loop 动态计算。
    pub status: VisibilityStatus,
    /// 来自 LoopHandle::status()。
    pub loop_status: LoopStatus,
    /// Agent 实例自身状态。
    pub agent_status: AgentStatus,
}
/// 对外查询返回结构：只含身份、查询时刻的 AgentState 与受理时冻结的交互式语义。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSnapshot {
    pub identity: AgentIdentity,
    pub agent_state: AgentState,
    /// 受理时解析出的交互式语义；旧快照没有该字段时按 `true` 解析。
    #[serde(default = "default_interactive")]
    pub interactive: bool,
}

/// 控制整个 Runtime 的受理门禁，开始关闭后拒绝新输入。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuntimeLifecycle {
    Open,
    Closing,
    Closed,
}
/// Graceful 排空已受理输入；AbortActive 取消活动 Run 并结算排队输入。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShutdownMode {
    Graceful,
    AbortActive,
}

/// 实例上限、排队容量、等待时限及终态保留策略。
#[derive(Clone, Debug)]
pub struct RuntimeConfig {
    /// 同一 Runtime 可同时占用的会话条目，上限包含正在创建的实例。
    pub max_instances: usize,
    /// 每个实例可排队的输入数，另有一个正在运行的位置。
    pub max_pending_inputs: usize,
    /// 会话准备操作可等待的最长时间。
    pub creation_timeout: Duration,
    /// 关闭时等待 worker 退出的时限，超时后可继续等待原 worker。
    pub drain_timeout: Duration,
    /// 已完成报告可供后续查询的最长时间。
    pub outcome_retention: Duration,
    /// 每个实例最多缓存的已完成报告数。
    pub outcome_capacity: usize,
    pub default_model: ModelRef,
    pub default_tool_policy: ToolPolicy,
}
impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            max_instances: 128,
            max_pending_inputs: 64,
            creation_timeout: Duration::from_secs(30),
            drain_timeout: Duration::from_secs(30),
            outcome_retention: Duration::from_secs(3600),
            outcome_capacity: 1024,
            // 部署默认模型不绑定提供方：留给模型接入层按作用域唯一匹配解析。
            default_model: ModelRef {
                model: "default".to_owned(),
                ..ModelRef::default()
            },
            default_tool_policy: ToolPolicy::default(),
        }
    }
}

/// 调度、会话、代次及等待错误，调用方可按稳定错误码分类。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
pub enum AgentError {
    #[error("invalid agent request")]
    InvalidInput,
    #[error("invalid runtime configuration")]
    ConfigError,
    #[error("agent instance not found")]
    NotFound,
    #[error("agent instance is closing")]
    Closing,
    #[error("agent instance was closed during creation")]
    ClosingDuringCreation,
    #[error("agent instance was disposed")]
    Disposed,
    #[error("runtime is closing or closed")]
    RuntimeClosed,
    #[error("instance limit reached")]
    InstanceLimit,
    #[error("pending input queue full")]
    QueueFull,
    #[error("session preparation timed out")]
    CreationTimeout,
    #[error("session preparation was interrupted")]
    CreationInterrupted,
    #[error("worker task failed")]
    WorkerFaulted,
    #[error("agent instance faulted")]
    InstanceFaulted,
    #[error("loop creation failed")]
    LoopCreateFailed,
    #[error("session service unavailable")]
    SessionUnavailable,
    #[error("session load failed")]
    SessionLoadFailed,
    #[error("session creation failed")]
    SessionCreateFailed,
    #[error("session does not exist")]
    SessionNotFound,
    #[error("agent options conflict")]
    AgentOptionsConflict,
    #[error("stale instance generation")]
    StaleInstance,
    #[error("loop report identity mismatch")]
    StaleReport,
    #[error("worker cleanup timed out")]
    CleanupTimeout,
    #[error("outcome expired")]
    ReportExpired,
    #[error("unknown identity")]
    UnknownId,
    #[error("run cancelled before start")]
    CancelledBeforeStart,
}
impl AgentError {
    /// 提供给传输适配器和诊断系统的稳定标识。
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "agent.runtime.invalid_input",
            Self::ConfigError => "agent.runtime.config_error",
            Self::NotFound => "agent.runtime.instance_not_found",
            Self::Closing | Self::ClosingDuringCreation => "agent.runtime.instance_closing",
            Self::Disposed => "agent.runtime.disposed",
            Self::RuntimeClosed => "agent.runtime.shutting_down",
            Self::InstanceLimit => "agent.runtime.instance_limit",
            Self::QueueFull => "agent.runtime.queue_full",
            Self::CreationTimeout => "agent.runtime.creation_timeout",
            Self::CreationInterrupted => "agent.runtime.creation_interrupted",
            Self::WorkerFaulted => "agent.runtime.worker_faulted",
            Self::InstanceFaulted => "agent.runtime.instance_faulted",
            Self::LoopCreateFailed => "agent.runtime.loop_create_failed",
            Self::SessionUnavailable => "agent.runtime.session_unavailable",
            Self::SessionLoadFailed => "agent.runtime.session_load_failed",
            Self::SessionCreateFailed => "agent.runtime.session_create_failed",
            Self::SessionNotFound => "agent.runtime.session_not_found",
            Self::AgentOptionsConflict => "agent.runtime.options_conflict",
            Self::StaleInstance => "agent.runtime.stale_instance",
            Self::StaleReport => "agent.runtime.stale_report",
            Self::CleanupTimeout => "agent.runtime.cleanup_timeout",
            Self::ReportExpired => "agent.runtime.report_expired",
            Self::UnknownId => "agent.runtime.unknown_id",
            Self::CancelledBeforeStart => "agent.runtime.cancelled_before_start",
        }
    }
}
impl AgentContext {
    /// 复制实例定位信息，供报告或外部组件进行代次校验。
    pub fn identity(&self) -> AgentIdentity {
        self.identity.clone()
    }
}

/// 交互式语义的缺省值：来源没有给出、或旧数据没有保存该字段时按交互式处理。
fn default_interactive() -> bool {
    true
}
impl Default for AgentContext {
    /// 空快照：除交互式语义取缺省值外，其余字段都是未声明状态。
    fn default() -> Self {
        Self {
            identity: AgentIdentity::default(),
            generation: 0,
            agent_id: AgentId::default(),
            parent_agent_id: None,
            agent_name: String::new(),
            agent_type: String::new(),
            mode: None,
            agent_kind: None,
            system_prompt: String::new(),
            extras: None,
            source: None,
            interactive: default_interactive(),
            presenter: AgentPresenter::default(),
        }
    }
}

/// 按受理时的会话位置与配置装配一个实例身份。
///
/// 这是身份的**唯一**装配点：寻址与归属的取值规则集中在这里，v2 Runtime 与内核门面不各自
/// 推导。继承位置由调用方给出（运行时按会话树查到），因此本函数不做任何查询。
///
/// 取值规则：
/// - `session_id` 取实例自己的会话；
/// - `main_session_id` / `main_agent_id` 取调用方给出的根，缺省时等于实例自己（该实例就是根）；
/// - `parent_session_id` / `parent_agent_id` 原样取调用方给出的父级，根代理为 `None`。
pub fn identity_for_instance(
    runtime_id: RuntimeId,
    agent_instance_id: AgentInstanceId,
    session_id: &SessionId,
    lineage: InstanceLineage,
    options: &AgentOptions,
) -> AgentIdentity {
    AgentIdentity {
        runtime_id,
        agent_instance_id,
        agent_id: identity_agent_id(&options.agent_id),
        agent_name: options.agent_name.clone(),
        agent_type: options.agent_type.clone(),
        source: (!options.source.is_empty()).then(|| options.source.clone()),
        session_id: session_id.clone(),
        main_session_id: lineage
            .main_session_id
            .unwrap_or_else(|| session_id.clone()),
        parent_session_id: lineage.parent_session_id,
        main_agent_id: lineage
            .main_agent_id
            .clone()
            .unwrap_or_else(|| identity_agent_id(&options.agent_id)),
        parent_agent_id: options.parent_agent_id.as_ref().map(identity_agent_id),
    }
}

/// 一个实例在继承结构里的位置：父会话与根。
///
/// 由运行时按会话树查到后交给 [`identity_for_instance`]；`None` 表示"未声明"，装配时按
/// "该实例自己就是根"处理。字段类型是身份契约的会话/代理标识，与身份保持同一套类型。
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct InstanceLineage {
    /// 父代理实例的会话标识；根代理为 `None`。
    pub parent_session_id: Option<SessionId>,
    /// 主会话标识；`None` 表示该实例自己就是根。
    pub main_session_id: Option<SessionId>,
    /// 根节点的代理标识；`None` 表示该实例自己就是根。
    pub main_agent_id: Option<core_contracts::AgentId>,
}

/// 执行域的代理标识 → 身份契约的代理标识：只换类型，不改值。
///
/// 两套 `AgentId` 都是不透明字符串，转换函数刻意保持私有，使"类型不同但值相同"这个事实
/// 只有一个表达点。
fn identity_agent_id(agent_id: &AgentId) -> core_contracts::AgentId {
    core_contracts::AgentId::new(agent_id.as_str().to_owned())
}
