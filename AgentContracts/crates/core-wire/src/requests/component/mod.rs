#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ComponentCheckQuery {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[doc = "按组件类型过滤，不传返回全部"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum ComponentListQueryType {
    #[serde(rename = "skill")]
    Skill,
    #[serde(rename = "command")]
    Command,
    #[serde(rename = "mcp")]
    Mcp,
    #[serde(rename = "agent")]
    Agent,
    #[serde(rename = "plugin")]
    Plugin,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ComponentListQuery {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
    #[doc = "按组件类型过滤，不传返回全部"]
    #[serde(
        rename = "type",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub field_type: Option<ComponentListQueryType>,
    #[doc = "按禁用状态过滤：true=只返回禁用的，false=只返回启用的，不传=全部"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub disabled: Option<bool>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ComponentInstallQuery {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[doc = "组件类型（skill/command/mcp/agent/plugin）"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum ComponentInstallBodyActionsItemType {
    #[serde(rename = "skill")]
    Skill,
    #[serde(rename = "command")]
    Command,
    #[serde(rename = "mcp")]
    Mcp,
    #[serde(rename = "agent")]
    Agent,
    #[serde(rename = "plugin")]
    Plugin,
}

#[doc = "安装作用域"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum ComponentInstallBodyActionsItemScope {
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "user")]
    User,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ComponentInstallBodyActionsItem {
    #[doc = "组件名称"]
    #[schemars(extend("minLength" = 1))]
    pub name: String,
    #[doc = "组件类型（skill/command/mcp/agent/plugin）"]
    #[serde(rename = "type")]
    pub field_type: ComponentInstallBodyActionsItemType,
    #[doc = "安装作用域"]
    pub scope: ComponentInstallBodyActionsItemScope,
    #[doc = "目标版本（由 resolveTargetVersion 计算得出）"]
    #[schemars(extend("minLength" = 1))]
    pub version: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(inline)]
pub struct ComponentInstallBody {
    #[doc = "要执行的安装动作列表，至少 1 个"]
    #[schemars(extend("minItems" = 1))]
    pub actions: Vec<ComponentInstallBodyActionsItem>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ComponentEnableQuery {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[doc = "组件类型（skill/command/mcp/agent/plugin）"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum ComponentEnableBodyType {
    #[serde(rename = "skill")]
    Skill,
    #[serde(rename = "command")]
    Command,
    #[serde(rename = "mcp")]
    Mcp,
    #[serde(rename = "agent")]
    Agent,
    #[serde(rename = "plugin")]
    Plugin,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(inline)]
pub struct ComponentEnableBody {
    #[doc = "组件名称"]
    #[schemars(extend("minLength" = 1))]
    pub name: String,
    #[doc = "组件类型（skill/command/mcp/agent/plugin）"]
    #[serde(rename = "type")]
    pub field_type: ComponentEnableBodyType,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ComponentDisableQuery {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[doc = "组件类型（skill/command/mcp/agent/plugin）"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum ComponentDisableBodyType {
    #[serde(rename = "skill")]
    Skill,
    #[serde(rename = "command")]
    Command,
    #[serde(rename = "mcp")]
    Mcp,
    #[serde(rename = "agent")]
    Agent,
    #[serde(rename = "plugin")]
    Plugin,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(inline)]
pub struct ComponentDisableBody {
    #[doc = "组件名称"]
    #[schemars(extend("minLength" = 1))]
    pub name: String,
    #[doc = "组件类型（skill/command/mcp/agent/plugin）"]
    #[serde(rename = "type")]
    pub field_type: ComponentDisableBodyType,
}
