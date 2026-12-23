//! Body output is not a final Runtime outcome. Each definition describes its
//! own raw value before the common outcome/notification exit can publish it.
use super::{ToolResult, ToolRuntimeError};
use serde_json::Value;
use std::sync::Arc;

/// Immutable domain value. Runtime never interprets fields or formats it.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolRawOutput(Arc<Value>);
impl ToolRawOutput {
    pub fn new(value: Value) -> Self {
        Self(Arc::new(value))
    }
    pub fn value(&self) -> &Value {
        &self.0
    }
}

/// A body's returned value or domain refusal. Neither variant contains caller,
/// registration or final settlement authority; Runtime binds those itself.
#[derive(Clone, Debug, PartialEq)]
pub enum ToolBodyOutput {
    Produced(ToolRawOutput),
    Denied {
        reason: String,
        code: Option<String>,
    },
}

/// Required, synchronous materialization owned by the registering definition.
/// Errors/panics fail the invocation; they never retry the already executed body.
pub type ToolOutputDescriptor =
    Arc<dyn Fn(&ToolRawOutput) -> Result<ToolResult, ToolRuntimeError> + Send + Sync>;
