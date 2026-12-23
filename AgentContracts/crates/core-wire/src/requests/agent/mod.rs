#[doc = "安装范围，默认 user"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum AgentAddRequestScope {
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
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AgentAddRequest"))]
pub struct AgentAddRequest {
    #[doc = "Agent 标识符，可含 @version 后缀"]
    #[serde(rename = "agentId")]
    #[schemars(extend("minLength" = 1))]
    pub agent_id: String,
    #[doc = "显式版本号（优先于 agentId @version）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub version: Option<String>,
    #[doc = "安装范围，默认 user"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub scope: Option<AgentAddRequestScope>,
    #[doc = "目标工作目录绝对路径（project/local 生效）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[doc = "工作区 ID，间接解析目录（directory 优先）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[doc = "Agent 数据来源，决定 scope 和文件路径"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum AgentDeleteRequestSource {
    #[serde(rename = "userSettings")]
    UserSettings,
    #[serde(rename = "additionalSettings")]
    AdditionalSettings,
    #[serde(rename = "projectSettings")]
    ProjectSettings,
    #[serde(rename = "localSettings")]
    LocalSettings,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AgentDeleteRequest"))]
pub struct AgentDeleteRequest {
    #[doc = "Agent 唯一标识名（文件名不含 .md 后缀）"]
    #[serde(rename = "agentType")]
    #[schemars(extend("minLength" = 1))]
    pub agent_type: String,
    #[doc = "Agent 数据来源，决定 scope 和文件路径"]
    pub source: AgentDeleteRequestSource,
}

#[doc = "写入范围，默认 user"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum AgentCreateRequestScope {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "additional")]
    Additional,
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "local")]
    Local,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AgentCreateRequest"))]
pub struct AgentCreateRequest {
    #[doc = "Agent 唯一标识名（文件名不含 .md 后缀）"]
    #[serde(rename = "agentType")]
    #[schemars(extend("minLength" = 1))]
    pub agent_type: String,
    #[doc = "Agent 用途描述（frontmatter description）"]
    pub description: String,
    #[doc = "Agent system prompt 正文"]
    #[serde(rename = "systemPrompt")]
    pub system_prompt: String,
    #[doc = "工具白名单（省略或 ['*'] 表示允许所有工具）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub tools: Option<Vec<String>>,
    #[doc = "模型名（省略使用默认模型）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub model: Option<String>,
    #[doc = "颜色标识"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub color: Option<String>,
    #[doc = "写入范围，默认 user"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub scope: Option<AgentCreateRequestScope>,
    #[doc = "目标工作目录绝对路径（project/local 生效）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[doc = "工作区 ID，间接解析目录（directory 优先）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[doc = "Agent 数据来源"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum AgentUpdateRequestSource {
    #[serde(rename = "userSettings")]
    UserSettings,
    #[serde(rename = "additionalSettings")]
    AdditionalSettings,
    #[serde(rename = "projectSettings")]
    ProjectSettings,
    #[serde(rename = "localSettings")]
    LocalSettings,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AgentUpdateRequest"))]
pub struct AgentUpdateRequest {
    #[doc = "Agent 唯一标识名"]
    #[serde(rename = "agentType")]
    #[schemars(extend("minLength" = 1))]
    pub agent_type: String,
    #[doc = "Agent 数据来源"]
    pub source: AgentUpdateRequestSource,
    #[doc = "新的用途描述"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub description: Option<String>,
    #[doc = "新的 system prompt 正文"]
    #[serde(
        rename = "systemPrompt",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub system_prompt: Option<String>,
    #[doc = "新的工具白名单"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub tools: Option<Vec<String>>,
    #[doc = "新的模型名"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub model: Option<String>,
    #[doc = "新的颜色标识"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub color: Option<String>,
    #[doc = "目标工作目录绝对路径（project/local 生效）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[doc = "工作区 ID，间接解析目录（directory 优先）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[doc = "POST /agent/add (`agent.add`)."]
pub type AgentAddBody = crate::requests::agent::AgentAddRequest;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AgentDetailPath {
    #[serde(rename = "agentId")]
    pub agent_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AgentDetailQuery {
    #[doc = "目标工作目录绝对路径"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[doc = "工作区 ID，间接解析目录（directory 优先）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct AgentDeleteQuery {
    #[doc = "工作目录路由参数（project scope 时优先使用）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[doc = "工作区路由参数（project scope 时优先使用）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[doc = "POST /agent/delete (`agent.delete`)."]
pub type AgentDeleteBody = crate::requests::agent::AgentDeleteRequest;

#[doc = "POST /agent/create (`agent.create`)."]
pub type AgentCreateBody = crate::requests::agent::AgentCreateRequest;

#[doc = "POST /agent/update (`agent.update`)."]
pub type AgentUpdateBody = crate::requests::agent::AgentUpdateRequest;
