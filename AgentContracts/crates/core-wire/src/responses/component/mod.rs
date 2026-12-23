#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ComponentType"))]
pub enum ComponentType {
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
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/InstallAction"))]
pub enum InstallAction {
    #[serde(rename = "install")]
    Install,
    #[serde(rename = "upgrade")]
    Upgrade,
    #[serde(rename = "downgrade")]
    Downgrade,
    #[serde(rename = "none")]
    None,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ComponentInstallSuccess"))]
pub struct ComponentInstallSuccess {
    #[doc = "组件名称"]
    pub name: String,
    #[doc = "组件类型"]
    #[serde(rename = "type")]
    pub field_type: crate::responses::component::ComponentType,
    #[doc = "已安装版本"]
    pub version: String,
    #[doc = "安装动作"]
    pub action: crate::responses::component::InstallAction,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ComponentInstallFailure"))]
pub struct ComponentInstallFailure {
    #[doc = "组件名称"]
    pub name: String,
    #[doc = "组件类型"]
    #[serde(rename = "type")]
    pub field_type: crate::responses::component::ComponentType,
    #[doc = "失败原因"]
    pub error: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ComponentAction"))]
pub struct ComponentAction {
    #[doc = "组件名称"]
    pub name: String,
    #[doc = "组件类型"]
    #[serde(rename = "type")]
    pub field_type: crate::responses::component::ComponentType,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/InnerInstallSuccess"))]
pub struct InnerInstallSuccess {
    #[doc = "组件名称"]
    pub name: String,
    #[doc = "组件类型"]
    #[serde(rename = "type")]
    pub field_type: crate::responses::component::ComponentType,
    #[doc = "已安装版本"]
    pub version: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/InnerInstallFailure"))]
pub struct InnerInstallFailure {
    #[doc = "组件名称"]
    pub name: String,
    #[doc = "组件类型"]
    #[serde(rename = "type")]
    pub field_type: crate::responses::component::ComponentType,
    #[doc = "失败原因"]
    pub error: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/InnerExtensionResult"))]
pub struct InnerExtensionResult {
    #[doc = "内置扩展安装成功列表"]
    pub successes: Vec<crate::responses::component::InnerInstallSuccess>,
    #[doc = "内置扩展安装失败列表"]
    pub failures: Vec<crate::responses::component::InnerInstallFailure>,
    #[doc = "被跳过的内置扩展数量"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub skipped: f64,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ComponentCheckResponse"))]
pub struct ComponentCheckResponse {
    #[doc = "所有安装成功的组件（market-deps + inner-deps）"]
    pub successes: Vec<crate::responses::component::ComponentInstallSuccess>,
    #[doc = "所有安装失败的组件（market-deps + inner-deps）"]
    pub failures: Vec<crate::responses::component::ComponentInstallFailure>,
    #[doc = "需要手动安装的 market-deps 扩展"]
    #[serde(rename = "manualActions")]
    pub manual_actions: Vec<crate::responses::component::ComponentAction>,
    #[doc = "自动安装的 market-deps 扩展"]
    #[serde(rename = "autoInstallActions")]
    pub auto_install_actions: Vec<crate::responses::component::ComponentAction>,
    #[doc = "内置扩展安装结果"]
    #[serde(rename = "innerResult")]
    pub inner_result: crate::responses::component::InnerExtensionResult,
}

#[doc = "声明作用域"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum ComponentStatusItemScope {
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "user")]
    User,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ComponentStatusItem"))]
pub struct ComponentStatusItem {
    #[doc = "组件名称"]
    pub name: String,
    #[doc = "组件类型（skill/command/mcp/agent/plugin）"]
    #[serde(rename = "type")]
    pub field_type: crate::responses::component::ComponentType,
    #[doc = "声明作用域"]
    pub scope: ComponentStatusItemScope,
    #[doc = "声明来源（inner/user/project）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub source: Option<String>,
    #[doc = "声明的版本约束（如 >=1.0.0），无声明为 null"]
    #[serde(
        rename = "declaredVersion",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub declared_version: Option<String>,
    #[doc = "已安装版本，未安装为 null"]
    #[serde(
        rename = "installedVersion",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub installed_version: Option<String>,
    #[doc = "市场最新版本，无缓存为 null"]
    #[serde(
        rename = "latestVersion",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub latest_version: Option<String>,
    #[doc = "计算出的动作（install/upgrade/downgrade/none）"]
    pub action: crate::responses::component::InstallAction,
    #[doc = "是否被禁用"]
    #[serde(rename = "isDisabled")]
    pub is_disabled: bool,
    #[doc = "该组件类型是否被全局禁用"]
    #[serde(rename = "isTypeDisabled")]
    pub is_type_disabled: bool,
    #[doc = "上次安装失败原因（如有）"]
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
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ComponentListResponse"))]
pub struct ComponentListResponse {
    #[doc = "组件状态列表"]
    pub components: Vec<crate::responses::component::ComponentStatusItem>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ComponentInstallResponse"))]
pub struct ComponentInstallResponse {
    #[doc = "安装成功的组件列表"]
    pub successes: Vec<crate::responses::component::ComponentInstallSuccess>,
    #[doc = "安装失败的组件列表"]
    pub failures: Vec<crate::responses::component::ComponentInstallFailure>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ComponentEnableResponse"))]
pub struct ComponentEnableResponse {
    #[doc = "操作是否成功"]
    pub success: bool,
    #[doc = "组件名称"]
    pub name: String,
    #[doc = "组件类型"]
    #[serde(rename = "type")]
    pub field_type: crate::responses::component::ComponentType,
    #[doc = "操作后的禁用状态（enable 后为 false）"]
    pub disabled: bool,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ComponentDisableResponse"))]
pub struct ComponentDisableResponse {
    #[doc = "操作是否成功"]
    pub success: bool,
    #[doc = "组件名称"]
    pub name: String,
    #[doc = "组件类型"]
    #[serde(rename = "type")]
    pub field_type: crate::responses::component::ComponentType,
    #[doc = "操作后的禁用状态（disable 后为 true）"]
    pub disabled: bool,
}

#[doc = "GET /components/check (`component.check`). 200 application/json. 组件检查结果，包含全部安装成功/失败/手动/自动/内置扩展结果"]
pub type ComponentCheckResponse200 = crate::responses::component::ComponentCheckResponse;

#[doc = "GET /components (`component.list`). 200 application/json. 组件状态列表"]
pub type ComponentListResponse200 = crate::responses::component::ComponentListResponse;

#[doc = "POST /components/install (`component.install`). 200 application/json. 安装结果（每个组件的成功/失败）"]
pub type ComponentInstallResponse200 = crate::responses::component::ComponentInstallResponse;

#[doc = "POST /components/enable (`component.enable`). 200 application/json. 操作结果"]
pub type ComponentEnableResponse200 = crate::responses::component::ComponentEnableResponse;

#[doc = "POST /components/disable (`component.disable`). 200 application/json. 操作结果"]
pub type ComponentDisableResponse200 = crate::responses::component::ComponentDisableResponse;
