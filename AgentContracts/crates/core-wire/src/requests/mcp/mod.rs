#[doc = "用户回复动作：accept=提交, decline=拒绝, cancel=取消"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum McpElicitationReplyRequestAction {
    #[serde(rename = "accept")]
    Accept,
    #[serde(rename = "decline")]
    Decline,
    #[serde(rename = "cancel")]
    Cancel,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(untagged)]
#[schemars(inline)]
pub enum McpElicitationReplyRequestContentValue {
    Variant1(String),
    Variant2(::serde_json::Number),
    Variant3(bool),
    Variant4(Vec<String>),
}

#[doc = "McpElicitationReplyRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/McpElicitationReplyRequest"))]
pub struct McpElicitationReplyRequest {
    #[doc = "用户回复动作：accept=提交, decline=拒绝, cancel=取消"]
    pub action: McpElicitationReplyRequestAction,
    #[doc = "用户输入的表单内容（action=accept 时有值）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    pub content:
        Option<::std::collections::BTreeMap<String, McpElicitationReplyRequestContentValue>>,
    #[doc = "elicitation ID（URL 模式下必传，form 模式可省略）"]
    #[serde(
        rename = "elicitationId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub elicitation_id: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct McpElicitationReplyPath {
    pub name: String,
}

#[doc = "POST /mcp/{name}/elicitation/reply (`mcp.elicitation.reply`)."]
pub type McpElicitationReplyBody = crate::requests::mcp::McpElicitationReplyRequest;
