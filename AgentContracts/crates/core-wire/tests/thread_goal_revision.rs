//! 验证线程目标（ThreadGoalValue）的版本号在对外传输中的缺省与往返行为。

use core_wire::responses::session::ThreadGoalValue;
use serde_json::{Value, json};

/// 一份不含 `revision` 的目标，代表版本号加入之前的服务输出。
fn goal_without_revision() -> Value {
    json!({
        "threadId": "thread-1",
        "goalId": "goal-1",
        "objective": "完成目标",
        "status": "active",
        "tokenBudget": null,
        "tokensUsed": 0.0,
        "timeUsedSeconds": 0.0,
        "turnsEvaluated": 0.0,
        "createdAt": 1.0,
        "updatedAt": 1.0
    })
}

#[test]
fn a_goal_without_a_revision_is_read_as_revision_zero() {
    let goal: ThreadGoalValue = serde_json::from_value(goal_without_revision()).unwrap();
    assert_eq!(goal.revision, 0.0);
}

#[test]
fn a_stored_revision_round_trips_through_json() {
    let mut wire = goal_without_revision();
    wire["revision"] = json!(7.0);
    let goal: ThreadGoalValue = serde_json::from_value(wire).unwrap();
    assert_eq!(goal.revision, 7.0);
    assert_eq!(serde_json::to_value(&goal).unwrap()["revision"], json!(7.0));
}

#[test]
fn revision_is_always_serialized_even_when_it_is_zero() {
    // 旧服务省略该字段；新服务读到缺省值后重新输出时不能跟着省略，否则读取方无从区分。
    let goal: ThreadGoalValue = serde_json::from_value(goal_without_revision()).unwrap();
    assert_eq!(serde_json::to_value(&goal).unwrap()["revision"], json!(0.0));
}

#[test]
fn the_goal_schema_declares_revision_as_a_number_with_a_default() {
    // 与同一结构里其他可选键一致：旧服务可以省略 `revision`，因此它不进 `required`；
    // 出现时是一个不带 format 的数字，缺省值为 0。
    let schema = serde_json::to_value(schemars::schema_for!(ThreadGoalValue)).unwrap();
    let revision = &schema["properties"]["revision"];
    assert_eq!(revision["type"], json!("number"));
    assert_eq!(revision["default"], json!(0.0));
    assert!(revision.get("format").is_none());
    assert!(
        !schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("revision"))
    );
}
