#[doc = "ObsStartResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ObsStartResponse"))]
pub struct ObsStartResponse {
    pub host: String,
    #[schemars(extend("minimum" = -9007199254740991_i64, "maximum" = 9007199254740991_i64), transform = crate::openapi_support::without_number_format)]
    pub port: i64,
    pub ready: bool,
    #[serde(
        rename = "displayUrl",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    pub display_url: Option<String>,
}

#[doc = "POST /obs/start (`obs.start`). 200 application/json. obs service start result"]
pub type ObsStartResponse200 = crate::responses::obs::ObsStartResponse;
