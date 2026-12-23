#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AgentAddResponse"))]
pub struct AgentAddResponse {
    #[doc = "安装是否成功"]
    pub success: bool,
    #[doc = "安装目标文件绝对路径（success=true 时必填）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub path: Option<String>,
    #[doc = "实际安装版本号（success=true 时必填）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub version: Option<String>,
    #[doc = "失败原因（success=false 时必填）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub error: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ResolvedAgentTools"))]
pub struct ResolvedAgentTools {
    #[doc = "是否为通配符（tools 为 undefined 或 [\"*\"] 时 true）"]
    #[serde(rename = "hasWildcard")]
    pub has_wildcard: bool,
    #[doc = "已校验有效的工具列表"]
    #[serde(rename = "validTools")]
    pub valid_tools: Vec<String>,
    #[doc = "声明但未匹配到可用工具的无效工具列表"]
    #[serde(rename = "invalidTools")]
    pub invalid_tools: Vec<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum AgentDetailDataMode {
    #[serde(rename = "subagent")]
    Subagent,
    #[serde(rename = "primary")]
    Primary,
    #[serde(rename = "all")]
    All,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub struct AgentDetailDataModel {
    #[serde(rename = "modelID")]
    pub model_id: String,
    #[serde(rename = "providerID")]
    pub provider_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum AgentDetailDataSource {
    #[serde(rename = "built-in")]
    BuiltIn,
    #[serde(rename = "plugin")]
    Plugin,
    #[serde(rename = "userSettings")]
    UserSettings,
    #[serde(rename = "additionalSettings")]
    AdditionalSettings,
    #[serde(rename = "projectSettings")]
    ProjectSettings,
    #[serde(rename = "localSettings")]
    LocalSettings,
    #[serde(rename = "flagSettings")]
    FlagSettings,
    #[serde(rename = "claude")]
    Claude,
    #[serde(rename = "agents")]
    Agents,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum AgentDetailDataMemory {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "local")]
    Local,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AgentDetailData"))]
pub struct AgentDetailData {
    pub name: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub description: Option<String>,
    pub mode: AgentDetailDataMode,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub native: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub hidden: Option<bool>,
    #[serde(
        rename = "topP",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub top_p: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub temperature: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub color: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(with = "crate::responses::session::PermissionRulesetSchema")]
    pub permission: Option<crate::responses::session::PermissionRuleset>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub model: Option<AgentDetailDataModel>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub variant: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub prompt: Option<String>,
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    #[schemars(transform = crate::openapi_support::open_properties)]
    pub options: ::std::collections::BTreeMap<String, ::serde_json::Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub steps: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub source: Option<AgentDetailDataSource>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub tools: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub skills: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub filename: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub version: Option<String>,
    #[serde(
        rename = "permissionMode",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub permission_mode: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub memory: Option<AgentDetailDataMemory>,
    #[doc = "完整 system prompt 正文（built-in 为空字符串）"]
    #[serde(rename = "systemPrompt")]
    pub system_prompt: String,
    #[doc = "Agent 文件相对路径（built-in→Built-in，plugin→Plugin: <name>，flagSettings→CLI argument，其他→相对路径）"]
    #[serde(rename = "filePath")]
    pub file_path: String,
    #[doc = "Agent hook 定义"]
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    #[schemars(transform = crate::openapi_support::open_properties)]
    pub hooks: ::std::collections::BTreeMap<String, ::serde_json::Value>,
    #[doc = "工具白名单解析结果"]
    #[serde(rename = "resolvedTools")]
    pub resolved_tools: crate::responses::agent::ResolvedAgentTools,
    #[doc = "工具黑名单（未声明时为空数组）"]
    #[serde(rename = "disallowedTools")]
    pub disallowed_tools: Vec<String>,
    #[doc = "模型显示文本"]
    #[serde(rename = "modelDisplay")]
    pub model_display: String,
    #[doc = "推理强度（未声明时为空字符串）"]
    pub effort: String,
    #[doc = "隔离模式（对应 BaseAgentDefinition.isolation）"]
    pub isolation: String,
    #[doc = "初始 prompt（未声明时为空字符串）"]
    #[serde(rename = "initialPrompt")]
    pub initial_prompt: String,
    #[doc = "文件所在目录绝对路径"]
    #[serde(rename = "baseDir")]
    pub base_dir: String,
    #[doc = "Agent MCP 服务器配置"]
    #[serde(rename = "mcpServers")]
    #[schemars(transform = crate::openapi_support::unrestricted_object_items)]
    pub mcp_servers: Vec<::std::collections::BTreeMap<String, ::serde_json::Value>>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AgentDetailResponse"))]
pub struct AgentDetailResponse {
    #[doc = "查询是否成功，HTTP 200 时始终为 true"]
    pub success: bool,
    #[doc = "结果描述文本"]
    pub message: String,
    #[doc = "Agent 详情数据"]
    pub data: crate::responses::agent::AgentDetailData,
}

#[doc = "被删除 Agent 的来源"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum AgentDeleteResponseSource {
    #[serde(rename = "userSettings")]
    UserSettings,
    #[serde(rename = "additionalSettings")]
    AdditionalSettings,
    #[serde(rename = "projectSettings")]
    ProjectSettings,
    #[serde(rename = "localSettings")]
    LocalSettings,
}

#[doc = "计算后的 disabled 写入作用域"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum AgentDeleteResponseScope {
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "user")]
    User,
    #[serde(rename = "additional")]
    Additional,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AgentDeleteResponse"))]
pub struct AgentDeleteResponse {
    #[doc = "固定 true（HTTP 200 响应包装）"]
    pub success: bool,
    #[doc = "被删除的 Agent 唯一标识名"]
    #[serde(rename = "agentType")]
    pub agent_type: String,
    #[doc = "被删除 Agent 的来源"]
    pub source: AgentDeleteResponseSource,
    #[doc = "被删除的 .md 文件绝对路径；ENOENT 时不存在"]
    #[serde(
        rename = "filePath",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub file_path: Option<String>,
    #[doc = "文件是否成功物理删除（ENOENT 静默忽略时仍为 true）"]
    #[serde(rename = "fileDeleted")]
    pub file_deleted: bool,
    #[doc = "installed.json 是否成功写入 disabled 标记（best-effort）"]
    #[serde(rename = "disabledWritten")]
    pub disabled_written: bool,
    #[doc = "计算后的 disabled 写入作用域"]
    pub scope: AgentDeleteResponseScope,
    #[doc = "解析出的 Git 根目录（project scope 时使用）"]
    #[serde(
        rename = "gitRoot",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub git_root: Option<Option<String>>,
    #[doc = "installed.json 绝对路径；ENOENT 或 stub 时 null"]
    #[serde(
        rename = "installedFilePath",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub installed_file_path: Option<Option<String>>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AgentCreateResponse"))]
pub struct AgentCreateResponse {
    #[doc = "创建是否成功"]
    pub success: bool,
    #[doc = "创建的 Agent 唯一标识名"]
    #[serde(rename = "agentType")]
    pub agent_type: String,
    #[doc = "创建的 .md 文件绝对路径（success=true 时必填）"]
    #[serde(
        rename = "filePath",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub file_path: Option<String>,
    #[doc = "失败原因（success=false 时必填）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub error: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AgentUpdateResponse"))]
pub struct AgentUpdateResponse {
    #[doc = "更新是否成功"]
    pub success: bool,
    #[doc = "更新的 Agent 唯一标识名"]
    #[serde(rename = "agentType")]
    pub agent_type: String,
    #[doc = "更新的 .md 文件绝对路径"]
    #[serde(
        rename = "filePath",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub file_path: Option<String>,
    #[doc = "失败原因"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub error: Option<String>,
}

#[doc = "POST /agent/add (`agent.add`). 200 application/json. 安装结果（成功或失败均返回 200）"]
pub type AgentAddResponse200 = crate::responses::agent::AgentAddResponse;

#[doc = "GET /agent/{agentId}/detail (`agent.detail`). 200 application/json. Agent 详情"]
pub type AgentDetailResponse200 = crate::responses::agent::AgentDetailResponse;

#[doc = "POST /agent/delete (`agent.delete`). 200 application/json. Agent deletion result with fileDeleted and disabledWritten status"]
pub type AgentDeleteResponse200 = crate::responses::agent::AgentDeleteResponse;

#[doc = "POST /agent/create (`agent.create`). 200 application/json. Agent creation result with filePath"]
pub type AgentCreateResponse200 = crate::responses::agent::AgentCreateResponse;

#[doc = "POST /agent/update (`agent.update`). 200 application/json. Agent update result with filePath"]
pub type AgentUpdateResponse200 = crate::responses::agent::AgentUpdateResponse;
