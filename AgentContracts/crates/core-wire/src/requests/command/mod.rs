#[doc = "GET /command (`command.list`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct CommandListQuery {
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub directory: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub workspace: Option<String>,
    #[schemars(required)]
    #[serde(
        rename = "listAll",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub list_all: Option<bool>,
}

#[doc = "安装作用域。user → ~/.cac/commands；project → <directory>/.cac/commands。默认 user"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum CommandAddV2RequestScope {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "project")]
    Project,
}

#[doc = "CommandAddV2RequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/CommandAddV2Request"))]
pub struct CommandAddV2Request {
    #[doc = "命令唯一标识（AI Market 中的 commandId），支持命名空间分隔符冒号（如 sdd:proposal）"]
    #[schemars(extend("minLength" = 1))]
    pub id: String,
    #[doc = "指定安装的版本号（语义化版本格式如 1.2.3），不提供时安装最新版本"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub version: Option<String>,
    #[doc = "安装作用域。user → ~/.cac/commands；project → <directory>/.cac/commands。默认 user"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub scope: Option<CommandAddV2RequestScope>,
    #[doc = "项目目录绝对路径。scope=project 时有效，未提供时回退到 process.cwd()"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct CommandListAllQuery {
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
    #[serde(
        rename = "listAll",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub list_all: Option<bool>,
}

#[doc = "POST /command/add (`command.add`)."]
pub type CommandAddBody = crate::requests::command::CommandAddV2Request;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct CommandDeletePath {
    #[serde(rename = "commandId")]
    pub command_id: String,
}

#[doc = "作用域。user=用户级（~/.cac/commands），project=项目级（<directory>/.cac/commands）。默认 user"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum CommandDeleteQueryScope {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "project")]
    Project,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct CommandDeleteQuery {
    #[doc = "作用域。user=用户级（~/.cac/commands），project=项目级（<directory>/.cac/commands）。默认 user"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub scope: Option<CommandDeleteQueryScope>,
    #[doc = "项目目录绝对路径。scope=project 时有效，未提供时回退到 process.cwd()"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct CommandDetailPath {
    #[serde(rename = "commandId")]
    pub command_id: String,
}

#[doc = "作用域。user=用户级（~/.cac/commands），project=项目级（<directory>/.cac/commands）。默认 user"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum CommandDetailQueryScope {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "project")]
    Project,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct CommandDetailQuery {
    #[doc = "作用域。user=用户级（~/.cac/commands），project=项目级（<directory>/.cac/commands）。默认 user"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub scope: Option<CommandDetailQueryScope>,
    #[doc = "项目目录绝对路径。scope=project 时有效，未提供时回退到 process.cwd()"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
}
