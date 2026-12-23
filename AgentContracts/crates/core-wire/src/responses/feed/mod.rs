#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/FeedItemType"))]
pub enum FeedItemType {
    #[serde(rename = "new_feature_tip")]
    NewFeatureTip,
    #[serde(rename = "emergency_announcement")]
    EmergencyAnnouncement,
    #[serde(rename = "version_disable_notice")]
    VersionDisableNotice,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/FeedSeverity"))]
pub enum FeedSeverity {
    #[serde(rename = "info")]
    Info,
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "error")]
    Error,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/FeedItem"))]
pub struct FeedItem {
    #[doc = "feed 项类型"]
    #[serde(rename = "type")]
    pub field_type: crate::responses::feed::FeedItemType,
    #[doc = "标题"]
    pub title: String,
    #[doc = "内容行列表"]
    pub lines: Vec<String>,
    #[doc = "严重级别（默认 info）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(with = "crate::responses::feed::FeedSeverity")]
    pub severity: Option<crate::responses::feed::FeedSeverity>,
    #[doc = "底部提示文本"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub footer: Option<String>,
    #[doc = "业务主键（如公告 ID，用于去重/埋点）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub id: Option<String>,
    #[doc = "详情跳转链接（可选）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(extend("format" = "uri"), required)]
    pub link: Option<String>,
}

#[doc = "Feed 项列表"]
pub type FeedListResponse = Vec<crate::responses::feed::FeedItem>;

#[doc = "Feed 项列表"]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "FeedListResponse", extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
pub struct FeedListResponseSchema(pub FeedListResponse);

#[doc = "GET /feed (`feed.list`). 200 application/json. Feed 项列表"]
pub type FeedListResponse200 = crate::responses::feed::FeedListResponse;
