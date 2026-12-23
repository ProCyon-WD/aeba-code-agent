#[doc = "ReviewRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ReviewRequest"))]
pub struct ReviewRequest {
    #[doc = "审查目标参数字符串。空字符串=工作树变更；!391 或 mr=391=合并请求；a1b2c3d 或 commit_id=abc123=提交 ID"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub args: Option<String>,
}

#[doc = "ReviewCancelRequestSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ReviewCancelRequest"))]
#[schemars(transform = crate::openapi_support::empty_properties)]
pub struct ReviewCancelRequest {}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ReviewLocalReviewPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ReviewLocalReviewQuery {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub directory: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub workspace: Option<String>,
}

#[doc = "POST /session/{sessionID}/review (`review.local_review`)."]
pub type ReviewLocalReviewBody = crate::requests::review::ReviewRequest;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ReviewEventsPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
    #[serde(rename = "reviewId")]
    pub review_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ReviewCancelPath {
    #[serde(rename = "sessionID")]
    pub session_id: String,
    #[serde(rename = "reviewId")]
    pub review_id: String,
}

#[doc = "POST /session/{sessionID}/review/{reviewId}/cancel (`review.cancel`)."]
pub type ReviewCancelBody = crate::requests::review::ReviewCancelRequest;
