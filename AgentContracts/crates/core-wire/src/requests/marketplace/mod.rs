#[doc = "写入 settings 的作用域，默认 user"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
pub enum MarketplaceAddRequestScope {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "local")]
    Local,
}

#[doc = "添加市场请求"]
#[derive(Clone, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplaceAddRequest"))]
#[schemars(transform = crate::openapi_support::implicit_additional_properties)]
pub struct MarketplaceAddRequest {
    #[doc = "市场源字符串（URL、owner/repo、本地路径等）"]
    #[schemars(extend("minLength" = 1))]
    pub source: String,
    #[doc = "写入 settings 的作用域，默认 user"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub scope: Option<MarketplaceAddRequestScope>,
    #[serde(
        flatten,
        serialize_with = "MarketplaceAddRequest::serialize_additional_properties"
    )]
    pub additional_properties: ::std::collections::BTreeMap<String, ::serde_json::Value>,
}
impl MarketplaceAddRequest {
    fn serialize_additional_properties<S: ::serde::Serializer>(
        fields: &::std::collections::BTreeMap<String, ::serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        crate::openapi_support::serialize_additional_properties(
            fields,
            &["source", "scope"],
            serializer,
        )
    }
}
impl ::std::fmt::Debug for MarketplaceAddRequest {
    fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        formatter
            .debug_struct("MarketplaceAddRequest")
            .field("source", &self.source)
            .field("scope", &self.scope)
            .finish_non_exhaustive()
    }
}

#[doc = "POST /marketplaces (`marketplace.add`)."]
pub type MarketplaceAddBody = crate::requests::marketplace::MarketplaceAddRequest;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct MarketplaceDetailPath {
    #[serde(rename = "marketplaceName")]
    pub marketplace_name: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct MarketplaceRemovePath {
    #[serde(rename = "marketplaceName")]
    pub marketplace_name: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct MarketplacePluginDetailPath {
    #[serde(rename = "marketplaceName")]
    pub marketplace_name: String,
    #[serde(rename = "pluginName")]
    pub plugin_name: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct MarketplaceRefreshPath {
    #[serde(rename = "marketplaceName")]
    pub marketplace_name: String,
}

/// 设置市场自动更新请求
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/MarketplaceAutoUpdateRequest"))]
#[schemars(transform = crate::openapi_support::implicit_additional_properties)]
pub struct MarketplaceAutoUpdateRequest {
    /// 是否启用启动时自动刷新
    #[serde(rename = "autoUpdate")]
    pub auto_update: bool,
    #[serde(
        flatten,
        serialize_with = "MarketplaceAutoUpdateRequest::serialize_additional_properties"
    )]
    pub additional_properties: std::collections::BTreeMap<String, serde_json::Value>,
}
impl MarketplaceAutoUpdateRequest {
    fn serialize_additional_properties<S: serde::Serializer>(
        fields: &std::collections::BTreeMap<String, serde_json::Value>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        crate::openapi_support::serialize_additional_properties(fields, &["autoUpdate"], serializer)
    }
}
