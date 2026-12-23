//! 实例快照的 serde 兼容：旧快照缺少字段时按未声明读出，旧的顶层模型字段被忽略。

use agent_runtime_contracts::execution_and_scheduling::AgentContext;
use serde_json::json;

#[test]
fn old_agent_context_snapshot_deserializes_without_unknown_fields_failing() {
    let mut snapshot = serde_json::to_value(AgentContext::default()).unwrap();
    let object = snapshot
        .as_object_mut()
        .expect("agent context serializes to an object");
    // 已删除的历史字段：旧快照里还带着它，反序列化必须照常通过。
    object.insert("inheritance_tree".into(), json!(null));
    // 旧快照把模型放在顶层：字段已迁移到 presenter，读取方按未声明处理且不报错。
    object.insert(
        "model".into(),
        json!({
            "provider": "zhipu",
            "model": "glm5.4",
            "reasoning_effort": null,
            "max_tokens": null,
        }),
    );

    let context: AgentContext = serde_json::from_value(snapshot).unwrap();
    assert_eq!(
        context.presenter.model, None,
        "a top-level model of an old snapshot is not migrated into the presenter"
    );
}
