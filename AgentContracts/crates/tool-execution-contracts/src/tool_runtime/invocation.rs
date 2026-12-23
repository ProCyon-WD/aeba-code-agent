//! Immutable prepared calls and their single correlated terminal result.
use super::{
    ToolCall, ToolCallContext, ToolEffect, ToolExecutionMode, ToolFileEdit, ToolInfo, ToolOutcome,
    ToolRuntimeError,
};
use crate::ToolCallerReference;
use serde_json::Value;
use std::{any::Any, fmt, future::Future, pin::Pin, sync::Arc};
mod rewrite;
pub use rewrite::*;

/// Registration identity and source for the observation plane. No route,
/// capability, removal handle or executable callback is exposed.
///
/// ```compile_fail
/// fn replay(gateway: &dyn core_contracts::ToolGateway,
///           observed: &core_contracts::ToolInvocationRegistration) {
///     gateway.invoke(observed.reference().clone());
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ToolInvocationRegistration {
    reference: super::ToolRegistrationReference,
    source: super::ToolSourceId,
    effect: ToolEffect,
    subject_path: Option<String>,
}
impl ToolInvocationRegistration {
    pub fn new(reference: super::ToolRegistrationReference, source: super::ToolSourceId) -> Self {
        Self {
            reference,
            source,
            effect: ToolEffect::Mutating,
            subject_path: None,
        }
    }
    /// Attach the trusted effect declaration and the resolved durable subject
    /// of one admitted call. Only the Runtime sets these from registration
    /// metadata; model input cannot select either value.
    pub fn with_subject(mut self, effect: ToolEffect, subject_path: Option<String>) -> Self {
        self.effect = effect;
        self.subject_path = subject_path;
        self
    }
    /// Whether the tool declared that this executor cannot modify durable
    /// state. This is registration metadata, not a policy decision.
    pub fn is_read_only(&self) -> bool {
        self.effect == ToolEffect::ReadOnly
    }
    pub fn effect(&self) -> ToolEffect {
        self.effect
    }
    /// The absolute durable subject declared for this call, when it has one.
    pub fn subject_path(&self) -> Option<&str> {
        self.subject_path.as_deref()
    }
    pub fn reference(&self) -> &super::ToolRegistrationReference {
        &self.reference
    }
    pub fn source(&self) -> &super::ToolSourceId {
        &self.source
    }
}

pub type ToolInputFuture =
    Pin<Box<dyn Future<Output = Result<Value, ToolRuntimeError>> + Send + 'static>>;
/// Synchronous read-only validation of the rewritten effective input.
/// Validators cannot replace the value and receive no call or cancellation control.
pub type ToolInputValidator = Arc<dyn Fn(&Value) -> Result<(), ToolRuntimeError> + Send + Sync>;

/// Read-only prepared data. A copy of these fields never grants dispatch rights.
#[derive(Clone, Debug)]
pub struct ToolPreparedData {
    call: Arc<ToolCall>,
    effective_arguments: Arc<Value>,
    context: ToolCallContext,
    registration: Arc<ToolInfo>,
    mode: ToolExecutionMode,
    rewrite_report: ToolInputRewriteReport,
}
impl ToolPreparedData {
    pub fn new(
        call: Arc<ToolCall>,
        effective_arguments: Arc<Value>,
        context: ToolCallContext,
        registration: Arc<ToolInfo>,
        mode: ToolExecutionMode,
    ) -> Self {
        Self {
            call,
            effective_arguments,
            context,
            registration,
            mode,
            rewrite_report: ToolInputRewriteReport::default(),
        }
    }
    pub fn call(&self) -> &ToolCall {
        &self.call
    }
    pub fn effective_arguments(&self) -> &Value {
        &self.effective_arguments
    }
    pub fn context(&self) -> &ToolCallContext {
        &self.context
    }
    pub fn registration(&self) -> &ToolInfo {
        &self.registration
    }
    pub fn mode(&self) -> ToolExecutionMode {
        self.mode
    }
    pub fn with_rewrite_report(mut self, report: ToolInputRewriteReport) -> Self {
        self.rewrite_report = report;
        self
    }
    pub fn rewrite_report(&self) -> &ToolInputRewriteReport {
        &self.rewrite_report
    }
}

/// Opaque process-local preparation receipt. Only the issuing backend knows its
/// binding type. Reconstructing the presentation fields creates no valid lease.
/// Clones refer to one call; they cannot request another execution.
#[derive(Clone)]
pub struct ToolPreparedCall {
    data: Arc<ToolPreparedData>,
    binding: Arc<dyn Any + Send + Sync>,
}
impl ToolPreparedCall {
    pub fn new<T: Any + Send + Sync>(data: Arc<ToolPreparedData>, binding: T) -> Self {
        Self {
            data,
            binding: Arc::new(binding),
        }
    }
    pub fn data(&self) -> &ToolPreparedData {
        &self.data
    }
    /// Backend decoding does not expose an erased binding that callers could
    /// transplant into another receipt with different parameters or identity.
    pub fn binding<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.binding.downcast_ref()
    }
}
impl fmt::Debug for ToolPreparedCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolPreparedCall")
            .field("data", &self.data)
            .finish_non_exhaustive()
    }
}

/// Whether an actual tool body was entered. `Returned` means only that the
/// callback returned; it is not a claim that arbitrary external effects ceased.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolExecutionState {
    NotStarted,
    Returned,
    Unknown,
}

/// Read-only execution-exception observation, not a final result or an effect
/// release receipt. A pure selector can fail while execution is NotStarted.
/// No caller, cancellation, registration-control or dispatch rights are carried.
/// ```compile_fail
/// fn cancel(failure: &core_contracts::ToolExecutionFailure) {
///     failure.cancellation_token.cancel();
/// }
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ToolExecutionFailure {
    call: Arc<ToolCall>,
    caller: ToolCallerReference,
    effective_arguments: Arc<Value>,
    registration: Arc<ToolInvocationRegistration>,
    error: ToolRuntimeError,
    execution: ToolExecutionState,
}
impl ToolExecutionFailure {
    pub fn new(
        call: Arc<ToolCall>,
        caller: ToolCallerReference,
        effective_arguments: Arc<Value>,
        registration: Arc<ToolInvocationRegistration>,
        error: ToolRuntimeError,
        execution: ToolExecutionState,
    ) -> Self {
        Self {
            call,
            caller,
            effective_arguments,
            registration,
            error,
            execution,
        }
    }
    pub fn call(&self) -> &ToolCall {
        &self.call
    }
    pub fn caller(&self) -> &ToolCallerReference {
        &self.caller
    }
    pub fn effective_arguments(&self) -> &Value {
        &self.effective_arguments
    }
    pub fn registration(&self) -> &ToolInvocationRegistration {
        &self.registration
    }
    pub fn error(&self) -> &ToolRuntimeError {
        &self.error
    }
    pub fn execution(&self) -> ToolExecutionState {
        self.execution
    }
}

/// The immutable, correlated result used by the return path and notification.
/// An error after dispatch conservatively preserves unknown side effects.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolInvocationResult {
    call: Arc<ToolCall>,
    caller: ToolCallerReference,
    effective_arguments: Option<Arc<Value>>,
    registration: Option<Arc<ToolInvocationRegistration>>,
    outcome: Result<ToolOutcome, ToolRuntimeError>,
    execution: ToolExecutionState,
    rewrite_report: ToolInputRewriteReport,
    context: Arc<[Value]>,
    file_edits: Arc<[ToolFileEdit]>,
}
impl ToolInvocationResult {
    pub fn new(
        call: Arc<ToolCall>,
        caller: ToolCallerReference,
        effective_arguments: Option<Arc<Value>>,
        registration: Option<Arc<ToolInvocationRegistration>>,
        outcome: Result<ToolOutcome, ToolRuntimeError>,
        execution: ToolExecutionState,
    ) -> Self {
        Self {
            call,
            caller,
            effective_arguments,
            registration,
            outcome,
            execution,
            rewrite_report: ToolInputRewriteReport::default(),
            context: Arc::from([]),
            file_edits: Arc::from([]),
        }
    }
    /// File changes the tool body reported for this call. The Runtime attaches
    /// them only when the call completed, so a non-empty list means each
    /// change was committed by this call.
    pub fn file_edits(&self) -> &[ToolFileEdit] {
        &self.file_edits
    }
    pub fn with_file_edits(mut self, edits: Vec<ToolFileEdit>) -> Self {
        self.file_edits = edits.into();
        self
    }
    /// Captured generic data, without an external role or commit-order interpretation.
    pub fn deferred_context(&self) -> &[Value] {
        &self.context
    }
    pub fn with_deferred_context(mut self, context: Vec<Value>) -> Self {
        self.context = context.into();
        self
    }
    pub fn call(&self) -> &ToolCall {
        &self.call
    }
    pub fn caller(&self) -> &ToolCallerReference {
        &self.caller
    }
    pub fn effective_arguments(&self) -> Option<&Value> {
        self.effective_arguments.as_deref()
    }
    pub fn registration(&self) -> Option<&ToolInvocationRegistration> {
        self.registration.as_deref()
    }
    pub fn outcome(&self) -> &Result<ToolOutcome, ToolRuntimeError> {
        &self.outcome
    }
    pub fn execution(&self) -> ToolExecutionState {
        self.execution
    }
    pub fn with_rewrite_report(mut self, report: ToolInputRewriteReport) -> Self {
        self.rewrite_report = report;
        self
    }
    pub fn rewrite_report(&self) -> &ToolInputRewriteReport {
        &self.rewrite_report
    }
}

/// Preparation either yields a bound call for classification/dispatch or the
/// same frozen terminal result that has already passed the common result exit.
#[derive(Clone, Debug)]
pub enum ToolPreparation {
    Ready(ToolPreparedCall),
    Finished(Arc<ToolInvocationResult>),
}
pub type ToolPreparationFuture<'a> =
    Pin<Box<dyn Future<Output = Result<ToolPreparation, ToolRuntimeError>> + Send + 'a>>;
