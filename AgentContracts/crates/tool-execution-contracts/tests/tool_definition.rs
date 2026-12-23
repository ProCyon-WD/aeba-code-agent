use cordis_rs::Event;
use core_contracts::SessionId;
use tool_execution_contracts::{
    ToolDefinitionDecision, ToolDefinitionEvent, ToolDefinitionRequest, ToolName,
};

/// SDV for # Request carries the trusted definition projection.
/// Steps: construct the request and read each projection field.
#[test]
fn sdv_tool_definition_request_carries_projection_fields() {
    let session_id = SessionId::from("session-1");
    let request = ToolDefinitionRequest {
        session_id: session_id.clone(),
        tool_name: ToolName::new("tool-1").unwrap(),
        description: "registered description".into(),
        input_schema: serde_json::json!({"type": "object"}),
    };

    assert_eq!(request.session_id, session_id);
    assert_eq!(request.tool_name.as_str(), "tool-1");
    assert_eq!(request.description, "registered description");
    assert_eq!(request.input_schema, serde_json::json!({"type": "object"}));
}

/// SDV for # Decision preserves omitted fields.
/// Steps: construct a partial decision and assert both fields are independent.
#[test]
fn sdv_tool_definition_decision_is_partial() {
    let decision = ToolDefinitionDecision {
        description: Some("listener description".into()),
        input_schema: None,
    };

    assert_eq!(
        decision.description.as_deref(),
        Some("listener description")
    );
    assert_eq!(decision.input_schema, None);
}

/// SDV for # Event name is stable.
/// Steps: read the native event name and event trait types.
#[test]
fn sdv_tool_definition_event_has_stable_name() {
    assert_eq!(ToolDefinitionEvent::NAME, "tool.definition");
    let _: fn(ToolDefinitionRequest) -> ToolDefinitionDecision = |request| {
        fn types(_: ToolDefinitionRequest) -> ToolDefinitionDecision {
            ToolDefinitionDecision {
                description: None,
                input_schema: None,
            }
        }
        types(request)
    };
}
