//! 三个执行阶段的输入、输出与错误数据。
use super::{AgentContext, LoopTurn, RunId, UsageSummary};
use serde::{Deserialize, Serialize};

/// 装配模型输入所需的用户消息、实例配置与本 Run 已完成轮次。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ContextAssemblyInput {
    pub run_id: RunId,
    /// 此前已结算的 Turn，按执行顺序排列。
    #[serde(default)]
    pub history: Vec<LoopTurn>,
    pub prompt: super::Prompt,
    pub context: AgentContext,
}
/// 交给模型阶段的消息序列和装配消耗。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContextAssemblyOutput {
    /// 下一阶段按此顺序向模型提供消息。
    pub messages: Vec<core_contracts::KernelMessage>,
    pub usage: UsageSummary,
}
/// 区分协作取消和上下文装配失败。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ContextAssemblyError {
    Cancelled,
    Failed(String),
}

/// 上下文装配后的有序消息和本次调用使用的模型配置。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelRequestInput {
    pub run_id: RunId,
    /// 保留消息角色和顺序，供提供方映射到自己的请求格式。
    pub messages: Vec<core_contracts::KernelMessage>,
    pub context: AgentContext,
}
/// 返回模型回复、解析出的工具调用和提供方确认的使用量。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelRequestOutput {
    /// 适配器实际发送请求后置位；空实现可返回未提交。
    #[serde(default)]
    pub submitted: bool,
    /// 提供方无法给出完整用量时置位，以便引擎阻止未知预算下的后续请求。
    #[serde(default)]
    pub usage_unknown: bool,
    pub response: String,
    /// 模型返回的调用顺序作为工具批次和结果的索引。
    pub tool_calls: Vec<String>,
    pub usage: UsageSummary,
}
/// 模型适配器的失败分类，供引擎判定是否允许续推处理。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ModelRequestError {
    Cancelled,
    ContextLimitExceeded(String),
    Transient(String),
    InvalidRequest(String),
    Failed(String),
}

/// 待提交给工具适配器的一批调用，各位置对应模型输出的原始顺序。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolExecutionInput {
    pub run_id: RunId,
    pub tool_calls: Vec<String>,
}
/// 每个输入槽位须有一个同位置的结果，包含失败、跳过等终态。
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ToolExecutionOutput {
    /// 结果数必须与提交的调用数相等。
    pub results: Vec<ToolResult>,
    pub usage: UsageSummary,
}
/// 工具适配器的批次级错误，单个调用的结果放入 ToolResult。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ToolExecutionError {
    Cancelled,
    Failed(String),
}

/// 失败时仍携带是否已提交及已知用量，供 Finalize 结算。
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelRequestFailure {
    pub error: ModelRequestError,
    /// 用于区分提供方收取请求后的失败与本地提交前校验失败。
    pub submitted: bool,
    /// 已提交且用量未知时为 None，避免按零用量继续推理。
    pub usage: Option<UsageSummary>,
}
impl ModelRequestFailure {
    /// 标记请求尚未提交的失败，不计入逻辑模型请求次数。
    pub fn before_submit(error: ModelRequestError) -> Self {
        Self {
            error,
            submitted: false,
            usage: None,
        }
    }
}
/// 工具正常返回时产出的完整结果。
///
/// `is_error` 是工具自己判定的业务错误（例如命令以非零退出码结束），
/// 与调用是否执行完成是两回事。`structured` 是工具给出的结构化数据，
/// `truncated` 说明输出是否因超出上限被截断。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolResultData {
    pub content: String,
    pub structured: Option<serde_json::Value>,
    pub truncated: bool,
    pub is_error: bool,
}
impl From<String> for ToolResultData {
    /// 纯文本成功结果：没有结构化数据，未截断，也不是业务错误。
    fn from(content: String) -> Self {
        Self {
            content,
            structured: None,
            truncated: false,
            is_error: false,
        }
    }
}
impl From<&str> for ToolResultData {
    fn from(content: &str) -> Self {
        Self::from(content.to_owned())
    }
}
/// 工具调用未能完成时，运行时报告的错误类别。
///
/// `Cancelled` 单独占一个 [`ToolResult`] 变体，不在这里出现。
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ToolFailureKind {
    /// 调用没有通过访问控制或参数校验，工具体没有启动。
    Rejected,
    /// 工具体已经启动，但没有在时限内结束。
    Timeout,
    /// 工具体已经启动，执行过程中出错。
    Execution,
    /// 运行时无法受理或完成这次调用，与工具本身无关。
    Unavailable,
}
/// 对应一个工具调用的结果；OutcomeUnknown 表示无法确认副作用是否发生。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ToolResult {
    Completed(ToolResultData),
    Failed {
        kind: ToolFailureKind,
        detail: String,
    },
    /// 调用被拒绝，工具体没有启动。`code` 是拒绝方给出的稳定标识，
    /// 例如 `policy_denied`、`file_access_denied`。
    Rejected {
        reason: String,
        code: Option<String>,
    },
    Cancelled,
    Skipped,
    OutcomeUnknown,
}
