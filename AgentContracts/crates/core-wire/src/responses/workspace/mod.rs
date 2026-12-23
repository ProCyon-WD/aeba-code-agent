#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct WorkspacePermissionPolicy {
    pub mode: crate::requests::workspace::PermissionMode,
}

#[doc = "WorkspaceResponseSchema"]
#[derive(schemars::JsonSchema, Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[serde(deny_unknown_fields)]
pub struct Workspace {
    pub id: String,
    pub cwd: String,
    pub directory: String,
    pub additional_roots: Vec<String>,
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    pub env: ::std::collections::BTreeMap<String, String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub permission_policy: Option<WorkspacePermissionPolicy>,
    pub created_at: String,
    pub updated_at: String,
}
impl ::std::fmt::Debug for Workspace {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("Workspace")
            .field("id", &self.id)
            .field("cwd", &self.cwd)
            .field("directory", &self.directory)
            .field("additional_roots", &self.additional_roots)
            .field("permission_policy", &self.permission_policy)
            .field("created_at", &self.created_at)
            .field("updated_at", &self.updated_at)
            .finish_non_exhaustive()
    }
}

#[doc = "WorkspacePageSchema"]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[serde(deny_unknown_fields)]
pub struct WorkspacePage {
    pub data: Vec<crate::responses::workspace::Workspace>,
    #[schemars(with = "crate::openapi_support::Nullable<String>")]
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    pub next_cursor: Option<String>,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline, transform = crate::openapi_support::implicit_type)]
pub enum ProjectVcs {
    #[serde(rename = "git")]
    Git,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline, transform = crate::openapi_support::empty_required)]
#[serde(deny_unknown_fields)]
pub struct ProjectIcon {
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub url: Option<String>,
    #[schemars(required)]
    #[serde(
        rename = "override",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub field_override: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub color: Option<String>,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline, transform = crate::openapi_support::empty_required)]
#[serde(deny_unknown_fields)]
pub struct ProjectCommands {
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub start: Option<String>,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct ProjectTime {
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub created: f64,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub updated: f64,
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub initialized: Option<f64>,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub id: String,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub name: Option<String>,
    pub worktree: String,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub vcs: Option<ProjectVcs>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub icon: Option<ProjectIcon>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub commands: Option<ProjectCommands>,
    pub time: ProjectTime,
    pub sandboxed: Vec<String>,
}

#[doc = "POST /workspaces (`workspaces.create`). 200 application/json. Created workspace"]
pub type WorkspacesCreateResponse200 = crate::responses::workspace::Workspace;

#[doc = "GET /workspaces (`workspaces.list`). 200 application/json. Paged workspace list"]
pub type WorkspacesListResponse200 = crate::responses::workspace::WorkspacePage;

#[doc = "GET /workspaces/{workspaceId} (`workspaces.get`). 200 application/json. Workspace details"]
pub type WorkspacesGetResponse200 = crate::responses::workspace::Workspace;

#[doc = "TrustRiskItemDetailSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/TrustRiskItemDetail"))]
pub struct TrustRiskItemDetail {
    #[doc = "该项风险的描述/具体内容（如规则字符串、hook command、mcp server 详情）"]
    pub description: String,
    #[doc = "来源文件路径"]
    pub source: String,
}

#[doc = "风险唯一标识"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum TrustRiskItemKey {
    #[serde(rename = "mcp_servers")]
    McpServers,
    #[serde(rename = "hooks")]
    Hooks,
    #[serde(rename = "bash_permissions")]
    BashPermissions,
    #[serde(rename = "api_key_helper")]
    ApiKeyHelper,
    #[serde(rename = "aws_commands")]
    AwsCommands,
    #[serde(rename = "gcp_commands")]
    GcpCommands,
    #[serde(rename = "otel_headers_helper")]
    OtelHeadersHelper,
    #[serde(rename = "dangerous_env_vars")]
    DangerousEnvVars,
    #[serde(rename = "permission_default_mode")]
    PermissionDefaultMode,
    #[serde(rename = "permission_additional_dirs")]
    PermissionAdditionalDirs,
    #[serde(rename = "permission_non_bash_allow")]
    PermissionNonBashAllow,
    #[serde(rename = "enable_all_project_mcp")]
    EnableAllProjectMcp,
    #[serde(rename = "inline_shell_in_skills")]
    InlineShellInSkills,
    #[serde(rename = "project_marketplaces_plugins")]
    ProjectMarketplacesPlugins,
    #[serde(rename = "cac_commands")]
    CacCommands,
    #[serde(rename = "cac_skills")]
    CacSkills,
}

#[doc = "TrustRiskItemSchema"]
#[derive(Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/TrustRiskItem"))]
pub struct TrustRiskItem {
    #[doc = "风险唯一标识"]
    pub key: TrustRiskItemKey,
    #[doc = "风险标题（展示用）"]
    pub title: String,
    #[doc = "是否检测到该风险"]
    pub detected: bool,
    #[doc = "命中的来源文件路径列表"]
    pub sources: Vec<String>,
    #[doc = "逐项风险详情列表——每条具体规则/hook/mcp server 单独列出，确保用户对每项风险有明确感知"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub items: Option<Vec<crate::responses::workspace::TrustRiskItemDetail>>,
}
impl ::std::fmt::Debug for TrustRiskItem {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("TrustRiskItem")
            .field("title", &self.title)
            .field("detected", &self.detected)
            .field("sources", &self.sources)
            .field("items", &self.items)
            .finish_non_exhaustive()
    }
}

#[doc = "TrustStateResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/TrustStateResponse"))]
pub struct TrustStateResponse {
    #[doc = "当前目录是否已信任"]
    pub trusted: bool,
    #[doc = "被检测的目录绝对路径"]
    pub directory: String,
    #[doc = "16 项安全风险检测结果（逐项列表化）"]
    pub risks: Vec<crate::responses::workspace::TrustRiskItem>,
}

#[doc = "GET /workspaces/{workspaceId}/trust (`workspaces.trust.get`). 200 application/json. Trust state with 8 risk detection results"]
pub type WorkspacesTrustGetResponse200 = crate::responses::workspace::TrustStateResponse;

#[doc = "POST /workspaces/{workspaceId}/trust (`workspaces.trust.set`). 200 application/json. Updated trust state"]
pub type WorkspacesTrustSetResponse200 = crate::responses::workspace::TrustStateResponse;

#[doc = "GET /workspaces/trust (`workspaces.trust.query`). 200 application/json. Trust state with risk detection results"]
pub type WorkspacesTrustQueryResponse200 = crate::responses::workspace::TrustStateResponse;
#[doc = "POST /workspaces/trust (`workspaces.trust.update`). 200 application/json. Updated trust state"]
pub type WorkspacesTrustUpdateResponse200 = crate::responses::workspace::TrustStateResponse;
