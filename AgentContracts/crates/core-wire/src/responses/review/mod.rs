#[doc = "review 已在后台启动"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum ReviewStartedResponseStatus {
    #[serde(rename = "running")]
    Running,
}

#[doc = "ReviewStartedResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ReviewStartedResponse"))]
pub struct ReviewStartedResponse {
    #[doc = "后台 review 任务 ID，用于订阅事件流和取消"]
    #[serde(rename = "reviewId")]
    pub review_id: String,
    #[doc = "review 已在后台启动"]
    pub status: ReviewStartedResponseStatus,
}

#[doc = "ReviewCancelResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ReviewCancelResponse"))]
pub struct ReviewCancelResponse {
    #[doc = "是否成功取消"]
    pub cancelled: bool,
    #[doc = "消息"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub message: Option<String>,
}

#[doc = "POST /session/{sessionID}/review (`review.local_review`). 200 application/json. 异步启动响应，包含 reviewId 用于后续订阅事件流和取消"]
pub type ReviewLocalReviewResponse200 = crate::responses::review::ReviewStartedResponse;

#[doc = "POST /session/{sessionID}/review/{reviewId}/cancel (`review.cancel`). 200 application/json. 取消结果"]
pub type ReviewCancelResponse200 = crate::responses::review::ReviewCancelResponse;
