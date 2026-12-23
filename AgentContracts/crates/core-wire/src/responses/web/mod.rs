#[doc = "WebStartResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WebStartResponse"))]
pub struct WebStartResponse {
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

#[doc = "POST /web/start (`web.start`). 200 application/json. web service start result"]
pub type WebStartResponse200 = crate::responses::web::WebStartResponse;
