#[doc = "ObsStartRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ObsStartRequest"))]
pub struct ObsStartRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("minLength" = 1), required)]
    pub host: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("minimum" = 1, "maximum" = 65535), required, transform = crate::openapi_support::without_number_format)]
    pub port: Option<i64>,
    #[serde(
        rename = "displayUrl",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub display_url: Option<String>,
}

#[doc = "POST /obs/start (`obs.start`)."]
pub type ObsStartBody = crate::requests::obs::ObsStartRequest;
