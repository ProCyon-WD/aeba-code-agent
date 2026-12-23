#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum TaskResourceStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "cancelled")]
    Cancelled,
}

#[doc = "TaskResourceSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/TaskResource"))]
pub struct TaskResource {
    pub id: String,
    pub kind: String,
    pub status: TaskResourceStatus,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub session_id: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub prompt_id: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub title: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub output_summary: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[doc = "TaskResourceArraySchema"]
pub type TaskResourceArray = Vec<crate::responses::task::TaskResource>;

#[doc = "TaskResourceArraySchema"]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "TaskResourceArray", extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
pub struct TaskResourceArraySchema(pub TaskResourceArray);

#[doc = "GET /task (`task.list`). 200 application/json. 运行时任务列表"]
pub type TaskListResponse200 = crate::responses::task::TaskResourceArray;

#[doc = "GET /task/{taskId} (`task.get`). 200 application/json. 任务详情"]
pub type TaskGetResponse200 = crate::responses::task::TaskResource;

#[doc = "POST /task/{taskId}/cancel (`task.cancel`). 200 application/json. 取消后的任务状态"]
pub type TaskCancelResponse200 = crate::responses::task::TaskResource;
