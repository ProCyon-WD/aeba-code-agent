//! 验证线程目标（ThreadGoal）的版本号在序列化时的缺省与往返行为。

use context_management_contracts::transcript::transcript::ThreadGoal;

/// 一份不含 `revision` 的旧目标数据，代表版本号加入之前写入的会话。
const LEGACY_GOAL: &str = r#"{
    "threadId": "thread-1",
    "goalId": "goal-1",
    "objective": "完成目标",
    "status": "active",
    "tokenBudget": null,
    "checkpointPolicy": null,
    "tokensUsed": 0,
    "timeUsedSeconds": 0,
    "turnsEvaluated": 0,
    "consecutiveCompletionRejections": 0,
    "consecutiveEvaluationFailures": 0,
    "latestEvaluation": null,
    "createdAt": 1,
    "updatedAt": 1
}"#;

#[test]
fn a_goal_without_a_revision_is_read_as_revision_zero() {
    let goal: ThreadGoal = serde_json::from_str(LEGACY_GOAL).unwrap();
    assert_eq!(goal.revision, 0);
}

#[test]
fn a_stored_revision_round_trips_through_json() {
    let mut value: serde_json::Value = serde_json::from_str(LEGACY_GOAL).unwrap();
    value["revision"] = serde_json::json!(7);
    let goal: ThreadGoal = serde_json::from_value(value).unwrap();
    assert_eq!(goal.revision, 7);
    let encoded = serde_json::to_value(&goal).unwrap();
    assert_eq!(encoded["revision"], serde_json::json!(7));
}
