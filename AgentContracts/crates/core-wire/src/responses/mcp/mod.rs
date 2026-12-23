#[doc = "McpElicitationReplyResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/McpElicitationReplyResponse"))]
pub struct McpElicitationReplyResponse {
    #[doc = "是否成功找到并解析了匹配的 elicitation"]
    pub success: bool,
    #[doc = "附加信息（如未找到匹配时的说明）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub message: Option<String>,
}

#[doc = "POST /mcp/{name}/elicitation/reply (`mcp.elicitation.reply`). 200 application/json. 回复结果"]
pub type McpElicitationReplyResponse200 = crate::responses::mcp::McpElicitationReplyResponse;
