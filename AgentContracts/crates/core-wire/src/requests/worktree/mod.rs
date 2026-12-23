#[doc = "\"keep\" 保留 worktree 和分支；\"remove\" 删除两者"]
#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[schemars(inline)]
pub enum WorktreeExitBodyAction {
    #[serde(rename = "keep")]
    Keep,
    #[serde(rename = "remove")]
    Remove,
}

#[derive(
    Clone, Debug, PartialEq, ::serde::Deserialize, ::serde::Serialize, ::schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
#[schemars(extend("$schema" = "https://json-schema.org/draft/2020-12/schema"))]
#[schemars(inline)]
pub struct WorktreeExitBody {
    #[doc = "\"keep\" 保留 worktree 和分支；\"remove\" 删除两者"]
    pub action: WorktreeExitBodyAction,
    #[doc = "仅 action 为 \"remove\" 时有意义。worktree 有未提交文件或未合并提交时，须设为 true 才会执行删除。"]
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::openapi_support::present"
    )]
    #[schemars(required)]
    pub discard_changes: Option<bool>,
}
