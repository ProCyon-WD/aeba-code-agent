#[doc = "LogUploadRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/LogUploadRequest"))]
pub struct LogUploadRequest {
    #[serde(rename = "sessionId")]
    #[schemars(extend("minLength" = 1))]
    pub session_id: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub description: Option<String>,
}

#[doc = "POST /log/upload (`log.upload`)."]
pub type LogUploadBody = crate::requests::log::LogUploadRequest;

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct LogRecordingQuery {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub since: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format, extend("exclusiveMinimum" = 0, "maximum" = 500))]
    pub limit: Option<i64>,
}
