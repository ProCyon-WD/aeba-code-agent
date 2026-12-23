#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum InsightsGenerateResponseLanguage {
    #[serde(rename = "en")]
    En,
    #[serde(rename = "zh-CN")]
    ZhCn,
}

#[doc = "InsightsGenerateResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/InsightsGenerateResponse"))]
pub struct InsightsGenerateResponse {
    #[serde(rename = "reportUrl")]
    pub report_url: String,
    #[serde(rename = "reportPath")]
    pub report_path: String,
    pub language: InsightsGenerateResponseLanguage,
    #[serde(rename = "totalSessionsScanned")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total_sessions_scanned: f64,
    #[serde(rename = "sessionsWithFacets")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub sessions_with_facets: f64,
}

#[doc = "POST /insights/generate (`insights.generate`). 200 application/json. Insights report generated successfully"]
pub type InsightsGenerateResponse200 = crate::responses::insights::InsightsGenerateResponse;
