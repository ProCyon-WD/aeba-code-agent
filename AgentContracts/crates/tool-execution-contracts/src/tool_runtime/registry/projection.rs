//! Shared model data; none of the registry's access or execution metadata lives here.
use super::ToolSchema;
use serde_json::Value;
use std::{mem::size_of, sync::Arc};

#[derive(Debug, PartialEq)]
struct Data {
    schemas: Vec<ToolSchema>,
    bytes: Vec<u8>,
}

/// Immutable model projection. Cloning shares the same schemas and encoded
/// bytes, without retaining ToolInfo, required capabilities, caller, scope,
/// registration handles or executable closures. This is data, never a lease.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolSchemaProjection(Arc<Data>);
impl ToolSchemaProjection {
    pub(super) fn new(schemas: Vec<ToolSchema>) -> Self {
        let values: Vec<_> = schemas
            .iter()
            .map(|schema| {
                serde_json::json!({
                    "name": schema.name.as_str(),
                    "description": schema.description,
                    "input_schema": schema.input_schema,
                })
            })
            .collect();
        let bytes = Value::Array(values).to_string().into_bytes();
        Self(Arc::new(Data { schemas, bytes }))
    }
    pub fn schemas(&self) -> &[ToolSchema] {
        &self.0.schemas
    }
    pub fn bytes(&self) -> &[u8] {
        &self.0.bytes
    }

    /// Cache storage charge, including vector/string capacities, JSON value
    /// cells, object entries and shared allocation headers. Object nodes are
    /// conservatively charged per entry (sixteen key/value/pointer cells plus
    /// a thirty-two pointer node allowance). Allocator bookkeeping/rounding and caller-owned clones
    /// are outside this portable data budget; this is not an RSS measurement.
    /// Overflow returns MAX so a bounded cache bypasses the projection.
    pub fn retained_bytes(&self) -> usize {
        let mut bytes = size_of::<Self>()
            .saturating_add(size_of::<Data>())
            .saturating_add(2 * size_of::<usize>())
            .saturating_add(self.0.bytes.capacity())
            .saturating_add(
                self.0
                    .schemas
                    .capacity()
                    .saturating_mul(size_of::<ToolSchema>()),
            );
        for schema in &self.0.schemas {
            bytes = bytes
                .saturating_add(schema.name.0.capacity())
                .saturating_add(schema.description.capacity())
                .saturating_add(json_heap_bytes(&schema.input_schema));
        }
        bytes
    }
}
fn json_heap_bytes(value: &Value) -> usize {
    match value {
        Value::String(text) => text.capacity(),
        Value::Array(items) => items.iter().fold(
            items.capacity().saturating_mul(size_of::<Value>()),
            |sum, value| sum.saturating_add(json_heap_bytes(value)),
        ),
        Value::Object(items) => items.iter().fold(0usize, |sum, (key, value)| {
            sum.saturating_add(16 * (size_of::<(String, Value)>() + size_of::<usize>()))
                .saturating_add(32 * size_of::<usize>())
                .saturating_add(key.capacity())
                .saturating_add(json_heap_bytes(value))
        }),
        _ => 0,
    }
}
