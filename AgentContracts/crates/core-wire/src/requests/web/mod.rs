#[doc = "WebStartRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WebStartRequest"))]
pub struct WebStartRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("minLength" = 1), required)]
    pub host: Option<String>,
    #[serde(
        rename = "displayUrl",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub display_url: Option<String>,
}

#[doc = "POST /web/start (`web.start`)."]
pub type WebStartBody = crate::requests::web::WebStartRequest;
