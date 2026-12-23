#[doc = "FeedbackDataSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/FeedbackData"))]
pub struct FeedbackData {
    #[serde(rename = "sessionId")]
    pub session_id: String,
    pub version: String,
    pub provider: String,
    #[serde(rename = "networkPartition")]
    pub network_partition: String,
    #[serde(rename = "isKiaRepo")]
    pub is_kia_repo: bool,
    #[serde(rename = "projectHash")]
    pub project_hash: String,
    #[serde(
        rename = "logZipPath",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub log_zip_path: Option<String>,
    #[serde(rename = "logZipSize")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub log_zip_size: f64,
    #[serde(rename = "chatUrl")]
    pub chat_url: String,
    #[serde(rename = "feedbackBaseUrl")]
    pub feedback_base_url: String,
    #[serde(rename = "feedbackHtmlTemplate")]
    pub feedback_html_template: String,
}

#[doc = "FeedbackStreamErrorBody"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct FeedbackStreamErrorError {
    pub code: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub error_code: Option<String>,
    pub message: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(transform = crate::openapi_support::object_schema)]
    pub details: Option<::serde_json::Value>,
    pub stream_error: crate::LiteralBool<true>,
    #[schemars(extend("minimum" = -9007199254740991_i64, "maximum" = 9007199254740991_i64), transform = crate::openapi_support::without_number_format)]
    pub status: i64,
}

#[doc = "FeedbackStreamErrorSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/FeedbackStreamError"))]
pub struct FeedbackStreamError {
    #[doc = "FeedbackStreamErrorBody"]
    pub error: FeedbackStreamErrorError,
}

#[doc = "FeedbackResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(untagged)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/FeedbackResponse"))]
pub enum FeedbackResponse {
    FeedbackData(crate::responses::feedback::FeedbackData),
    FeedbackStreamError(crate::responses::feedback::FeedbackStreamError),
}

#[doc = "GET /feedback (`feedback.getData`). 200 application/json. Feedback data for client (or in-stream error body with stream_error=true)"]
pub type FeedbackGetDataResponse200 = crate::responses::feedback::FeedbackResponse;
