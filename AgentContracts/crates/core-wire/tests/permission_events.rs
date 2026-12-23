use core_wire::events::permission::{
    EventPermissionAsked, EventPermissionAskedProperties, EventPermissionModeChanged,
    EventPermissionModeChangedProperties, EventPermissionReplied, EventPermissionRepliedProperties,
    EventPermissionRepliedPropertiesReply, EventPermissionRulesUpdated,
    EventPermissionRulesUpdatedProperties, EventPermissionTimeout,
    EventPermissionTimeoutProperties,
};
use serde_json::json;

fn asked() -> EventPermissionAskedProperties {
    EventPermissionAskedProperties {
        id: "perm-1".into(),
        session_id: "s".into(),
        permission: "Bash".into(),
        patterns: Vec::new(),
        metadata: Default::default(),
        always: Vec::new(),
        extras: Some(
            [("subagent".to_owned(), json!({ "team": "blue" }))]
                .into_iter()
                .collect(),
        ),
        tool: None,
    }
}

/// # Brief
/// `extras` serializes under its own name and decodes back into the SDK type unchanged.
#[test]
fn permission_asked_extras_round_trip() {
    let value = serde_json::to_value(asked()).unwrap();
    assert_eq!(value["extras"]["subagent"]["team"], "blue");
    let back: EventPermissionAskedProperties = serde_json::from_value(value).unwrap();
    assert_eq!(back, asked());
}

/// # Brief
/// Without `extras` the field is absent from the serialized form; a payload carrying it still decodes.
#[test]
fn permission_asked_omits_extras_when_absent() {
    let mut properties = asked();
    properties.extras = None;
    let value = serde_json::to_value(&properties).unwrap();
    assert!(value.get("extras").is_none(), "{value}");
    let decoded: EventPermissionAskedProperties = serde_json::from_value(json!({
        "id": "perm-1", "sessionID": "s", "permission": "Bash",
        "patterns": [], "metadata": {}, "always": []
    }))
    .unwrap();
    assert!(decoded.extras.is_none());
}

/// # Brief
/// Every permission event carries `extras` through the event union.
#[test]
fn permission_events_carry_extras_through_the_union() {
    let extras: std::collections::BTreeMap<String, serde_json::Value> =
        [("k".to_owned(), json!(1))].into_iter().collect();
    let mut asked = asked();
    asked.extras = Some(extras.clone());
    let events = vec![
        serde_json::to_value(EventPermissionAsked {
            id: "e".into(),
            field_type: core_wire::events::permission::EventPermissionAskedType::PermissionAsked,
            properties: asked,
        })
        .unwrap(),
        serde_json::to_value(EventPermissionReplied {
            id: "e".into(),
            field_type: core_wire::events::permission::EventPermissionRepliedType::PermissionReplied,
            properties: EventPermissionRepliedProperties {
                session_id: "s".into(),
                request_id: "perm-1".into(),
                reply: EventPermissionRepliedPropertiesReply::Once,
                effective_reply: None,
                extras: Some(extras.clone()),
            },
        })
        .unwrap(),
        serde_json::to_value(EventPermissionTimeout {
            id: "e".into(),
            field_type: core_wire::events::permission::EventPermissionTimeoutType::PermissionTimeout,
            properties: EventPermissionTimeoutProperties {
                request_id: "perm-1".into(),
                reason: "expired".into(),
                extras: Some(extras.clone()),
            },
        })
        .unwrap(),
        serde_json::to_value(EventPermissionModeChanged {
            id: "e".into(),
            field_type: core_wire::events::permission::EventPermissionModeChangedType::PermissionModeChanged,
            properties: EventPermissionModeChangedProperties {
                session_id: "s".into(),
                mode: "default".into(),
                available: Some(true),
                unavailable_reason: None,
                extras: Some(extras.clone()),
            },
        })
        .unwrap(),
        serde_json::to_value(EventPermissionRulesUpdated {
            id: "e".into(),
            field_type: core_wire::events::permission::EventPermissionRulesUpdatedType::PermissionRulesUpdated,
            properties: EventPermissionRulesUpdatedProperties {
                session_id: "s".into(),
                allow_rules: Default::default(),
                deny_rules: Default::default(),
                ask_rules: None,
                extras: Some(extras.clone()),
            },
        })
        .unwrap(),
    ];
    for event in events {
        assert_eq!(event["properties"]["extras"]["k"], 1, "{event}");
        let event: core_wire::events::event::Event = serde_json::from_value(event).unwrap();
        assert_eq!(
            serde_json::to_value(event).unwrap()["properties"]["extras"]["k"],
            1
        );
    }
}
