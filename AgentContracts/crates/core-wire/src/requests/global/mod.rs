#[doc = "PATCH /global/config (`global.config.update`)."]
pub type GlobalConfigUpdateBody = crate::requests::config::ConfigPatch;

#[doc = "SessionOptimizePromptRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SessionOptimizePromptRequest"))]
pub struct SessionOptimizePromptRequest {
    #[schemars(extend("minLength" = 1))]
    pub prompt: String,
    #[serde(
        rename = "conversationContext",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub conversation_context: Option<String>,
    #[doc = "可选：调用所针对的会话。给出时提示词优化按该会话的工作目录与会话模型解析上下文；缺席时退回进程当前目录与部署默认模型。该端点本身仍是全局旁路，不写会话历史。"]
    #[serde(
        rename = "sessionId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub session_id: Option<String>,
}

#[doc = "GuideRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/GuideRequest"))]
pub struct GuideRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("maxLength" = 2000), required)]
    pub question: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(untagged)]
#[schemars(inline)]
pub enum TelemetryEventRequestMetadataValue {
    Variant1(bool),
    Variant2(::serde_json::Number),
    Variant3(String),
    Variant4(#[schemars(transform = crate::openapi_support::object_schema)] ::serde_json::Value),
}

#[doc = "TelemetryEventRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/TelemetryEventRequest"))]
pub struct TelemetryEventRequest {
    #[schemars(extend("minLength" = 1))]
    pub name: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(extend("propertyNames" = {"type":"string"}))]
    pub metadata: Option<::std::collections::BTreeMap<String, TelemetryEventRequestMetadataValue>>,
}

#[doc = "POST /global/optimize-prompt (`global.optimizePrompt`)."]
pub type GlobalOptimizePromptBody = crate::requests::global::SessionOptimizePromptRequest;

#[doc = "POST /global/telemetry-event (`global.telemetryEvent`)."]
pub type GlobalTelemetryEventBody = crate::requests::global::TelemetryEventRequest;

#[doc = "POST /global/guide (`global.guide`)."]
pub type GlobalGuideBody = crate::requests::global::GuideRequest;
