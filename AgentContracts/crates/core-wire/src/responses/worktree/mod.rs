#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum WorktreeExitResponseAction {
    #[serde(rename = "keep")]
    Keep,
    #[serde(rename = "remove")]
    Remove,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema", "$id" = "#/components/schemas/WorktreeExitResponse"))]
pub struct WorktreeExitResponse {
    pub action: WorktreeExitResponseAction,
    #[serde(rename = "originalCwd")]
    pub original_cwd: String,
    #[serde(rename = "worktreePath")]
    pub worktree_path: String,
    #[serde(
        rename = "worktreeBranch",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub worktree_branch: Option<String>,
    #[serde(
        rename = "tmuxSessionName",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub tmux_session_name: Option<String>,
    #[serde(
        rename = "discardedFiles",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub discarded_files: Option<f64>,
    #[serde(
        rename = "discardedCommits",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required, transform = crate::openapi_support::without_number_format)]
    pub discarded_commits: Option<f64>,
    pub message: String,
}

#[doc = "POST /worktree/exit (`worktree.exit`). 200 application/json. 退出操作结果（包含恢复的原始目录、worktree 路径等信息）"]
pub type WorktreeExitResponse200 = crate::responses::worktree::WorktreeExitResponse;
