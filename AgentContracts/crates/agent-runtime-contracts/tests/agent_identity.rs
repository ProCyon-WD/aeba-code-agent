//! 实例身份装配：根代理与子代理的取值规则，以及继承位置的透传。

use agent_runtime_contracts::execution_and_scheduling::{
    AgentId, AgentIdentity, AgentInstanceId, AgentOptions, InstanceLineage, RuntimeId,
    identity_for_instance,
};
use core_contracts::SessionId;

fn root_options(session: &str) -> AgentOptions {
    AgentOptions::new(AgentId::from(session), "main")
}

fn child_options(parent: &str) -> AgentOptions {
    let mut options = AgentOptions::new(AgentId::from("child"), "worker");
    options.parent_agent_id = Some(AgentId::from(parent));
    options
}

#[test]
fn a_root_instance_owns_the_main_session_and_agent() {
    let identity = identity_for_instance(
        RuntimeId::from("runtime"),
        AgentInstanceId::from("runtime-i1"),
        &SessionId::from("main"),
        InstanceLineage::default(),
        &root_options("main"),
    );
    assert_eq!(identity.agent_id.as_str(), "main");
    assert_eq!(identity.main_agent_id.as_str(), "main");
    assert_eq!(identity.session_id.as_str(), "main");
    assert_eq!(identity.main_session_id.as_str(), "main");
    assert_eq!(identity.parent_agent_id, None);
    assert_eq!(identity.parent_session_id, None);
    assert!(!identity.is_descendant());
}

#[test]
fn a_child_instance_carries_the_lineage_it_was_given() {
    let identity = identity_for_instance(
        RuntimeId::from("runtime"),
        AgentInstanceId::from("runtime-i2"),
        &SessionId::from("child"),
        InstanceLineage {
            parent_session_id: Some(SessionId::from("main")),
            main_session_id: Some(SessionId::from("main")),
            main_agent_id: Some("main".into()),
        },
        &child_options("main"),
    );
    assert_eq!(identity.agent_id.as_str(), "child");
    // 寻址仍是它自己的会话；归属指向根。
    assert_eq!(identity.session_id.as_str(), "child");
    assert_eq!(identity.main_session_id.as_str(), "main");
    assert_eq!(identity.main_agent_id.as_str(), "main");
    assert_eq!(
        identity.parent_agent_id.as_ref().map(|id| id.as_str()),
        Some("main")
    );
    assert_eq!(
        identity.parent_session_id.as_ref().map(|id| id.as_str()),
        Some("main")
    );
    assert!(identity.is_descendant());
}

#[test]
fn a_nested_child_keeps_the_original_main_across_levels() {
    let mut options = child_options("middle-agent");
    options.agent_id = AgentId::from("grandchild");
    let identity = identity_for_instance(
        RuntimeId::from("runtime"),
        AgentInstanceId::from("runtime-i3"),
        &SessionId::from("grandchild"),
        InstanceLineage {
            parent_session_id: Some(SessionId::from("middle")),
            main_session_id: Some(SessionId::from("main")),
            main_agent_id: Some("main-agent".into()),
        },
        &options,
    );
    assert_eq!(identity.main_session_id.as_str(), "main");
    assert_eq!(
        identity.parent_session_id.as_ref().map(|id| id.as_str()),
        Some("middle")
    );
    assert_eq!(identity.main_agent_id.as_str(), "main-agent");
}

#[test]
fn an_undeclared_lineage_falls_back_to_the_instance_itself() {
    // 运行时不提供继承位置（根会话查不到）：按"自己就是根"处理，与旧实现里树为空等价。
    let identity = identity_for_instance(
        RuntimeId::from("runtime"),
        AgentInstanceId::from("runtime-i4"),
        &SessionId::from("child"),
        InstanceLineage::default(),
        &child_options("lead"),
    );
    assert_eq!(identity.main_session_id.as_str(), "child");
    assert_eq!(identity.main_agent_id.as_str(), "child");
    assert_eq!(
        identity.parent_agent_id.as_ref().map(|id| id.as_str()),
        Some("lead")
    );
}

#[test]
fn the_declared_source_is_forwarded_only_when_present() {
    let mut options = root_options("main");
    let identity = identity_for_instance(
        RuntimeId::from("runtime"),
        AgentInstanceId::from("runtime-i1"),
        &SessionId::from("main"),
        InstanceLineage::default(),
        &options,
    );
    assert_eq!(identity.source, None);

    options.source = "compact".into();
    let identity = identity_for_instance(
        RuntimeId::from("runtime"),
        AgentInstanceId::from("runtime-i1"),
        &SessionId::from("main"),
        InstanceLineage::default(),
        &options,
    );
    assert_eq!(identity.source.as_deref(), Some("compact"));
}

#[test]
fn an_identity_without_new_fields_round_trips_through_json() {
    // 旧载荷只有三个定位字段：新字段按"未声明"读出，不报错。
    let legacy: AgentIdentity = serde_json::from_str(
        r#"{"runtime_id":"r","agent_instance_id":"i","agent_id":"a","agent_name":"n","agent_type":"t","session_id":"s"}"#,
    )
    .expect("a legacy identity still deserializes");
    assert_eq!(legacy.main_session_id.as_str(), "");
    assert_eq!(legacy.main_agent_id.as_str(), "");
    assert_eq!(legacy.parent_agent_id, None);
    assert_eq!(legacy.parent_session_id, None);
    assert!(!legacy.is_descendant());

    let encoded = serde_json::to_string(&legacy).unwrap();
    let decoded: AgentIdentity = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded, legacy);
}
