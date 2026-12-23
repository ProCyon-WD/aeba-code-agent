#[doc = "ExportResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/ExportResponse"))]
pub struct ExportResponse {
    #[serde(rename = "filePath")]
    pub file_path: String,
    pub filename: String,
    #[serde(rename = "messageCount")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub message_count: f64,
    #[serde(rename = "byteSize")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub byte_size: f64,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(transform = crate::openapi_support::singleton_const)]
#[schemars(inline)]
pub enum GoalCheckpointPolicySource {
    #[serde(rename = "objective")]
    Objective,
}

#[doc = "GoalCheckpointPolicySchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/GoalCheckpointPolicy"))]
pub struct GoalCheckpointPolicy {
    #[serde(rename = "stageBoundaryPause")]
    pub stage_boundary_pause: bool,
    pub source: GoalCheckpointPolicySource,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum GoalLatestEvaluationResult {
    #[serde(rename = "satisfied")]
    Satisfied,
    #[serde(rename = "needs_revision")]
    NeedsRevision,
    #[serde(rename = "blocked")]
    Blocked,
    #[serde(rename = "failed")]
    Failed,
}

#[doc = "GoalLatestEvaluationSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/GoalLatestEvaluation"))]
pub struct GoalLatestEvaluation {
    pub result: GoalLatestEvaluationResult,
    pub reason: String,
    #[serde(rename = "evaluatedAt")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub evaluated_at: f64,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum ThreadGoalValueStatus {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "paused")]
    Paused,
    #[serde(rename = "budget_limited")]
    BudgetLimited,
    #[serde(rename = "complete")]
    Complete,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ThreadGoalValue {
    #[serde(rename = "threadId")]
    pub thread_id: String,
    #[serde(rename = "goalId")]
    pub goal_id: String,
    pub objective: String,
    pub status: ThreadGoalValueStatus,
    #[serde(
        rename = "tokenBudget",
        deserialize_with = "crate::openapi_support::nullable"
    )]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub token_budget: Option<f64>,
    #[serde(
        rename = "checkpointPolicy",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(with = "crate::responses::session::GoalCheckpointPolicy")]
    pub checkpoint_policy: Option<crate::responses::session::GoalCheckpointPolicy>,
    #[serde(rename = "tokensUsed")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub tokens_used: f64,
    #[serde(rename = "timeUsedSeconds")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub time_used_seconds: f64,
    #[serde(rename = "turnsEvaluated")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub turns_evaluated: f64,
    #[serde(
        rename = "consecutiveCompletionRejections",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub consecutive_completion_rejections: Option<f64>,
    #[serde(
        rename = "consecutiveEvaluationFailures",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub consecutive_evaluation_failures: Option<f64>,
    #[serde(
        rename = "latestEvaluation",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(with = "crate::responses::session::GoalLatestEvaluation")]
    pub latest_evaluation: Option<crate::responses::session::GoalLatestEvaluation>,
    #[serde(rename = "createdAt")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub created_at: f64,
    #[serde(rename = "updatedAt")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub updated_at: f64,
    #[serde(
        rename = "continuationPrompt",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub continuation_prompt: Option<String>,
    /// 目标的版本号：每次写入加一，用于并发控制；旧服务不输出该字段时按 0 读取。
    #[serde(rename = "revision", default)]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub revision: f64,
}

#[doc = "ThreadGoalSchema"]
pub type ThreadGoal = Option<ThreadGoalValue>;

#[doc = "ThreadGoalSchema"]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "ThreadGoal", extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
pub struct ThreadGoalSchema(
    #[schemars(with = "crate::openapi_support::NullableUnion<ThreadGoalValue>")] pub ThreadGoal,
);

#[doc = "RecapTokenUsageSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/RecapTokenUsage"))]
pub struct RecapTokenUsage {
    #[serde(rename = "inputTokens")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub input_tokens: f64,
    #[serde(rename = "outputTokens")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub output_tokens: f64,
    #[serde(rename = "cacheReadInputTokens")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub cache_read_input_tokens: f64,
    #[serde(rename = "cacheCreationInputTokens")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub cache_creation_input_tokens: f64,
    #[serde(rename = "cacheHitRate")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub cache_hit_rate: f64,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum RecapResponseResult {
    #[serde(rename = "ok")]
    Ok,
    #[serde(rename = "api-error")]
    ApiError,
    #[serde(rename = "no-turn")]
    NoTurn,
    #[serde(rename = "aborted")]
    Aborted,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum RecapResponseLanguage {
    #[serde(rename = "zh")]
    Zh,
    #[serde(rename = "en")]
    En,
}

#[doc = "RecapResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/RecapResponse"))]
pub struct RecapResponse {
    pub result: RecapResponseResult,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub text: Option<Option<String>>,
    #[serde(rename = "operationId")]
    pub operation_id: String,
    #[serde(rename = "sessionId")]
    pub session_id: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub model: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(with = "crate::openapi_support::NullableUnion<RecapResponseLanguage>")]
    pub language: Option<Option<RecapResponseLanguage>>,
    #[serde(
        rename = "durationMs",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub duration_ms: Option<Option<f64>>,
    #[serde(
        rename = "tokenUsage",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(
        with = "crate::openapi_support::NullableUnion<crate::responses::session::RecapTokenUsage>"
    )]
    pub token_usage: Option<Option<crate::responses::session::RecapTokenUsage>>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum UltraplanResponseResult {
    #[serde(rename = "ok")]
    Ok,
    #[serde(rename = "error")]
    Error,
}

#[doc = "UltraplanResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/UltraplanResponse"))]
pub struct UltraplanResponse {
    pub result: UltraplanResponseResult,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub message: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum RecoveryCandidateErrorType {
    #[serde(rename = "rate_limit")]
    RateLimit,
    #[serde(rename = "api_error")]
    ApiError,
    #[serde(rename = "process_crashed")]
    ProcessCrashed,
    #[serde(rename = "no_response_requested")]
    NoResponseRequested,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum RecoveryCandidateStatus {
    #[serde(rename = "recommended_retry")]
    RecommendedRetry,
    #[serde(rename = "manual_retry")]
    ManualRetry,
}

#[doc = "RecoveryCandidateSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/RecoveryCandidate"))]
pub struct RecoveryCandidate {
    #[serde(rename = "agentId")]
    pub agent_id: String,
    #[serde(rename = "apiError")]
    pub api_error: bool,
    #[serde(rename = "errorType")]
    pub error_type: RecoveryCandidateErrorType,
    pub status: RecoveryCandidateStatus,
    pub summary: String,
}

#[doc = "RecoveryCandidateArraySchema"]
pub type RecoveryCandidateArray = Vec<crate::responses::session::RecoveryCandidate>;

#[doc = "RecoveryCandidateArraySchema"]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "RecoveryCandidateArray", extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
pub struct RecoveryCandidateArraySchema(pub RecoveryCandidateArray);

#[doc = "RecoveryAttemptResultSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/RecoveryAttemptResult"))]
pub struct RecoveryAttemptResult {
    #[serde(rename = "agentId")]
    pub agent_id: String,
    pub success: bool,
    #[serde(
        rename = "outputFile",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub output_file: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub error: Option<Option<String>>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum RecoveryStatusEntryErrorType {
    #[serde(rename = "rate_limit")]
    RateLimit,
    #[serde(rename = "api_error")]
    ApiError,
    #[serde(rename = "process_crashed")]
    ProcessCrashed,
    #[serde(rename = "no_response_requested")]
    NoResponseRequested,
}

#[doc = "RecoveryStatusEntrySchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/RecoveryStatusEntry"))]
pub struct RecoveryStatusEntry {
    #[serde(rename = "agentId")]
    pub agent_id: String,
    #[serde(rename = "errorType")]
    pub error_type: RecoveryStatusEntryErrorType,
    pub recovered: bool,
    #[serde(
        rename = "outputFile",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub output_file: Option<Option<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub error: Option<Option<String>>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum RecoveryStatusPayloadValueKind {
    #[serde(rename = "subagent_recovery_notification")]
    SubagentRecoveryNotification,
    #[serde(rename = "background_task_status")]
    BackgroundTaskStatus,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct RecoveryStatusPayloadValue {
    pub kind: RecoveryStatusPayloadValueKind,
    #[serde(rename = "resumeEntries")]
    pub resume_entries: Vec<crate::responses::session::RecoveryStatusEntry>,
}

#[doc = "RecoveryStatusPayloadSchema"]
pub type RecoveryStatusPayload = Option<RecoveryStatusPayloadValue>;

#[doc = "RecoveryStatusPayloadSchema"]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "RecoveryStatusPayload", extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
pub struct RecoveryStatusPayloadSchema(
    #[schemars(with = "crate::openapi_support::NullableUnion<RecoveryStatusPayloadValue>")]
    pub  RecoveryStatusPayload,
);

#[doc = "RecoveryPipelineResultSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/RecoveryPipelineResult"))]
pub struct RecoveryPipelineResult {
    pub attempts: Vec<crate::responses::session::RecoveryAttemptResult>,
    /// 已废弃：恢复响应不再携带状态载荷。
    ///
    /// 字段保留只为兼容既有客户端：发布方可以省略，读取方必须容忍缺失或 `null`。
    /// 新调用方不要依赖它，也不要据它判断恢复结果。
    #[deprecated(note = "the recovery response no longer carries a status payload")]
    #[serde(
        rename = "statusPayload",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(with = "crate::responses::session::RecoveryStatusPayloadSchema")]
    pub status_payload: crate::responses::session::RecoveryStatusPayload,
    #[serde(rename = "rejectedAgentIds")]
    pub rejected_agent_ids: Vec<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct WorkingDirectoryListDirectoriesItem {
    pub path: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub source: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkingDirectoryList"))]
pub struct WorkingDirectoryList {
    #[doc = "当前所有额外工作目录"]
    pub directories: Vec<WorkingDirectoryListDirectoriesItem>,
}

#[doc = "SessionCdResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SessionCdResponse"))]
pub struct SessionCdResponse {
    #[doc = "Updated session after directory change"]
    pub session: crate::responses::session::Session,
    #[doc = "Previous working directory"]
    #[serde(rename = "previousDirectory")]
    pub previous_directory: String,
    #[doc = "New working directory"]
    pub directory: String,
    #[doc = "Whether the directory was trusted"]
    pub trusted: bool,
}

#[doc = "SideQuestionUsageSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SideQuestionUsage"))]
pub struct SideQuestionUsage {
    #[serde(rename = "inputTokens")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub input_tokens: f64,
    #[serde(rename = "outputTokens")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub output_tokens: f64,
    #[serde(rename = "cacheReadInputTokens")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub cache_read_input_tokens: f64,
    #[serde(rename = "cacheCreationInputTokens")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub cache_creation_input_tokens: f64,
}

#[doc = "执行结果"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum SideQuestionResponseResult {
    #[serde(rename = "ok")]
    Ok,
    #[serde(rename = "api-error")]
    ApiError,
    #[serde(rename = "no-response")]
    NoResponse,
}

#[doc = "SideQuestionResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SideQuestionResponse"))]
pub struct SideQuestionResponse {
    #[doc = "执行结果"]
    pub result: SideQuestionResponseResult,
    #[doc = "LLM 回答文本"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub response: Option<Option<String>>,
    #[doc = "会话 ID"]
    #[serde(rename = "sessionId")]
    pub session_id: String,
    #[doc = "token 用量"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    pub usage: Option<Option<crate::responses::session::SideQuestionUsage>>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SuggestionResponse"))]
pub struct SuggestionResponse {
    #[doc = "建议文本，为 null 表示被抑制"]
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    pub suggestion: Option<String>,
    #[doc = "建议变体标识（user_intent 或 stated_intent）"]
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    pub prompt_id: Option<String>,
    #[doc = "生成请求 ID（用于遥测关联）"]
    #[serde(deserialize_with = "crate::openapi_support::nullable")]
    pub generation_request_id: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct WorkingTreeDiffResponseStats {
    #[serde(rename = "filesCount")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub files_count: f64,
    #[serde(rename = "linesAdded")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub lines_added: f64,
    #[serde(rename = "linesRemoved")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub lines_removed: f64,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct WorkingTreeDiffResponseFilesItemHunksItem {
    #[serde(rename = "oldStart")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub old_start: f64,
    #[serde(rename = "oldLines")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub old_lines: f64,
    #[serde(rename = "newStart")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub new_start: f64,
    #[serde(rename = "newLines")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub new_lines: f64,
    pub lines: Vec<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct WorkingTreeDiffResponseFilesItem {
    pub path: String,
    #[serde(rename = "linesAdded")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub lines_added: f64,
    #[serde(rename = "linesRemoved")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub lines_removed: f64,
    #[serde(rename = "isBinary")]
    pub is_binary: bool,
    #[serde(rename = "isLargeFile")]
    pub is_large_file: bool,
    #[serde(rename = "isTruncated")]
    pub is_truncated: bool,
    #[serde(
        rename = "isUntracked",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub is_untracked: Option<bool>,
    #[serde(
        rename = "isNewFile",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub is_new_file: Option<bool>,
    pub hunks: Vec<WorkingTreeDiffResponseFilesItemHunksItem>,
}

#[doc = "WorkingTreeDiffResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorkingTreeDiffResponse"))]
pub struct WorkingTreeDiffResponse {
    pub stats: WorkingTreeDiffResponseStats,
    pub files: Vec<WorkingTreeDiffResponseFilesItem>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct TurnDiffSummaryArrayValueItemStats {
    #[serde(rename = "filesChanged")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub files_changed: f64,
    #[serde(rename = "linesAdded")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub lines_added: f64,
    #[serde(rename = "linesRemoved")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub lines_removed: f64,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct TurnDiffSummaryArrayValueItem {
    #[serde(rename = "turnIndex")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub turn_index: f64,
    #[serde(
        rename = "messageID",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub message_id: Option<String>,
    #[serde(rename = "userPromptPreview")]
    pub user_prompt_preview: String,
    pub timestamp: String,
    pub stats: TurnDiffSummaryArrayValueItemStats,
}

#[doc = "TurnDiffSummaryArraySchema"]
pub type TurnDiffSummaryArray = Vec<TurnDiffSummaryArrayValueItem>;

#[doc = "TurnDiffSummaryArraySchema"]
#[derive(schemars::JsonSchema)]
#[schemars(rename = "TurnDiffSummaryArray", extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
pub struct TurnDiffSummaryArraySchema(pub TurnDiffSummaryArray);

#[doc = "SessionHistoryEntrySchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SessionHistoryEntry"))]
pub struct SessionHistoryEntry {
    #[doc = "用户输入的显示文本（含模式前缀如 ! /）"]
    pub display: String,
    #[doc = "提交时间戳（ms epoch）"]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub timestamp: f64,
}

#[doc = "SessionHistoryResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/SessionHistoryResponse"))]
pub struct SessionHistoryResponse {
    #[doc = "历史条目（最新在前，当前会话优先）"]
    pub entries: Vec<crate::responses::session::SessionHistoryEntry>,
}

#[doc = "StatusLineResponseSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/StatusLineResponse"))]
pub struct StatusLineResponse {
    #[doc = "命令 stdout 输出（trim 后），未配置或失败时为 undefined"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub output: Option<String>,
    #[doc = "命令是否执行成功（exit code 0）"]
    pub succeeded: bool,
    #[doc = "执行的命令字符串"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub command: Option<String>,
}

#[doc = "POST /session/{sessionID}/activate (`session.setActive`). 200 application/json. 设置结果"]
pub type SessionSetActiveResponse200 = crate::responses::instance::BooleanResponse;

#[doc = "POST /session/{sessionID}/working-directory (`session.addWorkingDirectory`). 200 application/json. 更新后的工作目录列表"]
pub type SessionAddWorkingDirectoryResponse200 = crate::responses::session::WorkingDirectoryList;

#[doc = "DELETE /session/{sessionID}/working-directory (`session.remove_directory`). 200 application/json. 删除后的剩余工作目录列表"]
pub type SessionRemoveDirectoryResponse200 = crate::responses::session::WorkingDirectoryList;

#[doc = "POST /session/{sessionID}/export (`session.export`). 200 application/json. Export result with file path and metadata"]
pub type SessionExportResponse200 = crate::responses::session::ExportResponse;

#[doc = "POST /session/{sessionID}/cd (`session.cd`). 200 application/json. 切换后的会话与目录信息"]
pub type SessionCdResponse200 = crate::responses::session::SessionCdResponse;

#[doc = "POST /session/{sessionID}/goal (`session.goal.action`). 200 application/json. ThreadGoal result (null for show/clear with no goal)"]
pub type SessionGoalActionResponse200 = crate::responses::session::ThreadGoal;

#[doc = "POST /session/{sessionID}/recap (`session.recap`). 200 application/json. Recap result (model/language/duration/tokenUsage go via SSE)"]
pub type SessionRecapResponse200 = crate::responses::session::RecapResponse;

#[doc = "GET /session/{sessionID}/subagent-recovery/candidates (`session.subagent_recovery_list`). 200 application/json. Array of recovery candidates"]
pub type SessionSubagentRecoveryListResponse200 = crate::responses::session::RecoveryCandidateArray;

#[doc = "POST /session/{sessionID}/subagent-recovery (`session.resumeSubagent`). 200 application/json. Recovery pipeline result"]
pub type SessionResumeSubagentResponse200 = crate::responses::session::RecoveryPipelineResult;

#[doc = "POST /session/{sessionID}/suggestion (`session.suggestion`). 200 application/json. 建议生成结果"]
pub type SessionSuggestionResponse200 = crate::responses::session::SuggestionResponse;

#[doc = "POST /session/{sessionID}/side-question (`session.side_question`). 200 application/json. 侧问题响应结果"]
pub type SessionSideQuestionResponse200 = crate::responses::session::SideQuestionResponse;

#[doc = "GET /session/{sessionID}/working-tree-diff (`session.workingTreeDiff`). 200 application/json. Working tree diff with stats and structured hunks per file"]
pub type SessionWorkingTreeDiffResponse200 = crate::responses::session::WorkingTreeDiffResponse;

#[doc = "GET /session/{sessionID}/turn-diffs/summary (`session.turnDiffSummary`). 200 application/json. Array of turn diff summaries (no files/hunks)"]
pub type SessionTurnDiffSummaryResponse200 = crate::responses::session::TurnDiffSummaryArray;

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum ReviewRuleCreateResponse200Result {
    #[serde(rename = "ok")]
    Ok,
    #[serde(rename = "not-programming-standard")]
    NotProgrammingStandard,
    #[serde(rename = "invalid")]
    Invalid,
    #[serde(rename = "error")]
    Error,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(inline)]
#[doc = "ReviewRuleCreateResponseSchema"]
pub struct ReviewRuleCreateResponse200 {
    pub result: ReviewRuleCreateResponse200Result,
    #[doc = "创建的规则集 ID"]
    #[serde(
        rename = "ruleSetId",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub rule_set_id: Option<String>,
    #[doc = "创建的规则数量"]
    #[serde(
        rename = "ruleCount",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub rule_count: Option<f64>,
    #[doc = "规则集文件写入路径"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub target: Option<String>,
    #[doc = "失败原因（result 非 ok 时）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub reason: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum ReviewRuleListResponse200RuleSetsItemScope {
    #[serde(rename = "project")]
    Project,
    #[serde(rename = "user")]
    User,
}

#[doc = "ReviewRuleListRowSchema"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(inline)]
pub struct ReviewRuleListResponse200RuleSetsItem {
    pub id: String,
    pub scope: ReviewRuleListResponse200RuleSetsItemScope,
    pub effective: bool,
    pub version: String,
    pub language: Vec<String>,
    #[serde(rename = "enabledRuleCount")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub enabled_rule_count: f64,
    #[serde(rename = "totalRuleCount")]
    #[schemars(transform = crate::openapi_support::without_number_format)]
    pub total_rule_count: f64,
    pub diagnostics: Vec<String>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(inline)]
#[doc = "ReviewRuleListResponseSchema"]
pub struct ReviewRuleListResponse200 {
    #[serde(rename = "ruleSets")]
    pub rule_sets: Vec<ReviewRuleListResponse200RuleSetsItem>,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(inline)]
#[doc = "ReviewRuleDeleteResponseSchema"]
pub struct ReviewRuleDeleteResponse200 {
    pub removed: bool,
    #[serde(rename = "ruleSetId")]
    pub rule_set_id: String,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum CommitCommandResponse200Kind {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "forwardToModel")]
    ForwardToModel,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(inline)]
#[doc = "CommitResponseSchema"]
pub struct CommitCommandResponse200 {
    pub kind: CommitCommandResponse200Kind,
    #[doc = "规则管理结果文本（kind=text 时返回）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub value: Option<String>,
    #[doc = "commit prompt 内容（kind=forwardToModel 时返回）"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub content: Option<String>,
}

#[doc = "GET /session/history (`session.history`). 200 application/json. History entries (newest first, current session prioritized)"]
pub type SessionHistoryResponse200 = crate::responses::session::SessionHistoryResponse;

#[doc = "POST /session/{sessionID}/ultraplan (`session.ultraplan`). 200 application/json. Ultraplan result"]
pub type SessionUltraplanResponse200 = crate::responses::session::UltraplanResponse;

#[doc = "POST /session/{sessionID}/statusline (`session.statusline`). 200 application/json. StatusLine 执行结果"]
pub type SessionStatuslineResponse200 = crate::responses::session::StatusLineResponse;
