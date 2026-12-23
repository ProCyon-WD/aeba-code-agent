use serde_json::json;
use std::{collections::BTreeSet, sync::Arc};
use tool_execution_contracts::*;
fn raw_text(text: impl Into<String>) -> ToolBodyOutput {
    ToolBodyOutput::Produced(ToolRawOutput::new(serde_json::Value::String(text.into())))
}
fn text_descriptor() -> ToolOutputDescriptor {
    Arc::new(|raw| {
        raw.value()
            .as_str()
            .map(ToolResult::text)
            .ok_or(ToolRuntimeError::Unavailable)
    })
}

#[test]
fn tool_names_definitions_and_capability_requirements_are_fail_closed() {
    let authority = ToolAuthority::new();
    let capability = authority.capability();
    let caller = authority
        .caller("agent".into(), "session".into(), vec![capability.clone()])
        .unwrap();
    let access =
        ToolAccessPolicy::new(caller, authority.root_scope(), None, BTreeSet::new()).unwrap();
    assert!(ToolName::new("Read").is_ok());
    assert!(ToolName::new("mcp__server__tool").is_ok());
    assert!(ToolName::new("bad name").is_err());

    let definition = ToolDefinition::new(
        ToolName::new("AskUserQuestion").unwrap(),
        "Ask the user a structured question.",
        json!({"type": "object"}),
        vec![capability.clone()],
        Some(Arc::new(|_| Ok(ToolExecutionMode::Exclusive))),
        Arc::new(|_| Box::pin(async { Ok(raw_text("ok")) })),
        text_descriptor(),
    )
    .unwrap();

    assert!(access.permits(&definition.name, &definition.required_capabilities));
    let unprivileged = authority
        .caller("same-label".into(), "session".into(), Vec::new())
        .unwrap();
    let denied =
        ToolAccessPolicy::new(unprivileged, authority.root_scope(), None, BTreeSet::new()).unwrap();
    assert!(!denied.permits(&definition.name, &definition.required_capabilities));
    assert_eq!(
        definition.execution_mode(&json!({})),
        ToolExecutionMode::Exclusive
    );
    assert_eq!(definition.schema().name.as_str(), "AskUserQuestion");

    let non_object_schema = ToolDefinition::new(
        ToolName::new("Read").unwrap(),
        "Read a file.",
        json!({"type": "string"}),
        Vec::new(),
        Some(Arc::new(|_| Ok(ToolExecutionMode::Parallel))),
        Arc::new(|_| Box::pin(async { Ok(raw_text("ok")) })),
        text_descriptor(),
    );
    assert!(matches!(
        non_object_schema,
        Err(ToolRuntimeError::InvalidDefinition { .. })
    ));
}

#[test]
fn tool_schema_filter_applies_allow_and_disallow_sets() {
    let read = ToolName::new("Read").unwrap();
    let write = ToolName::new("Write").unwrap();
    let mut allow = BTreeSet::new();
    allow.insert(read.clone());
    allow.insert(write.clone());
    let mut disallow = BTreeSet::new();
    disallow.insert(write.clone());
    let authority = ToolAuthority::new();
    let caller = authority
        .caller("agent".into(), "session".into(), Vec::new())
        .unwrap();
    let query =
        ToolAccessPolicy::new(caller, authority.root_scope(), Some(allow), disallow).unwrap();
    assert!(query.permits_name(&read));
    assert!(!query.permits_name(&write));
    assert!(!query.permits_name(&ToolName::new("Grep").unwrap()));
}

#[test]
fn tool_execution_mode_is_exclusive_when_a_predicate_panics() {
    let definition = ToolDefinition::new(
        ToolName::new("Read").unwrap(),
        "Read a file.",
        json!({"type": "object"}),
        Vec::new(),
        Some(Arc::new(|_| panic!("bad predicate"))),
        Arc::new(|_| Box::pin(async { Ok(raw_text("ok")) })),
        text_descriptor(),
    )
    .unwrap();
    assert_eq!(
        definition.execution_mode(&json!({})),
        ToolExecutionMode::Exclusive
    );
}

#[test]
fn l0_provider_traits_are_object_safe_send_and_sync() {
    fn assert_port<T: ?Sized + Send + Sync + 'static>() {}
    assert_port::<dyn ToolCatalog>();
    assert_port::<dyn ToolGateway>();
}
