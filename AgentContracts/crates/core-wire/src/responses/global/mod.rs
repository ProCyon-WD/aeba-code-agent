mod native;
pub use native::*;

#[doc = "GlobalHealthResponseSchema"]
#[derive(
    schemars::JsonSchema, Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[serde(deny_unknown_fields)]
pub struct GlobalHealthResponse {
    pub healthy: bool,
    pub version: String,
}

#[doc = "GET /global/health (`global.health`). 200 application/json. Global health projection"]
pub type GlobalHealthResponse200 = crate::responses::global::GlobalHealthResponse;

#[doc = "GET /global/config (`global.config.get`). 200 application/json. Global config adapter response"]
pub type GlobalConfigGetResponse200 = crate::responses::config::ConfigInfo;

#[doc = "PATCH /global/config (`global.config.update`). 200 application/json. Patched global config adapter response"]
pub type GlobalConfigUpdateResponse200 = crate::responses::config::ConfigInfo;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum OptimizePromptResponseResult {
    #[serde(rename = "ok")]
    Ok,
    #[serde(rename = "error")]
    Error,
}

#[doc = "OptimizePromptResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/OptimizePromptResponse"))]
pub struct OptimizePromptResponse {
    pub result: OptimizePromptResponseResult,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub text: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub message: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum GuideResponseResult {
    #[serde(rename = "ok")]
    Ok,
    #[serde(rename = "error")]
    Error,
}

#[doc = "GuideResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/GuideResponse"))]
pub struct GuideResponse {
    pub result: GuideResponseResult,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub prompt: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub message: Option<String>,
}

#[doc = "TelemetryEventResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/TelemetryEventResponse"))]
pub struct TelemetryEventResponse {
    pub ok: bool,
}

#[doc = "POST /global/optimize-prompt (`global.optimizePrompt`). 200 application/json. Optimization result"]
pub type GlobalOptimizePromptResponse200 = crate::responses::global::OptimizePromptResponse;

#[doc = "POST /global/telemetry-event (`global.telemetryEvent`). 200 application/json. Event logged result"]
pub type GlobalTelemetryEventResponse200 = crate::responses::global::TelemetryEventResponse;

#[doc = "POST /global/guide (`global.guide`). 200 application/json. Guidance prompt result"]
pub type GlobalGuideResponse200 = crate::responses::global::GuideResponse;
