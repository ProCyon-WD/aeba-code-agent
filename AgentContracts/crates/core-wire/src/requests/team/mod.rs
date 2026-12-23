#[derive(Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/TeamMessageRequest"))]
#[schemars(transform = crate::openapi_support::implicit_additional_properties)]
pub struct TeamMessageRequest {
    #[serde(rename = "recipientName")]
    #[schemars(extend("minLength" = 1))]
    pub recipient_name: String,
    #[schemars(extend("minLength" = 1))]
    pub message: String,
    #[serde(
        rename = "senderName",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(extend("default" = "user"))]
    pub sender_name: Option<String>,
    #[serde(
        flatten,
        serialize_with = "TeamMessageRequest::serialize_additional_properties"
    )]
    pub additional_properties: ::std::collections::BTreeMap<String, ::serde_json::Value>,
}
impl TeamMessageRequest {
    fn serialize_additional_properties<S: ::serde::Serializer>(
        fields: &::std::collections::BTreeMap<String, ::serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        crate::openapi_support::serialize_additional_properties(
            fields,
            &["recipientName", "message", "senderName"],
            serializer,
        )
    }
}
impl ::std::fmt::Debug for TeamMessageRequest {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("TeamMessageRequest")
            .field("recipient_name", &self.recipient_name)
            .field("message", &self.message)
            .field("sender_name", &self.sender_name)
            .finish_non_exhaustive()
    }
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct TeamMemberShutdownPath {
    #[serde(rename = "teamName")]
    pub team_name: String,
    #[serde(rename = "memberName")]
    pub member_name: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct TeamMemberTerminatePath {
    #[serde(rename = "teamName")]
    pub team_name: String,
    #[serde(rename = "memberName")]
    pub member_name: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct TeamSetMemberModesPath {
    #[serde(rename = "teamName")]
    pub team_name: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum TeamSetMemberModesBodyChangesItemMode {
    #[serde(rename = "acceptEdits")]
    AcceptEdits,
    #[serde(rename = "bypassPermissions")]
    BypassPermissions,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "dontAsk")]
    DontAsk,
    #[serde(rename = "plan")]
    Plan,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema)]
#[schemars(inline)]
#[schemars(transform = crate::openapi_support::implicit_additional_properties)]
pub struct TeamSetMemberModesBodyChangesItem {
    #[serde(rename = "memberName")]
    pub member_name: String,
    pub mode: TeamSetMemberModesBodyChangesItemMode,
    #[serde(
        flatten,
        serialize_with = "TeamSetMemberModesBodyChangesItem::serialize_additional_properties"
    )]
    pub additional_properties: ::std::collections::BTreeMap<String, ::serde_json::Value>,
}
impl TeamSetMemberModesBodyChangesItem {
    fn serialize_additional_properties<S: ::serde::Serializer>(
        fields: &::std::collections::BTreeMap<String, ::serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        crate::openapi_support::serialize_additional_properties(
            fields,
            &["memberName", "mode"],
            serializer,
        )
    }
}
impl ::std::fmt::Debug for TeamSetMemberModesBodyChangesItem {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("TeamSetMemberModesBodyChangesItem")
            .field("member_name", &self.member_name)
            .field("mode", &self.mode)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(inline)]
#[schemars(transform = crate::openapi_support::implicit_additional_properties)]
pub struct TeamSetMemberModesBody {
    pub changes: Vec<TeamSetMemberModesBodyChangesItem>,
    #[serde(
        flatten,
        serialize_with = "TeamSetMemberModesBody::serialize_additional_properties"
    )]
    pub additional_properties: ::std::collections::BTreeMap<String, ::serde_json::Value>,
}
impl TeamSetMemberModesBody {
    fn serialize_additional_properties<S: ::serde::Serializer>(
        fields: &::std::collections::BTreeMap<String, ::serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        crate::openapi_support::serialize_additional_properties(fields, &["changes"], serializer)
    }
}
impl ::std::fmt::Debug for TeamSetMemberModesBody {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("TeamSetMemberModesBody")
            .field("changes", &self.changes)
            .finish_non_exhaustive()
    }
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct TeamSendMessagePath {
    #[serde(rename = "teamName")]
    pub team_name: String,
}

#[doc = "POST /team/{teamName}/messages (`team.sendMessage`)."]
pub type TeamSendMessageBody = crate::requests::team::TeamMessageRequest;

#[doc = "TEAM_LIST. 可选查询参数：`session_id` 省略时作用域由调用方身份决定"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct TeamListQuery {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub session_id: Option<String>,
}
