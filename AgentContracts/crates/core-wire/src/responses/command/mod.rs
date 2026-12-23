#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline, extend("default" = "command"))]
pub enum CommandInfoSource {
    #[serde(rename = "command")]
    Command,
    #[serde(rename = "mcp")]
    Mcp,
    #[serde(rename = "skill")]
    Skill,
    #[serde(rename = "builtin")]
    Builtin,
    #[serde(rename = "bundled")]
    Bundled,
    #[serde(rename = "plugin")]
    Plugin,
    #[serde(rename = "extension")]
    Extension,
    #[serde(rename = "claude")]
    Claude,
    #[serde(rename = "agents")]
    Agents,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum CommandInfoType {
    #[serde(rename = "prompt")]
    Prompt,
    #[serde(rename = "local")]
    Local,
    #[serde(rename = "local-jsx")]
    LocalJsx,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum CommandInfoScope {
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "global")]
    Global,
    #[serde(rename = "userPlugin")]
    UserPlugin,
    #[serde(rename = "projectPlugin")]
    ProjectPlugin,
    #[serde(rename = "localPlugin")]
    LocalPlugin,
}

#[doc = "CommandInfoSchema"]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[serde(deny_unknown_fields)]
pub struct CommandInfo {
    pub name: String,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub id: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub description: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub agent: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub model: Option<String>,
    #[schemars(required, extend("default" = "command"))]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub source: Option<CommandInfoSource>,
    #[schemars(required)]
    #[serde(
        rename = "type",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub field_type: Option<CommandInfoType>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub template: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub scope: Option<CommandInfoScope>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub subtask: Option<bool>,
    pub hints: Vec<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub location: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub version: Option<String>,
}

#[doc = "CommandInfoArraySchema"]
pub type CommandInfoArray = Vec<crate::responses::command::CommandInfo>;

#[doc = "CommandInfoArraySchema"]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "CommandInfoArray", extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
pub struct CommandInfoArraySchema(pub CommandInfoArray);

#[doc = "GET /command (`command.list`). 200 application/json. Commands"]
pub type CommandListResponse200 = crate::responses::command::CommandInfoArray;

#[doc = "CommandAddV2ResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/CommandAddV2Response"))]
pub struct CommandAddV2Response {
    #[doc = "安装是否成功"]
    pub success: bool,
    #[doc = "安装后的命令文件绝对路径（成功时存在）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub path: Option<String>,
    #[doc = "实际安装的版本号（来自 AI Market 返回，可能为空）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub version: Option<String>,
    #[doc = "失败时的错误信息（success=false 时存在）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub error: Option<String>,
}

#[doc = "CommandDeleteResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/CommandDeleteResponse"))]
pub struct CommandDeleteResponse {
    #[doc = "被删除的命令文件绝对路径"]
    pub path: String,
}

#[doc = "CommandDetailDataSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/CommandDetailData"))]
pub struct CommandDetailData {
    #[doc = "命令 ID（含命名空间前缀），与请求参数 commandId 一致"]
    #[serde(rename = "commandId")]
    pub command_id: String,
    #[doc = "命令文件绝对路径，唯一标识文件的物理位置"]
    pub location: String,
    #[doc = "命令描述文本，来源优先级：frontmatter.description → Markdown 正文首行截断 100 字符 → null"]
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    pub description: Option<String>,
    #[doc = "命令版本号，从 Markdown frontmatter.version 读取；无版本信息时为 null"]
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    pub version: Option<String>,
}

#[doc = "CommandDetailResponseSchema"]
pub type CommandDetailResponse = Option<crate::responses::command::CommandDetailData>;

#[doc = "CommandDetailResponseSchema"]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "CommandDetailResponse", extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(transform = describe_missing_command)]
pub struct CommandDetailResponseSchema(
    #[schemars(
        with = "crate::openapi_support::NullableUnion<crate::responses::command::CommandDetailData>"
    )]
    pub CommandDetailResponse,
);

#[doc = "GET /command/all (`command.listAll`). 200 application/json. Commands (local + plugin + extension)"]
pub type CommandListAllResponse200 = crate::responses::command::CommandInfoArray;

#[doc = "POST /command/add (`command.add`). 200 application/json. 安装成功，返回文件路径和版本号"]
pub type CommandAddResponse200 = crate::responses::command::CommandAddV2Response;

#[doc = "DELETE /command/{commandId} (`command.delete`). 200 application/json. 删除成功，返回被删除文件路径"]
pub type CommandDeleteResponse200 = crate::responses::command::CommandDeleteResponse;

#[doc = "GET /command/{commandId}/detail (`command.detail`). 200 application/json. 命令详情对象，文件不存在时返回 null"]
pub type CommandDetailResponse200 = crate::responses::command::CommandDetailResponse;

fn describe_missing_command(schema: &mut schemars::Schema) {
    if let Some(branches) = schema
        .get_mut("anyOf")
        .and_then(|value| value.as_array_mut())
    {
        for branch in branches
            .iter_mut()
            .filter(|branch| branch["type"] == "null")
        {
            branch["description"] = "命令文件不存在时返回 null".into();
        }
    }
}
