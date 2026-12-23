#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum InsightsGenerateRequestLanguage {
    #[serde(rename = "en")]
    En,
    #[serde(rename = "zh-CN")]
    ZhCn,
}

#[doc = "InsightsGenerateRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/InsightsGenerateRequest"))]
pub struct InsightsGenerateRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub language: Option<InsightsGenerateRequestLanguage>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub model: Option<String>,
    #[serde(
        rename = "sessionID",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub session_id: Option<String>,
}

#[doc = "POST /insights/generate (`insights.generate`)."]
pub type InsightsGenerateBody = crate::requests::insights::InsightsGenerateRequest;
