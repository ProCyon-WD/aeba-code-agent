mod native;
pub use native::*;

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionCreateRequestModel {
    #[serde(rename = "providerID")]
    pub provider_id: String,
    pub id: String,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub variant: Option<String>,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionCreateRequestPermissionItemAction {
    #[serde(rename = "allow")]
    Allow,
    #[serde(rename = "deny")]
    Deny,
    #[serde(rename = "ask")]
    Ask,
}

#[doc = "PermissionRuleSchema"]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionCreateRequestPermissionItem {
    pub permission: String,
    pub pattern: String,
    pub action: SessionCreateRequestPermissionItemAction,
}

#[doc = "SessionCreateRequestSchema"]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[serde(deny_unknown_fields)]
pub struct SessionCreateRequest {
    #[schemars(required)]
    #[serde(
        rename = "parentID",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub parent_id: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub title: Option<String>,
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
    pub model: Option<SessionCreateRequestModel>,
    #[schemars(required, extend("propertyNames" = {"type":"string"}), transform = crate::openapi_support::open_properties)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub metadata: Option<::std::collections::BTreeMap<String, ::serde_json::Value>>,
    #[doc = "PermissionRulesetSchema"]
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub permission: Option<Vec<SessionCreateRequestPermissionItem>>,
    #[schemars(with = "crate::requests::prompt::PermissionModeInput")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub permission_mode: Option<crate::requests::prompt::PermissionModeInput>,
    #[schemars(required)]
    #[serde(
        rename = "workspaceID",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub workspace_id: Option<String>,
    #[schemars(required)]
    #[serde(
        rename = "setCurrentAsParent",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub set_current_as_parent: Option<bool>,
    #[schemars(required)]
    #[serde(
        rename = "disposeSessionId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub dispose_session_id: Option<String>,
    #[schemars(required)]
    #[serde(
        rename = "sessionId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub session_id: Option<String>,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionUpdateRequestPermissionItemAction {
    #[serde(rename = "allow")]
    Allow,
    #[serde(rename = "deny")]
    Deny,
    #[serde(rename = "ask")]
    Ask,
}

#[doc = "PermissionRuleSchema"]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionUpdateRequestPermissionItem {
    pub permission: String,
    pub pattern: String,
    pub action: SessionUpdateRequestPermissionItemAction,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionUpdateRequestTime {
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub archived: Option<f64>,
}

#[doc = "SessionUpdateRequestSchema"]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[serde(deny_unknown_fields)]
pub struct SessionUpdateRequest {
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub title: Option<String>,
    #[schemars(with = "crate::openapi_support::Nullable<String>")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub tag: Option<Option<String>>,
    #[schemars(required, extend("propertyNames" = {"type":"string"}), transform = crate::openapi_support::open_properties)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub metadata: Option<::std::collections::BTreeMap<String, ::serde_json::Value>>,
    #[doc = "PermissionRulesetSchema"]
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub permission: Option<Vec<SessionUpdateRequestPermissionItem>>,
    #[schemars(with = "crate::requests::prompt::PermissionModeInput")]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub permission_mode: Option<crate::requests::prompt::PermissionModeInput>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub time: Option<SessionUpdateRequestTime>,
}

#[doc = "SessionForkRequestSchema"]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[serde(deny_unknown_fields)]
pub struct SessionForkRequest {
    #[schemars(required)]
    #[serde(
        rename = "messageID",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub message_id: Option<String>,
    #[schemars(required)]
    #[serde(
        rename = "customTitle",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub custom_title: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub full: Option<bool>,
    #[schemars(required)]
    #[serde(
        rename = "disablePersistence",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub disable_persistence: Option<bool>,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionSummarizeRequestDirection {
    #[serde(rename = "from")]
    From,
    #[serde(rename = "up_to")]
    UpTo,
}

#[doc = "SessionSummarizeRequestSchema"]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[serde(deny_unknown_fields)]
pub struct SessionSummarizeRequest {
    #[serde(rename = "providerID")]
    pub provider_id: String,
    #[serde(rename = "modelID")]
    pub model_id: String,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub auto: Option<bool>,
    #[schemars(required)]
    #[serde(
        rename = "customInstructions",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub custom_instructions: Option<String>,
    #[schemars(required)]
    #[serde(
        rename = "messageID",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub message_id: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub direction: Option<SessionSummarizeRequestDirection>,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionCommandRequestType {
    #[serde(rename = "prompt")]
    Prompt,
    #[serde(rename = "local-jsx")]
    LocalJsx,
    #[serde(rename = "local")]
    Local,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline, transform = crate::openapi_support::singleton_const)]
pub enum SessionCommandRequestPartsItemType {
    #[serde(rename = "file")]
    File,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionCommandRequestPartsItem {
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub id: Option<String>,
    #[serde(rename = "type")]
    pub field_type: SessionCommandRequestPartsItemType,
    pub mime: String,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub filename: Option<String>,
    pub url: String,
    #[schemars(required, extend("propertyNames" = {"type":"string"}), transform = crate::openapi_support::open_properties)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub source: Option<::std::collections::BTreeMap<String, ::serde_json::Value>>,
}

#[doc = "SessionCommandRequestSchema"]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[serde(deny_unknown_fields)]
pub struct SessionCommandRequest {
    #[schemars(required)]
    #[serde(
        rename = "messageID",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub message_id: Option<String>,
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
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub arguments: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub command: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub variant: Option<String>,
    #[schemars(required)]
    #[serde(
        rename = "type",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub field_type: Option<SessionCommandRequestType>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub parts: Option<Vec<SessionCommandRequestPartsItem>>,
}

#[doc = "Revert operation type. Defaults to 'both' (restore code and conversation)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionRevertRequestOperation {
    #[serde(rename = "both")]
    Both,
    #[serde(rename = "conversation")]
    Conversation,
    #[serde(rename = "code")]
    Code,
    #[serde(rename = "summarize")]
    Summarize,
    #[serde(rename = "summarize_up_to")]
    SummarizeUpTo,
}

#[doc = "SessionRevertRequestSchema"]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[serde(deny_unknown_fields)]
pub struct SessionRevertRequest {
    #[serde(rename = "messageID")]
    pub message_id: String,
    #[schemars(required)]
    #[serde(
        rename = "partID",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub part_id: Option<String>,
    #[doc = "Revert operation type. Defaults to 'both' (restore code and conversation)."]
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub operation: Option<SessionRevertRequestOperation>,
    #[doc = "Optional user feedback for summarize operations."]
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub feedback: Option<String>,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionListQueryScope {
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "all")]
    All,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionListQueryRootsVariant2 {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(untagged)]
pub enum SessionListQueryRoots {
    Variant1(bool),
    Variant2(SessionListQueryRootsVariant2),
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionListQueryIncludeWorktreesVariant2 {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(untagged)]
pub enum SessionListQueryIncludeWorktrees {
    Variant1(bool),
    Variant2(SessionListQueryIncludeWorktreesVariant2),
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionListQueryExcludeCurrentSessionVariant2 {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(untagged)]
pub enum SessionListQueryExcludeCurrentSession {
    Variant1(bool),
    Variant2(SessionListQueryExcludeCurrentSessionVariant2),
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionListQueryIncludeArchivedVariant2 {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(untagged)]
pub enum SessionListQueryIncludeArchived {
    Variant1(bool),
    Variant2(SessionListQueryIncludeArchivedVariant2),
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionListQueryExcludeTeamVariant2 {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(untagged)]
pub enum SessionListQueryExcludeTeam {
    Variant1(bool),
    Variant2(SessionListQueryExcludeTeamVariant2),
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionListQueryWithSubSessionVariant2 {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(untagged)]
pub enum SessionListQueryWithSubSession {
    Variant1(bool),
    Variant2(SessionListQueryWithSubSessionVariant2),
}

#[doc = "GET /session (`session.list`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionListQuery {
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
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub scope: Option<SessionListQueryScope>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub path: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub roots: Option<SessionListQueryRoots>,
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub start: Option<f64>,
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub end: Option<f64>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub search: Option<String>,
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub limit: Option<f64>,
    #[schemars(required, transform = crate::openapi_support::without_number_format, extend("default" = 0, "minimum" = 0, "maximum" = 9007199254740991_i64))]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub offset: Option<i64>,
    #[schemars(required)]
    #[serde(
        rename = "includeWorktrees",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub include_worktrees: Option<SessionListQueryIncludeWorktrees>,
    #[schemars(required)]
    #[serde(
        rename = "excludeCurrentSession",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub exclude_current_session: Option<SessionListQueryExcludeCurrentSession>,
    #[schemars(required)]
    #[serde(
        rename = "includeArchived",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub include_archived: Option<SessionListQueryIncludeArchived>,
    #[schemars(required)]
    #[serde(
        rename = "excludeTeam",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub exclude_team: Option<SessionListQueryExcludeTeam>,
    #[schemars(required)]
    #[serde(
        rename = "withSubSession",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub with_sub_session: Option<SessionListQueryWithSubSession>,
}

#[doc = "POST /session (`session.create`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionCreateQuery {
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
}

#[doc = "POST /session (`session.create`)."]
pub type SessionCreateBody = crate::requests::session::SessionCreateRequest;

#[doc = "GET /session/{sessionID} (`session.get`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionGetPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "GET /session/{sessionID} (`session.get`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionGetQuery {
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
        rename = "parentSessionId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub parent_session_id: Option<String>,
}

#[doc = "PATCH /session/{sessionID} (`session.update`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionUpdatePath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "PATCH /session/{sessionID} (`session.update`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionUpdateQuery {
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
}

#[doc = "PATCH /session/{sessionID} (`session.update`)."]
pub type SessionUpdateBody = crate::requests::session::SessionUpdateRequest;

#[doc = "DELETE /session/{sessionID} (`session.delete`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionDeletePath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "DELETE /session/{sessionID} (`session.delete`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionDeleteQuery {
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
}

#[doc = "GET /session/{sessionID}/files (`session.files`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionFilesPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "GET /session/{sessionID}/children (`session.children`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionChildrenPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "GET /session/{sessionID}/children (`session.children`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionChildrenQuery {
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
}

#[doc = "GET /session/{sessionID}/message (`session.messages`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionMessagesPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionMessagesQueryRole {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "all")]
    All,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionMessagesQuerySkipGlobalScanVariant2 {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(untagged)]
pub enum SessionMessagesQuerySkipGlobalScan {
    Variant1(bool),
    Variant2(SessionMessagesQuerySkipGlobalScanVariant2),
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionMessagesQueryExpandSubagentVariant2 {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(untagged)]
pub enum SessionMessagesQueryExpandSubagent {
    Variant1(bool),
    Variant2(SessionMessagesQueryExpandSubagentVariant2),
}

#[doc = "GET /session/{sessionID}/message (`session.messages`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionMessagesQuery {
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
    #[schemars(required, transform = crate::openapi_support::without_number_format, extend("minimum" = 0, "maximum" = 9007199254740991_i64))]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub limit: Option<i64>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub before: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub after: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub around: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub role: Option<SessionMessagesQueryRole>,
    #[schemars(required)]
    #[serde(
        rename = "skipGlobalScan",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub skip_global_scan: Option<SessionMessagesQuerySkipGlobalScan>,
    #[schemars(required)]
    #[serde(
        rename = "expandSubagent",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub expand_subagent: Option<SessionMessagesQueryExpandSubagent>,
    /// 父会话断言：给出时按「该父会话目录下的子代理会话」精确定位，父会话不对应或转录不存在即
    /// 404；缺省时按会话 ID 定位（含全局扫描兜底）。
    #[schemars(required)]
    #[serde(
        rename = "parentSessionId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub parent_session_id: Option<String>,
}

#[doc = "POST /session/{sessionID}/command (`session.command`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionCommandPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "POST /session/{sessionID}/command (`session.command`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionCommandQuery {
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
}

#[doc = "POST /session/{sessionID}/command (`session.command`)."]
pub type SessionCommandBody = crate::requests::session::SessionCommandRequest;

#[doc = "POST /session/{sessionID}/fork (`session.fork`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionForkPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "POST /session/{sessionID}/fork (`session.fork`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionForkQuery {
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
}

#[doc = "POST /session/{sessionID}/fork (`session.fork`)."]
pub type SessionForkBody = crate::requests::session::SessionForkRequest;

#[doc = "GET /session/{sessionID}/diff (`session.diff`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionDiffPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
pub enum SessionDiffQueryFormat {
    #[serde(rename = "patch")]
    Patch,
}

#[doc = "GET /session/{sessionID}/diff (`session.diff`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionDiffQuery {
    #[schemars(required)]
    #[serde(
        rename = "messageID",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub message_id: Option<String>,
    #[schemars(required)]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub format: Option<SessionDiffQueryFormat>,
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
}

#[doc = "GET /session/{sessionID}/context (`session.context`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionContextPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "GET /session/{sessionID}/context (`session.context`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionContextQuery {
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
}

#[doc = "POST /session/{sessionID}/revert (`session.revert`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionRevertPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "POST /session/{sessionID}/revert (`session.revert`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionRevertQuery {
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
}

#[doc = "POST /session/{sessionID}/revert (`session.revert`)."]
pub type SessionRevertBody = crate::requests::session::SessionRevertRequest;

#[doc = "POST /session/{sessionID}/summarize (`session.summarize`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionSummarizePath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "POST /session/{sessionID}/summarize (`session.summarize`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionSummarizeQuery {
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
}

#[doc = "POST /session/{sessionID}/summarize (`session.summarize`)."]
pub type SessionSummarizeBody = crate::requests::session::SessionSummarizeRequest;

#[doc = "GET /session/{sessionID}/turn-diffs (`session.turnDiffs`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionTurnDiffsPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "GET /session/{sessionID}/turn-diffs (`session.turnDiffs`)."]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct SessionTurnDiffsQuery {
    #[schemars(required, transform = crate::openapi_support::without_number_format, extend("minimum" = 1, "maximum" = 9007199254740991_i64))]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub from: Option<i64>,
    #[schemars(required, transform = crate::openapi_support::without_number_format, extend("minimum" = 1, "maximum" = 9007199254740991_i64))]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub to: Option<i64>,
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
}

#[doc = "ExportRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ExportRequest"))]
pub struct ExportRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub filename: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum GoalActionRequestAction {
    #[serde(rename = "show")]
    Show,
    #[serde(rename = "set")]
    Set,
    #[serde(rename = "budget")]
    Budget,
    #[serde(rename = "pause")]
    Pause,
    #[serde(rename = "resume")]
    Resume,
    #[serde(rename = "clear")]
    Clear,
}

#[doc = "GoalActionRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/GoalActionRequest"))]
pub struct GoalActionRequest {
    pub action: GoalActionRequestAction,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("minLength" = 1, "maxLength" = 4000), required)]
    pub objective: Option<String>,
    #[serde(
        rename = "tokenBudget",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(with = "crate::openapi_support::NullableUnion<i64>")]
    #[schemars(transform = crate::openapi_support::positive_nullable_integer)]
    pub token_budget: Option<Option<i64>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub confirmed: Option<bool>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum SessionRecapRequestTrigger {
    #[serde(rename = "manual")]
    Manual,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum SessionRecapRequestLanguage {
    #[serde(rename = "zh")]
    Zh,
    #[serde(rename = "en")]
    En,
}

#[doc = "SessionRecapRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SessionRecapRequest"))]
pub struct SessionRecapRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub trigger: Option<SessionRecapRequestTrigger>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub language: Option<SessionRecapRequestLanguage>,
}

#[doc = "SubagentRecoveryRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SubagentRecoveryRequest"))]
pub struct SubagentRecoveryRequest {
    #[serde(rename = "agentIds")]
    #[schemars(transform = crate::openapi_support::nonempty_strings)]
    pub agent_ids: Vec<String>,
}

#[doc = "UltraplanRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UltraplanRequest"))]
pub struct UltraplanRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub description: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkingDirectoryAddRequest"))]
pub struct WorkingDirectoryAddRequest {
    #[doc = "要添加的工作目录绝对路径"]
    pub path: String,
    #[doc = "是否持久化到本地配置文件"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(extend("default" = false))]
    pub persist: Option<bool>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkingDirectoryRemoveRequest"))]
pub struct WorkingDirectoryRemoveRequest {
    #[doc = "要删除的工作目录绝对路径"]
    pub path: String,
    #[doc = "是否从本地配置文件中移除"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(extend("default" = false))]
    pub persist: Option<bool>,
}

#[doc = "SessionCdRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SessionCdRequest"))]
pub struct SessionCdRequest {
    #[doc = "Target directory to switch to"]
    pub directory: String,
    #[doc = "If true, trust the directory without confirmation. If false or omitted, trust is checked."]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub trust: Option<bool>,
}

#[doc = "SideQuestionRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SideQuestionRequest"))]
pub struct SideQuestionRequest {
    #[doc = "切线问题文本"]
    #[schemars(extend("minLength" = 1))]
    pub question: String,
}

#[doc = "会话成本统计"]
#[derive(Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema)]
pub struct StatusLineRequestCost {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub total_cost_usd: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub total_duration_ms: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub total_api_duration_ms: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub total_lines_added: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub total_lines_removed: Option<f64>,
    #[serde(
        flatten,
        serialize_with = "StatusLineRequestCost::serialize_additional_properties"
    )]
    pub additional_properties: ::std::collections::BTreeMap<String, ::serde_json::Value>,
}
impl StatusLineRequestCost {
    fn serialize_additional_properties<S: ::serde::Serializer>(
        fields: &::std::collections::BTreeMap<String, ::serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        crate::openapi_support::serialize_additional_properties(
            fields,
            &[
                "total_cost_usd",
                "total_duration_ms",
                "total_api_duration_ms",
                "total_lines_added",
                "total_lines_removed",
            ],
            serializer,
        )
    }
}
impl ::std::fmt::Debug for StatusLineRequestCost {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("StatusLineRequestCost")
            .field("total_cost_usd", &self.total_cost_usd)
            .field("total_duration_ms", &self.total_duration_ms)
            .field("total_api_duration_ms", &self.total_api_duration_ms)
            .field("total_lines_added", &self.total_lines_added)
            .field("total_lines_removed", &self.total_lines_removed)
            .finish_non_exhaustive()
    }
}

#[doc = "上下文窗口使用情况"]
#[derive(Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema)]
pub struct StatusLineRequestContextWindow {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub total_input_tokens: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub total_output_tokens: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub context_window_size: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub current_usage: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub used_percentage: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub remaining_percentage: Option<f64>,
    #[serde(
        flatten,
        serialize_with = "StatusLineRequestContextWindow::serialize_additional_properties"
    )]
    pub additional_properties: ::std::collections::BTreeMap<String, ::serde_json::Value>,
}
impl StatusLineRequestContextWindow {
    fn serialize_additional_properties<S: ::serde::Serializer>(
        fields: &::std::collections::BTreeMap<String, ::serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        crate::openapi_support::serialize_additional_properties(
            fields,
            &[
                "total_input_tokens",
                "total_output_tokens",
                "context_window_size",
                "current_usage",
                "used_percentage",
                "remaining_percentage",
            ],
            serializer,
        )
    }
}
impl ::std::fmt::Debug for StatusLineRequestContextWindow {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("StatusLineRequestContextWindow")
            .field("total_input_tokens", &self.total_input_tokens)
            .field("total_output_tokens", &self.total_output_tokens)
            .field("context_window_size", &self.context_window_size)
            .field("current_usage", &self.current_usage)
            .field("used_percentage", &self.used_percentage)
            .field("remaining_percentage", &self.remaining_percentage)
            .finish_non_exhaustive()
    }
}

#[doc = "StatusLineRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/StatusLineRequest"))]
pub struct StatusLineRequest {
    #[doc = "当前主循环模型 ID"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub model: Option<String>,
    #[doc = "当前权限模式"]
    #[serde(
        rename = "permissionMode",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub permission_mode: Option<String>,
    #[doc = "Vim 模式（INSERT/NORMAL）"]
    #[serde(
        rename = "vimMode",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub vim_mode: Option<String>,
    #[doc = "额外工作目录列表"]
    #[serde(
        rename = "addedDirs",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub added_dirs: Option<Vec<String>>,
    #[doc = "会话标题"]
    #[serde(
        rename = "sessionName",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub session_name: Option<String>,
    #[doc = "最近一条 assistant 消息是否超过 200k tokens"]
    #[serde(
        rename = "exceeds200kTokens",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub exceeds200k_tokens: Option<bool>,
    #[doc = "会话成本统计"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(transform = crate::openapi_support::implicit_additional_properties)]
    pub cost: Option<StatusLineRequestCost>,
    #[doc = "上下文窗口使用情况"]
    #[serde(
        rename = "contextWindow",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(transform = crate::openapi_support::implicit_additional_properties)]
    pub context_window: Option<StatusLineRequestContextWindow>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionSetActivePath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionSetActiveQuery {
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

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionAddWorkingDirectoryPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionAddWorkingDirectoryQuery {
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

#[doc = "POST /session/{sessionID}/working-directory (`session.addWorkingDirectory`)."]
pub type SessionAddWorkingDirectoryBody = crate::requests::session::WorkingDirectoryAddRequest;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionRemoveDirectoryPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionRemoveDirectoryQuery {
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

#[doc = "DELETE /session/{sessionID}/working-directory (`session.remove_directory`)."]
pub type SessionRemoveDirectoryBody = crate::requests::session::WorkingDirectoryRemoveRequest;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionExportPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionExportQuery {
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

#[doc = "POST /session/{sessionID}/export (`session.export`)."]
pub type SessionExportBody = crate::requests::session::ExportRequest;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionCdPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "POST /session/{sessionID}/cd (`session.cd`)."]
pub type SessionCdBody = crate::requests::session::SessionCdRequest;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionGoalActionPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionGoalActionQuery {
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

#[doc = "POST /session/{sessionID}/goal (`session.goal.action`)."]
pub type SessionGoalActionBody = crate::requests::session::GoalActionRequest;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionRecapPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionRecapQuery {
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

#[doc = "POST /session/{sessionID}/recap (`session.recap`)."]
pub type SessionRecapBody = crate::requests::session::SessionRecapRequest;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionSubagentRecoveryListPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionSubagentRecoveryListQuery {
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

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionResumeSubagentPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionResumeSubagentQuery {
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

#[doc = "POST /session/{sessionID}/subagent-recovery (`session.resumeSubagent`)."]
pub type SessionResumeSubagentBody = crate::requests::session::SubagentRecoveryRequest;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionSuggestionPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionSideQuestionPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[doc = "POST /session/{sessionID}/side-question (`session.side_question`)."]
pub type SessionSideQuestionBody = crate::requests::session::SideQuestionRequest;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionWorkingTreeDiffPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionWorkingTreeDiffQuery {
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

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionTurnDiffSummaryPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionTurnDiffSummaryQuery {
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

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ReviewRuleCreatePath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(inline)]
#[doc = "ReviewRuleCreateRequestSchema"]
pub struct ReviewRuleCreateBody {
    #[doc = "规格文件路径（.md/.pdf/.docx）"]
    #[serde(rename = "specPath")]
    #[schemars(extend("minLength" = 1))]
    pub spec_path: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ReviewRuleListPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum ReviewRuleListQueryEffectiveVariant2 {
    #[serde(rename = "true")]
    True,
    #[serde(rename = "false")]
    False,
}

#[doc = "是否只列出生效规则集（含用户级被覆盖）"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(untagged)]
pub enum ReviewRuleListQueryEffective {
    Variant1(bool),
    Variant2(ReviewRuleListQueryEffectiveVariant2),
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ReviewRuleListQuery {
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
    #[doc = "是否只列出生效规则集（含用户级被覆盖）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub effective: Option<ReviewRuleListQueryEffective>,
    #[doc = "指定规则集 ID，传入时只返回该规则集"]
    #[serde(
        rename = "ruleSetId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub rule_set_id: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ReviewRuleDeletePath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
    #[serde(rename = "ruleSetId")]
    pub rule_set_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct CommitCommandPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(inline)]
#[doc = "CommitRequestSchema"]
pub struct CommitCommandBody {
    #[doc = "commit 命令参数。规则管理子命令：add-rule <rule> / list-rules / remove-rule <number> / clear-rules；无参数时构建 commit prompt 返回 forwardToModel"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub args: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionHistoryQuery {
    #[doc = "项目目录，作为 history 的 project 过滤键"]
    pub directory: String,
    #[doc = "当前会话 ID，仅用于条目优先排序（可选）"]
    #[serde(
        rename = "sessionId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub session_id: Option<String>,
    #[doc = "最多返回条目数，默认 100"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("minimum" = 1, "maximum" = 500), required, transform = crate::openapi_support::without_number_format)]
    pub limit: Option<i64>,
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
pub struct SessionUltraplanPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionUltraplanQuery {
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

#[doc = "POST /session/{sessionID}/ultraplan (`session.ultraplan`)."]
pub type SessionUltraplanBody = crate::requests::session::UltraplanRequest;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionStatuslinePath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct SessionStatuslineQuery {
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

#[doc = "POST /session/{sessionID}/statusline (`session.statusline`)."]
pub type SessionStatuslineBody = crate::requests::session::StatusLineRequest;
