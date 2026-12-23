#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketPackageInfo"))]
pub struct MarketPackageInfo {
    #[doc = "Plugin name"]
    pub name: String,
    #[doc = "Plugin description"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub description: Option<String>,
    #[doc = "Plugin category"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub category: Option<String>,
    #[doc = "Plugin tags"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub tags: Option<Vec<String>>,
    #[doc = "Plugin version"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub version: Option<String>,
    #[doc = "Plugin source type"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub source: Option<String>,
    #[doc = "Marketplace name this plugin belongs to"]
    pub marketplace: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketPackageListResponse"))]
pub struct MarketPackageListResponse {
    pub packages: Vec<crate::responses::market::MarketPackageInfo>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketPackageInstallResponse"))]
pub struct MarketPackageInstallResponse {
    pub success: bool,
    pub message: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub plugin_id: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/AgentCenterUrlResponse"))]
pub struct AgentCenterUrlResponse {
    #[doc = "AgentCenter 门户 URL（响应 DEVUC_ENV 环境切换）"]
    pub url: String,
}

#[doc = "GET /market/packages (`market.packages.list`). 200 application/json. 市场包列表"]
pub type MarketPackagesListResponse200 = crate::responses::market::MarketPackageListResponse;

#[doc = "POST /market/packages/install (`market.packages.install`). 200 application/json. 安装结果"]
pub type MarketPackagesInstallResponse200 = crate::responses::market::MarketPackageInstallResponse;

#[doc = "GET /market/agent-center-url (`market.agent-center-url`). 200 application/json. AgentCenter 门户 URL（响应 DEVUC_ENV 环境切换）"]
pub type MarketAgentCenterUrlResponse200 = crate::responses::market::AgentCenterUrlResponse;
