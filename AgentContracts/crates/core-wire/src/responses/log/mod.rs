#[doc = "LogUploadResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/LogUploadResponse"))]
pub struct LogUploadResponse {
    pub success: bool,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub error: Option<String>,
    #[serde(
        rename = "logSize",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub log_size: Option<f64>,
    #[serde(
        rename = "fileCount",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub file_count: Option<f64>,
}

#[doc = "POST /log/upload (`log.upload`). 200 application/json. Log upload result"]
pub type LogUploadResponse200 = crate::responses::log::LogUploadResponse;

/// LogRecordingResponseSchema
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/LogRecordingResponse"))]
#[serde(deny_unknown_fields)]
pub struct LogRecordingResponse {
    #[schemars(transform = crate::openapi_support::unrestricted_object_items)]
    pub entries: Vec<std::collections::BTreeMap<String, serde_json::Value>>,
    #[serde(rename = "hasMore")]
    pub has_more: bool,
}
