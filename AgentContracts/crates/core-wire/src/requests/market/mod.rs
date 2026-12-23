#[doc = "Installation scope, defaults to user"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum MarketPackageInstallRequestScope {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "local")]
    Local,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketPackageInstallRequest"))]
pub struct MarketPackageInstallRequest {
    #[doc = "Plugin identifier (name or name@marketplace)"]
    #[schemars(extend("minLength" = 1))]
    pub plugin: String,
    #[doc = "Installation scope, defaults to user"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub scope: Option<MarketPackageInstallRequestScope>,
    #[doc = "目标工作目录绝对路径，仅 project/local scope 生效"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[doc = "工作区 ID，间接解析目录（directory 优先）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct MarketPackagesListQuery {
    #[doc = "Filter packages by marketplace name"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub marketplace: Option<String>,
}

#[doc = "POST /market/packages/install (`market.packages.install`)."]
pub type MarketPackagesInstallBody = crate::requests::market::MarketPackageInstallRequest;
