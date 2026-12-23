#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkflowInfo"))]
pub struct WorkflowInfo {
    pub name: String,
    pub description: String,
    #[serde(
        rename = "argumentHint",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub argument_hint: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub source: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub version: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub aliases: Option<Vec<String>>,
    #[serde(
        rename = "allowedTools",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub allowed_tools: Option<Vec<String>>,
    #[serde(
        rename = "disallowedTools",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub disallowed_tools: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub model: Option<String>,
    #[serde(
        rename = "isHidden",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub is_hidden: Option<bool>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkflowRunArtifact"))]
pub struct WorkflowRunArtifact {
    #[serde(rename = "runId")]
    pub run_id: String,
    #[serde(
        rename = "taskId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub task_id: Option<String>,
    #[serde(rename = "workflowName")]
    pub workflow_name: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub description: Option<String>,
    pub status: String,
    #[serde(rename = "scriptPath")]
    pub script_path: String,
    #[serde(rename = "journalPath")]
    pub journal_path: String,
    #[serde(rename = "transcriptSubdir")]
    pub transcript_subdir: String,
    #[serde(rename = "agentCount")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub agent_count: f64,
    #[serde(rename = "totalTokens")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total_tokens: f64,
    #[serde(rename = "totalToolCalls")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total_tool_calls: f64,
    #[serde(rename = "durationMs")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub duration_ms: f64,
    #[serde(rename = "startTime")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub start_time: f64,
    #[serde(
        rename = "endTime",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub end_time: Option<f64>,
    pub timestamp: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub error: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkflowTemplatesResponse"))]
pub struct WorkflowTemplatesResponse {
    pub workflows: Vec<crate::responses::workflow::WorkflowInfo>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkflowRunsListResponse"))]
pub struct WorkflowRunsListResponse {
    pub runs: Vec<crate::responses::workflow::WorkflowRunArtifact>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum WorkflowRunResponseStatus {
    #[serde(rename = "running")]
    Running,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkflowRunResponse"))]
pub struct WorkflowRunResponse {
    #[serde(rename = "workflowName")]
    pub workflow_name: String,
    pub status: WorkflowRunResponseStatus,
    pub input: String,
    pub session_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkflowAbortResponse"))]
pub struct WorkflowAbortResponse {
    #[serde(rename = "runId")]
    pub run_id: String,
    pub aborted: bool,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkflowSkipAgentResponse"))]
pub struct WorkflowSkipAgentResponse {
    #[serde(rename = "runId")]
    pub run_id: String,
    #[serde(rename = "agentId")]
    pub agent_id: String,
    pub skipped: bool,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkflowRetryAgentResponse"))]
pub struct WorkflowRetryAgentResponse {
    #[serde(rename = "runId")]
    pub run_id: String,
    #[serde(rename = "agentId")]
    pub agent_id: String,
    pub retried: bool,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkflowPhase"))]
pub struct WorkflowPhase {
    pub title: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub detail: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkflowBudgetSummary"))]
pub struct WorkflowBudgetSummary {
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total: Option<f64>,
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub spent: f64,
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub remaining: Option<f64>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkflowRunDetail"))]
pub struct WorkflowRunDetail {
    #[serde(rename = "runId")]
    pub run_id: String,
    #[serde(
        rename = "taskId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub task_id: Option<String>,
    #[serde(rename = "workflowName")]
    pub workflow_name: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub description: Option<String>,
    pub status: String,
    #[serde(rename = "scriptPath")]
    pub script_path: String,
    #[doc = "脚本快照路径。仅在持久化 artifact 中有值，live task 转换时可能缺失"]
    #[serde(
        rename = "scriptSnapshot",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub script_snapshot: Option<String>,
    #[serde(rename = "journalPath")]
    pub journal_path: String,
    #[doc = "输出路径。仅在持久化 artifact 中有值，live task 转换时可能缺失"]
    #[serde(
        rename = "outputPath",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub output_path: Option<String>,
    #[serde(rename = "transcriptSubdir")]
    pub transcript_subdir: String,
    #[serde(
        rename = "resumeFromRunId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub resume_from_run_id: Option<String>,
    #[serde(rename = "agentCount")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub agent_count: f64,
    #[serde(rename = "totalTokens")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total_tokens: f64,
    #[serde(rename = "totalToolCalls")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total_tool_calls: f64,
    #[serde(
        rename = "cacheHits",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub cache_hits: Option<f64>,
    #[serde(
        rename = "childWorkflowCount",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub child_workflow_count: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(with = "crate::responses::workflow::WorkflowBudgetSummary")]
    pub budget: Option<crate::responses::workflow::WorkflowBudgetSummary>,
    pub logs: Vec<String>,
    pub phases: Vec<crate::responses::workflow::WorkflowPhase>,
    #[serde(
        rename = "patternHints",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub pattern_hints: Option<Vec<String>>,
    #[serde(rename = "workflowProgress")]
    #[schemars(transform = crate::openapi_support::unconstrained_items)]
    pub workflow_progress: Vec<::serde_json::Value>,
    #[serde(rename = "durationMs")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub duration_ms: f64,
    #[serde(rename = "startTime")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub start_time: f64,
    #[serde(
        rename = "endTime",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub end_time: Option<f64>,
    pub timestamp: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    #[schemars(transform = crate::openapi_support::object_schema)]
    pub result: Option<::serde_json::Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub error: Option<String>,
}

#[doc = "GET /workflow/templates (`workflow.templates`). 200 application/json. 工作流模板列表"]
pub type WorkflowTemplatesResponse200 = crate::responses::workflow::WorkflowTemplatesResponse;

#[doc = "GET /workflow/list (`workflow.list`). 200 application/json. 工作流运行历史列表"]
pub type WorkflowListResponse200 = crate::responses::workflow::WorkflowRunsListResponse;

#[doc = "POST /workflow/{workflowName}/run (`workflow.run`). 200 application/json. 工作流已提交执行"]
pub type WorkflowRunResponse200 = crate::responses::workflow::WorkflowRunResponse;

#[doc = "GET /workflow/{runId} (`workflow.getInstance`). 200 application/json. 工作流运行详情（含阶段、日志、预算、进度等）"]
pub type WorkflowGetInstanceResponse200 = crate::responses::workflow::WorkflowRunDetail;

#[doc = "POST /workflow/{runId}/abort (`workflow.abort`). 200 application/json. 终止结果"]
pub type WorkflowAbortResponse200 = crate::responses::workflow::WorkflowAbortResponse;

#[doc = "POST /workflow/{runId}/agents/{agentId}/skip (`workflow.skipAgent`). 200 application/json. 跳过结果"]
pub type WorkflowSkipAgentResponse200 = crate::responses::workflow::WorkflowSkipAgentResponse;

#[doc = "POST /workflow/{runId}/agents/{agentId}/retry (`workflow.retryAgent`). 200 application/json. 重试结果"]
pub type WorkflowRetryAgentResponse200 = crate::responses::workflow::WorkflowRetryAgentResponse;
