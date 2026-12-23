//! Query-time transformation of the model-facing tool definition projection.
use crate::ToolName;
use cordis_rs::Event;
use core_contracts::SessionId;
use serde_json::Value;

/// Read-only registered definition fields offered to a definition listener.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolDefinitionRequest {
    /// Session whose model-facing catalog is being assembled.
    pub session_id: SessionId,
    /// Immutable registered tool identity.
    pub tool_name: ToolName,
    /// Registered tool description.
    pub description: String,
    /// Registered input schema.
    pub input_schema: Value,
}

/// Optional model-facing overrides. Omitted fields keep their registered values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolDefinitionDecision {
    /// Replacement description for this request.
    pub description: Option<String>,
    /// Replacement input schema for this request.
    pub input_schema: Option<Value>,
}

/// Native event for request-local tool definition projection.
pub struct ToolDefinitionEvent;

impl Event for ToolDefinitionEvent {
    const NAME: &'static str = "tool.definition";
    type Args = ToolDefinitionRequest;
    type Output = ToolDefinitionDecision;
}
