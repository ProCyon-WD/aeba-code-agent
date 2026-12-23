//! context-token-meter 的数据结构与错误类型。

use crate::session::MessageId;
use core_contracts::ModelRef;
use model_access_contracts::inference::ToolSchema;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorSource {
    ApiUsage,
    Rough,
}

#[derive(Clone, Debug)]
pub struct EstimateAnchor {
    pub source: AnchorSource,
    pub base_tokens: u64,
    pub message_id: Option<MessageId>,
    pub index: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct EstimateBreakdown {
    pub anchor: EstimateAnchor,
    pub appended_rough_tokens: u64,
    pub total_tokens: u64,
    pub fallback: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TokenEstimate {
    pub tokens: u64,
    pub estimator_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MeterError {
    AlreadyRegistered,
    EstimateFailed(String),
}

/// 单条 API 响应的规范化 token 用量。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedTokenUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_creation_input_tokens: u64,
    pub cache_read_input_tokens: u64,
}

pub type CurrentUsage = NormalizedTokenUsage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageLookupError {
    NoAnchor,
    SessionNotFound,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CountTokensError {
    ApiUnavailable,
    Vertex(String),
    Network(String),
}

#[derive(Clone, Debug, Serialize)]
pub struct AgentTokenDetail {
    pub agent_type: String,
    pub tokens: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct AgentTokens {
    pub total_tokens: u64,
    pub agents: Vec<AgentTokenDetail>,
}

#[derive(Clone, Debug, Serialize)]
pub struct McpToolTokenDetail {
    pub name: String,
    pub tokens: u64,
    pub is_loaded: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ToolTokens {
    pub builtin_tokens: u64,
    pub deferred_tokens: u64,
    pub mcp_tokens: u64,
    pub mcp_tools: Vec<McpToolTokenDetail>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MemoryFileTokenDetail {
    pub path: String,
    pub r#type: String,
    pub tokens: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct MemoryTokens {
    pub total_tokens: u64,
    pub files: Vec<MemoryFileTokenDetail>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SkillTokenDetail {
    pub name: String,
    pub tokens: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct SkillTokens {
    pub tokens: u64,
    pub total_skills: u32,
    pub skill_info: Vec<SkillTokenDetail>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DuplicateFileRead {
    pub count: u32,
    pub tokens: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct TokenStats {
    pub tool_requests: HashMap<String, u64>,
    pub tool_results: HashMap<String, u64>,
    pub human_messages: u64,
    pub assistant_messages: u64,
    pub attachments: HashMap<String, u32>,
    pub duplicate_file_reads: HashMap<String, DuplicateFileRead>,
    pub total: u64,
}

#[derive(Clone, Debug)]
pub struct AgentDefinition {
    pub agent_type: String,
    pub system_prompt: String,
    pub is_builtin: bool,
}

#[derive(Clone, Debug, Default)]
pub struct AgentDefinitionsResult {
    pub agents: Vec<AgentDefinition>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PermissionMode {
    AcceptEdits,
    BypassPermissions,
    Default,
    DontAsk,
    Plan,
    Auto,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextWindowLimits {
    pub context_window: u64,
    pub max_input: u64,
    pub max_output: u64,
}

/// `/context` 深度统计的分类项（设计 §2008-2036）：每个分类单独计量。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TokenCategory {
    SystemPrompt,
    Tools,
    Memory,
    Skill,
    Agents,
    Messages,
}

/// 分类计量与明细查询的组装选项：模型、工具清单与会话工作目录。
#[derive(Clone, Debug)]
pub struct CategoryOpts {
    pub model: ModelRef,
    pub tools: Vec<ToolSchema>,
    pub cwd: Option<String>,
}

/// `/context` 报告透出的四类明细（设计 §2008-2036）：
/// 记忆文件逐文件、MCP 工具（仅已加载项）、自定义 agent、skill。
#[derive(Clone, Debug, Default)]
pub struct TokenDetails {
    pub memory_files: Vec<MemoryFileTokenDetail>,
    pub mcp_tools: Vec<McpToolTokenDetail>,
    pub agents: Vec<AgentTokenDetail>,
    pub skill_info: Vec<SkillTokenDetail>,
}
