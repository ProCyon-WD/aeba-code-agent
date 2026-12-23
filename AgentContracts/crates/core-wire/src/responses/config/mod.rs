include!("extensions.rs");

include!("marketplace_policy.rs");

include!("marketplace_sources.rs");

include!("providers.rs");

include!("api.rs");

include!("enterprise.rs");

include!("models.rs");

include!("security.rs");

include!("settings.rs");

#[doc = "SettingsValidationErrorSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SettingsValidationError"))]
pub struct SettingsValidationError {
    #[doc = "相对文件路径"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub file: Option<String>,
    #[doc = "点号表示法的字段路径"]
    pub path: String,
    #[doc = "人类可读的错误信息"]
    pub message: String,
    #[doc = "期望的值或类型"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub expected: Option<String>,
    #[doc = "实际提供的无效值"]
    #[serde(
        rename = "invalidValue",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub invalid_value: Option<::serde_json::Value>,
    #[doc = "修复错误的建议"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub suggestion: Option<String>,
}

#[doc = "SettingsValidationResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SettingsValidationResponse"))]
pub struct SettingsValidationResponse {
    #[doc = "是否存在校验错误"]
    #[serde(rename = "hasErrors")]
    pub has_errors: bool,
    #[doc = "校验错误列表"]
    pub errors: Vec<crate::responses::config::SettingsValidationError>,
}

#[doc = "GET /config/validation (`config.validation`). 200 application/json. Settings validation result"]
pub type ConfigValidationResponse200 = crate::responses::config::SettingsValidationResponse;
