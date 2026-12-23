//! `task.*` 事件属性的序列化形状：SDK 字段名、内部路由字段的 `_jobs` 前缀与省略规则。

use task_jobs_contracts::{
    TaskEventRouting, TaskNotificationProperties, TaskProgressProperties, TaskStartedProperties,
};

fn routing() -> TaskEventRouting {
    TaskEventRouting::default()
}

#[test]
fn started_serializes_sdk_fields_and_omits_empty_routing() {
    let properties = TaskStartedProperties {
        session_id: "session-1".into(),
        task_id: "sleep_1".into(),
        description: "sleep 30".into(),
        tool_use_id: Some("call_1".into()),
        task_type: Some("local_shell".into()),
        turn_id: Some("turn-1".into()),
        is_resume: None,
        attributes: serde_json::Map::new(),
        routing: routing(),
    };
    let json = serde_json::to_value(&properties).unwrap();
    assert_eq!(json["sessionID"], "session-1");
    assert_eq!(json["task_id"], "sleep_1");
    assert_eq!(json["task_type"], "local_shell");
    assert_eq!(json["turn_id"], "turn-1");
    assert!(json.get("is_resume").is_none());
    assert!(json.get("teammateSessionID").is_none());
    assert!(
        json.get("agent_type").is_none(),
        "no tool-specific key when the tool sends none"
    );
    assert!(json.get(TaskEventRouting::PARENT_FIELD).is_none());
    assert!(json.get(TaskEventRouting::ACKNOWLEDGED_FIELD).is_none());

    let resumed = TaskStartedProperties {
        is_resume: Some(true),
        routing: TaskEventRouting {
            parent_session_id: Some("parent-1".into()),
            acknowledged: false,
        },
        ..properties
    };
    let json = serde_json::to_value(&resumed).unwrap();
    assert_eq!(json["is_resume"], true);
    assert_eq!(json[TaskEventRouting::PARENT_FIELD], "parent-1");
    assert!(json.get(TaskEventRouting::ACKNOWLEDGED_FIELD).is_none());
}

/// 工具自定义字段原样出现在事件上；注册表不认识它们，也不需要为它们改契约。
#[test]
fn tool_attributes_are_flattened_into_the_event() {
    let mut attributes = serde_json::Map::new();
    attributes.insert("agent_type".into(), "general-purpose".into());
    attributes.insert("workflow_name".into(), "my-workflow".into());
    attributes.insert("parent_agent_id".into(), "agent_xxx".into());
    attributes.insert("run_id".into(), "wf_xxx".into());
    let properties = TaskStartedProperties {
        session_id: "session-1".into(),
        task_id: "sleep_1".into(),
        description: "run the workflow".into(),
        tool_use_id: Some("call_1".into()),
        task_type: Some("local_agent".into()),
        turn_id: None,
        is_resume: None,
        attributes,
        routing: routing(),
    };
    let json = serde_json::to_value(&properties).unwrap();
    assert_eq!(json["agent_type"], "general-purpose");
    assert_eq!(json["workflow_name"], "my-workflow");
    assert_eq!(json["parent_agent_id"], "agent_xxx");
    assert_eq!(json["run_id"], "wf_xxx");
    assert_eq!(
        json["task_id"], "sleep_1",
        "registry-owned keys stay intact"
    );
    // 往返：扁平字段重新回到 attributes，路由提示回到 routing。
    let back: TaskStartedProperties = serde_json::from_value(json).unwrap();
    assert_eq!(back.attributes["workflow_name"], "my-workflow");
    assert_eq!(back.routing.parent_session_id.as_deref(), None);
}

/// 注册表拥有的键不能被工具覆盖。
#[test]
fn tool_call_rejects_attributes_that_shadow_registry_keys() {
    use task_jobs_contracts::{RESERVED_PROPERTY_KEYS, ToolCallRef};
    let call = ToolCallRef {
        tool_use_id: "call_1".into(),
        task_type: Some("local_shell".into()),
        turn_id: None,
        attributes: [(String::from("status"), serde_json::json!("completed"))]
            .into_iter()
            .collect(),
    };
    let error = call.validate_attributes().unwrap_err();
    assert!(error.contains("`status`"), "{error}");
    assert!(RESERVED_PROPERTY_KEYS.contains(&"task_id"));
    assert!(RESERVED_PROPERTY_KEYS.contains(&"sessionID"));
}

#[test]
fn notification_carries_acknowledged_hint_only_when_set() {
    let base = TaskNotificationProperties {
        session_id: "session-1".into(),
        task_id: "sleep_1".into(),
        tool_use_id: None,
        status: "completed".into(),
        output_file: String::new(),
        summary: "sleep 30 completed".into(),
        usage: None,
        foreground: Some(false),
        cancelled: None,
        settled_at_ms: None,
        attributes: serde_json::Map::new(),
        routing: routing(),
    };
    let json = serde_json::to_value(&base).unwrap();
    assert!(json.get(TaskEventRouting::ACKNOWLEDGED_FIELD).is_none());

    let acknowledged = TaskNotificationProperties {
        routing: TaskEventRouting {
            acknowledged: true,
            ..TaskEventRouting::default()
        },
        ..base
    };
    let json = serde_json::to_value(&acknowledged).unwrap();
    assert_eq!(json[TaskEventRouting::ACKNOWLEDGED_FIELD], true);
    assert_eq!(json["status"], "completed");
}

/// 结算时刻随通知一起给出：同一任务被反复唤醒时会多次结算，消费方按它区分每一次。
#[test]
fn notification_carries_the_settlement_time_only_when_set() {
    let base = TaskNotificationProperties {
        session_id: "session-1".into(),
        task_id: "task_web".into(),
        tool_use_id: None,
        status: "completed".into(),
        output_file: String::new(),
        summary: "done".into(),
        usage: None,
        foreground: Some(false),
        cancelled: None,
        settled_at_ms: None,
        attributes: serde_json::Map::new(),
        routing: routing(),
    };
    let json = serde_json::to_value(&base).unwrap();
    assert!(
        json.get("settled_at_ms").is_none(),
        "an unsettled payload stays unchanged: {json}"
    );

    let settled = TaskNotificationProperties {
        settled_at_ms: Some(1_700_000_000_000),
        ..base
    };
    let json = serde_json::to_value(&settled).unwrap();
    assert_eq!(json["settled_at_ms"], 1_700_000_000_000_i64);
    let round_trip: TaskNotificationProperties = serde_json::from_value(json).unwrap();
    assert_eq!(round_trip.settled_at_ms, Some(1_700_000_000_000));
}

#[test]
fn progress_omits_missing_usage() {
    let properties = TaskProgressProperties {
        session_id: "session-1".into(),
        task_id: "sleep_1".into(),
        description: String::new(),
        tool_use_id: None,
        usage: None,
        last_tool_name: None,
        summary: None,
        attributes: serde_json::Map::new(),
        routing: routing(),
    };
    let json = serde_json::to_value(&properties).unwrap();
    assert!(json.get("usage").is_none());
    assert_eq!(json["description"], "");
}

/// 进度上报的自定义字段同样透传，且不能占用上报字段自己的键。
#[test]
fn progress_report_validates_and_carries_tool_attributes() {
    use task_jobs_contracts::ProgressReport;
    let ok = ProgressReport {
        attributes: [(String::from("steps"), serde_json::json!([{ "step": 1 }]))]
            .into_iter()
            .collect(),
        ..ProgressReport::default()
    };
    assert!(ok.validate_attributes().is_ok());
    let bad = ProgressReport {
        attributes: [(String::from("last_tool_name"), serde_json::json!("Read"))]
            .into_iter()
            .collect(),
        ..ProgressReport::default()
    };
    assert!(bad.validate_attributes().is_err());
}

const EVENT_ID: &str = "0192f0a1-7c3b-7cc8-9d2e-5a4f1b0c8e21";
const TIMESTAMP: &str = "2026-12-08T02:08:00.407Z";

fn started() -> TaskStartedProperties {
    TaskStartedProperties {
        session_id: "session-1".into(),
        task_id: "sleep_1".into(),
        description: "sleep 30".into(),
        tool_use_id: None,
        task_type: None,
        turn_id: None,
        is_resume: None,
        attributes: serde_json::Map::new(),
        routing: routing(),
    }
}

fn progress() -> TaskProgressProperties {
    TaskProgressProperties {
        session_id: "session-1".into(),
        task_id: "sleep_1".into(),
        description: String::new(),
        tool_use_id: None,
        usage: None,
        last_tool_name: None,
        summary: None,
        attributes: serde_json::Map::new(),
        routing: routing(),
    }
}

fn notification() -> TaskNotificationProperties {
    TaskNotificationProperties {
        session_id: "session-1".into(),
        task_id: "sleep_1".into(),
        tool_use_id: None,
        status: "completed".into(),
        output_file: String::new(),
        summary: "sleep 30 completed".into(),
        usage: None,
        foreground: Some(false),
        cancelled: None,
        settled_at_ms: None,
        attributes: serde_json::Map::new(),
        routing: routing(),
    }
}

/// The envelope is built by the event type: the source and the visibility are
/// fixed, and the session comes from the publisher's argument.
#[test]
fn task_events_are_carried_in_a_public_envelope_with_a_fixed_source() {
    use core_domain_events::{ENVELOPE_VERSION, EventVisibility};
    use task_jobs_contracts::{SOURCE, TaskEvent, TaskNotification, TaskProgress, TaskStarted};

    let started = TaskStarted::envelope(EVENT_ID.into(), TIMESTAMP.into(), "session-1", started());
    assert_eq!(started.r#type, "task.started");
    assert_eq!(started.source.as_deref(), Some(SOURCE));
    assert_eq!(started.source.as_deref(), Some("task-jobs"));
    assert_eq!(started.visibility, EventVisibility::Public);
    assert_eq!(started.session_id.as_deref(), Some("session-1"));
    assert_eq!(started.version, ENVELOPE_VERSION);
    assert_eq!(started.uuid, EVENT_ID);
    assert_eq!(started.timestamp, TIMESTAMP);
    assert_eq!(started.properties.task_id, "sleep_1");

    let progress =
        TaskProgress::envelope(EVENT_ID.into(), TIMESTAMP.into(), "session-1", progress());
    assert_eq!(progress.r#type, "task.progress");
    assert_eq!(progress.visibility, EventVisibility::Public);
    assert_eq!(progress.source.as_deref(), Some(SOURCE));

    let notification = TaskNotification::envelope(
        EVENT_ID.into(),
        TIMESTAMP.into(),
        "session-1",
        notification(),
    );
    assert_eq!(notification.r#type, "task.notification");
    assert_eq!(notification.visibility, EventVisibility::Public);
    assert_eq!(notification.source.as_deref(), Some(SOURCE));
}

/// The envelope puts business fields under `properties` and keeps the routing
/// hints there, so the public projection can still strip them.
#[test]
fn envelope_serializes_business_fields_under_properties() {
    use task_jobs_contracts::{TaskEvent, TaskStarted};

    let json = serde_json::to_value(TaskStarted::envelope(
        EVENT_ID.into(),
        TIMESTAMP.into(),
        "session-1",
        started(),
    ))
    .unwrap();
    assert_eq!(json["type"], "task.started");
    assert_eq!(json["source"], "task-jobs");
    assert_eq!(json["visibility"], "public");
    assert_eq!(json["session_id"], "session-1");
    assert_eq!(json["properties"]["task_id"], "sleep_1");
    assert_eq!(json["properties"]["sessionID"], "session-1");
    assert!(
        json.get("sessionID").is_none(),
        "business fields stay inside"
    );
}
