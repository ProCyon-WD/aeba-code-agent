//! Input rewriting passes complete values and never grants authorization.
use super::super::{
    ToolCall, ToolCallOrigin, ToolCancellationView, ToolInputFuture, ToolInvocationRegistration,
    ToolRuntimeError,
};
use crate::{ScopeKey, ToolCallerReference};
use serde_json::Value;
use std::{fmt, sync::Arc, time::Instant};

/// Frozen association and the complete value entering one registered rewrite.
/// The callback can only return a new value; it cannot replace this association.
#[derive(Clone)]
pub struct ToolInputRewriteInput {
    call: Arc<ToolCall>,
    caller: ToolCallerReference,
    registration: Arc<ToolInvocationRegistration>,
    arguments: Arc<Value>,
    cancellation: ToolCancellationView,
    origin: ToolCallOrigin,
    required: bool,
}
impl fmt::Debug for ToolInputRewriteInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolInputRewriteInput")
            .field("tool", &self.call.name)
            .field("registration", &self.registration)
            .field("required", &self.required)
            .finish_non_exhaustive()
    }
}
impl ToolInputRewriteInput {
    pub fn new(
        call: Arc<ToolCall>,
        caller: ToolCallerReference,
        registration: Arc<ToolInvocationRegistration>,
        arguments: Arc<Value>,
        cancellation: ToolCancellationView,
        origin: ToolCallOrigin,
        required: bool,
    ) -> Self {
        Self {
            call,
            caller,
            registration,
            arguments,
            cancellation,
            origin,
            required,
        }
    }
    pub fn call(&self) -> &ToolCall {
        &self.call
    }
    pub fn caller(&self) -> &ToolCallerReference {
        &self.caller
    }
    pub fn registration(&self) -> &ToolInvocationRegistration {
        &self.registration
    }
    pub fn arguments(&self) -> &Value {
        &self.arguments
    }
    pub fn cancellation(&self) -> &ToolCancellationView {
        &self.cancellation
    }
    /// Whether this exact producer is required by this bound definition.
    /// This is dispatch metadata, not authority or a producer success receipt.
    pub fn is_required(&self) -> bool {
        self.required
    }
    pub fn origin(&self) -> &ToolCallOrigin {
        &self.origin
    }
    pub fn deadline(&self) -> Instant {
        self.origin.deadline()
    }
}
/// Read-only value transformation. Unhandled errors/panics stop the call.
/// A deliberately optional conversion catches its own failure and returns the
/// previous complete value explicitly; Runtime never silently falls back.
pub type ToolInputRewriter =
    Arc<dyn Fn(Arc<ToolInputRewriteInput>) -> ToolInputFuture + Send + Sync>;

/// Bounded counters returned with real prepared and terminal data. Applied
/// means a complete, valid candidate was accepted, including an equal value;
/// unapplied counts attempts that failed before acceptance. Such a call fails;
/// it does not continue with the previous value. This is not execution proof.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ToolInputRewriteReport {
    attempted: usize,
    applied: usize,
}
impl ToolInputRewriteReport {
    pub fn new(attempted: usize, applied: usize) -> Result<Self, ToolRuntimeError> {
        if applied > attempted {
            return Err(ToolRuntimeError::InvalidDefinition {
                detail: "rewrite report has more applied steps than attempts".into(),
            });
        }
        Ok(Self { attempted, applied })
    }
    pub fn attempted(&self) -> usize {
        self.attempted
    }
    pub fn applied(&self) -> usize {
        self.applied
    }
    pub fn unapplied(&self) -> usize {
        self.attempted - self.applied
    }
}

struct Identity {
    scope: ScopeKey,
    generation: u64,
}
/// Exact revocation handle. Cloned receipts name one registration instance;
/// constructing another with identical presentation fields cannot remove it.
#[derive(Clone)]
pub struct ToolInputRewriteRegistration(Arc<Identity>);
impl ToolInputRewriteRegistration {
    pub fn new(scope: ScopeKey, generation: u64) -> Self {
        Self(Arc::new(Identity { scope, generation }))
    }
    pub fn scope(&self) -> &ScopeKey {
        &self.0.scope
    }
    pub fn generation(&self) -> u64 {
        self.0.generation
    }
}
impl PartialEq for ToolInputRewriteRegistration {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ToolInputRewriteRegistration {}
impl fmt::Debug for ToolInputRewriteRegistration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolInputRewriteRegistration")
            .field("generation", &self.generation())
            .finish_non_exhaustive()
    }
}
