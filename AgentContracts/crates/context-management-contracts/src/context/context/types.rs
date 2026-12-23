//! context 的请求快照与读取错误。

use super::super::context_token_meter::{
    AgentTokenDetail, McpToolTokenDetail, MemoryFileTokenDetail, NormalizedTokenUsage,
    SkillTokenDetail,
};
use crate::SessionId;
use crate::session::MessageRevision;
use agent_runtime_contracts::execution_and_scheduling::runtime::AgentIdentity;
use core_contracts::ModelRef;
use model_access_contracts::inference::{AdapterMessage, SystemBlock, ToolSchema};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 提供请求快照及用量查询的上下文句柄。
pub type ContextContext = Arc<dyn super::ContextContextApi>;

/// 当前修订的有效消息、系统提示段和工具清单。
#[derive(Clone, Debug)]
pub struct RequestContext {
    pub session_id: SessionId,
    pub revision: MessageRevision,
    pub model: ModelRef,
    pub query_source: QuerySource,
    pub system: Vec<SystemBlock>,
    pub messages: Vec<AdapterMessage>,
    pub tools: Vec<ToolSchema>,
}

/// 仅对当次请求生效的覆盖项：不登记、不落盘，下一次请求不携带即回到默认组装。
///
/// 覆盖在 `pre/context` 之后、`post/context` 之前应用；`override` 与 `append` 同时给出时
/// 先整体替换再追加。系统提示使用 [`SystemBlock`] 以保留缓存标记，消息使用模型适配器格式。
#[derive(Clone, Debug, Default)]
pub struct RequestContextOption {
    /// 本次请求所属的代理实例；工具清单按该实例的策略过滤。
    ///
    /// None 表示不针对实例（统计、压缩等），按会话级可见性返回清单。
    pub agent: Option<AgentIdentity>,
    /// 整体替换组装出的系统提示段。
    pub system_override: Option<Vec<SystemBlock>>,
    /// 追加到系统提示段末尾。
    pub system_append: Vec<SystemBlock>,
    /// 整体替换本次请求的工具清单。
    pub tools_override: Option<Vec<ToolSchema>>,
    /// 追加到本次请求的工具清单末尾。
    pub tools_append: Vec<ToolSchema>,
    /// 整体替换转换后的模型消息。
    pub message_override: Option<Vec<AdapterMessage>>,
    /// 追加到模型消息末尾。
    pub message_append: Vec<AdapterMessage>,
}

/// 本次请求的来源标签（主线程 / 子代理 / compact 等）。
///
/// 它只是上下文域内部的分段缓存与递归保护口径，不参与模型或工具语义；订阅方自行解释。
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct QuerySource(pub String);

/// 单个上下文分类的估算结果。
#[derive(Clone, Debug, Serialize)]
pub struct CategoryItem {
    pub name: String,
    pub tokens: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_deferred: Option<bool>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct MessageBreakdown {
    pub tool_call_tokens: u64,
    pub tool_result_tokens: u64,
    pub attachment_tokens: u64,
    pub assistant_message_tokens: u64,
    pub user_message_tokens: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct ContextData {
    pub categories: Vec<CategoryItem>,
    pub total_tokens: u64,
    pub max_tokens: u64,
    pub percentage: u32,
    /// 自动压缩阈值。
    // TODO(design): 归属 compact-auto；context 不再计算，`None` 表示由 compact-auto 的接口提供。
    pub auto_compact_threshold: Option<u64>,
    pub message_breakdown: MessageBreakdown,
    pub api_usage: NormalizedTokenUsage,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub memory_files: Vec<MemoryFileTokenDetail>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub mcp_tools: Vec<McpToolTokenDetail>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub agents: Vec<AgentTokenDetail>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub skill_info: Vec<SkillTokenDetail>,
}

#[derive(Clone, Debug)]
pub enum ViewError {
    SessionAlreadyExists,
    SessionNotFound,
    InvalidRevision,
    Internal(String),
}
