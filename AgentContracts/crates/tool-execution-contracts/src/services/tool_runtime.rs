//! One Tool Runtime service identity with an explicitly pinned authority.
use crate::{
    ScopeKey, ToolAccessPolicy, ToolCall, ToolCallContext, ToolCatalog, ToolDefinition,
    ToolExecutionMode, ToolGateway, ToolInfo, ToolInvocationResult, ToolName,
    ToolPreparationFuture, ToolPreparedCall, ToolRegistration, ToolRegistrationOptions,
    ToolRuntimeError, ToolRuntimeFuture, ToolSchemaQuery, ToolSchemaSnapshot,
};
use std::sync::Arc;
mod after;
pub use after::*;
mod guard;
pub use guard::*;
mod before;
pub use before::*;
mod environment;
pub use environment::*;
mod ask;
pub use ask::*;
mod definition;
pub use definition::*;
mod execution;
pub use execution::*;
mod rewrite;
pub use rewrite::*;

pub trait ToolRuntimeBackend: ToolCatalog + ToolGateway + Send + Sync + 'static {
    fn drain_registration<'a>(
        &'a self,
        registration: &'a ToolRegistration,
    ) -> ToolRuntimeFuture<'a, ()>;
    fn register_guard(
        &self,
        binding: ToolGuardBinding,
    ) -> Result<crate::ToolGuardRegistration, ToolRuntimeError>;
    fn unregister_guard(
        &self,
        registration: &crate::ToolGuardRegistration,
    ) -> Result<bool, ToolRuntimeError>;
    fn register_after(
        &self,
        binding: ToolAfterBinding,
    ) -> Result<crate::ToolAfterRegistration, ToolRuntimeError>;
    fn unregister_after(
        &self,
        registration: &crate::ToolAfterRegistration,
    ) -> Result<bool, ToolRuntimeError>;
    fn drain_after<'a>(
        &'a self,
        registration: &'a crate::ToolAfterRegistration,
    ) -> ToolRuntimeFuture<'a, ()>;
    fn register_rewrite(
        &self,
        binding: ToolInputRewriteBinding,
    ) -> Result<crate::ToolInputRewriteRegistration, ToolRuntimeError>;
    fn unregister_rewrite(
        &self,
        registration: &crate::ToolInputRewriteRegistration,
    ) -> Result<bool, ToolRuntimeError>;
    fn register_execution(
        &self,
        binding: ToolExecutionBinding,
    ) -> Result<crate::ToolExecutionRegistration, ToolRuntimeError>;
    fn unregister_execution(
        &self,
        registration: &crate::ToolExecutionRegistration,
    ) -> Result<bool, ToolRuntimeError>;
    fn drain_execution<'a>(
        &'a self,
        registration: &'a crate::ToolExecutionRegistration,
    ) -> ToolRuntimeFuture<'a, ()>;
    fn register_ask(
        &self,
        binding: ToolAskBinding,
    ) -> Result<crate::ToolAskRegistration, ToolRuntimeError>;
    fn unregister_ask(
        &self,
        registration: &crate::ToolAskRegistration,
    ) -> Result<bool, ToolRuntimeError>;
    fn register_before(
        &self,
        binding: ToolBeforeBinding,
    ) -> Result<crate::ToolBeforeRegistration, ToolRuntimeError>;
    fn unregister_before(
        &self,
        registration: &crate::ToolBeforeRegistration,
    ) -> Result<bool, ToolRuntimeError>;
}

#[derive(Clone)]
pub struct ToolRuntimeService {
    backend: Arc<dyn ToolRuntimeBackend>,
}

impl ToolRuntimeService {
    pub fn new(backend: Arc<dyn ToolRuntimeBackend>) -> Self {
        Self { backend }
    }
    /// Wait for work admitted to this exact registration to release its actual
    /// Runtime permits. Unregister first to close new admission. This neither
    /// cancels that work nor drains another registration with the same name.
    /// The issuing Host remains responsible after timeout or caller wait drop.
    pub fn drain_registration<'a>(
        &'a self,
        registration: &'a ToolRegistration,
    ) -> ToolRuntimeFuture<'a, ()> {
        self.backend.drain_registration(registration)
    }
    /// Attach a deny-only callback to the exact registered target. Its real
    /// owner must still be active; this never grants execution permission.
    pub fn register_guard(
        &self,
        binding: ToolGuardBinding,
    ) -> Result<crate::ToolGuardRegistration, ToolRuntimeError> {
        self.backend.register_guard(binding)
    }
    /// Revoke only this guard instance. This is neither target unregistration
    /// nor a receipt that an already-admitted tool body has drained.
    pub fn unregister_guard(
        &self,
        registration: &crate::ToolGuardRegistration,
    ) -> Result<bool, ToolRuntimeError> {
        self.backend.unregister_guard(registration)
    }
    pub fn register_after(
        &self,
        binding: ToolAfterBinding,
    ) -> Result<crate::ToolAfterRegistration, ToolRuntimeError> {
        self.backend.register_after(binding)
    }
    pub fn unregister_after(
        &self,
        registration: &crate::ToolAfterRegistration,
    ) -> Result<bool, ToolRuntimeError> {
        self.backend.unregister_after(registration)
    }
    /// Observe this exact producer's real effects, even after Runtime withdrawal.
    pub fn drain_after<'a>(
        &'a self,
        registration: &'a crate::ToolAfterRegistration,
    ) -> ToolRuntimeFuture<'a, ()> {
        self.backend.drain_after(registration)
    }
    pub fn register_rewrite(
        &self,
        binding: ToolInputRewriteBinding,
    ) -> Result<crate::ToolInputRewriteRegistration, ToolRuntimeError> {
        self.backend.register_rewrite(binding)
    }
    pub fn unregister_rewrite(
        &self,
        registration: &crate::ToolInputRewriteRegistration,
    ) -> Result<bool, ToolRuntimeError> {
        self.backend.unregister_rewrite(registration)
    }
    pub fn register_execution(
        &self,
        binding: ToolExecutionBinding,
    ) -> Result<crate::ToolExecutionRegistration, ToolRuntimeError> {
        self.backend.register_execution(binding)
    }
    pub fn unregister_execution(
        &self,
        registration: &crate::ToolExecutionRegistration,
    ) -> Result<bool, ToolRuntimeError> {
        self.backend.unregister_execution(registration)
    }
    /// Observe actual work owned by this exact registration, including after
    /// its Runtime generation closed. This neither admits nor cancels work.
    /// Lifecycle cleanup closes the SDK owner before unregistering and draining.
    /// Unregister alone does not revoke an admitted snapshot; observing an
    /// active owner is not a promise that it cannot start later work.
    pub fn drain_execution<'a>(
        &'a self,
        registration: &'a crate::ToolExecutionRegistration,
    ) -> ToolRuntimeFuture<'a, ()> {
        self.backend.drain_execution(registration)
    }
    pub fn register_ask(
        &self,
        binding: ToolAskBinding,
    ) -> Result<crate::ToolAskRegistration, ToolRuntimeError> {
        self.backend.register_ask(binding)
    }
    pub fn unregister_ask(
        &self,
        registration: &crate::ToolAskRegistration,
    ) -> Result<bool, ToolRuntimeError> {
        self.backend.unregister_ask(registration)
    }
    pub fn register_before(
        &self,
        binding: ToolBeforeBinding,
    ) -> Result<crate::ToolBeforeRegistration, ToolRuntimeError> {
        self.backend.register_before(binding)
    }
    pub fn unregister_before(
        &self,
        registration: &crate::ToolBeforeRegistration,
    ) -> Result<bool, ToolRuntimeError> {
        self.backend.unregister_before(registration)
    }
}

impl cordis_rs::Service for ToolRuntimeService {
    const NAME: &'static str = "codeagent.tool.runtime";
}

impl ToolCatalog for ToolRuntimeService {
    fn register(
        &self,
        scope: &ScopeKey,
        definition: ToolDefinition,
        options: ToolRegistrationOptions,
    ) -> Result<ToolRegistration, ToolRuntimeError> {
        self.backend.register(scope, definition, options)
    }
    fn unregister(&self, registration: &ToolRegistration) -> Result<bool, ToolRuntimeError> {
        self.backend.unregister(registration)
    }
    fn schemas(&self, query: &ToolSchemaQuery) -> Result<ToolSchemaSnapshot, ToolRuntimeError> {
        self.backend.schemas(query)
    }
    fn lookup(
        &self,
        name: &ToolName,
        access: &ToolAccessPolicy,
    ) -> Result<Option<ToolInfo>, ToolRuntimeError> {
        self.backend.lookup(name, access)
    }
}

impl ToolGateway for ToolRuntimeService {
    fn prepare<'a>(
        &'a self,
        call: ToolCall,
        context: ToolCallContext,
    ) -> ToolPreparationFuture<'a> {
        self.backend.prepare(call, context)
    }
    fn execution_mode(
        &self,
        prepared: &ToolPreparedCall,
    ) -> Result<ToolExecutionMode, ToolRuntimeError> {
        self.backend.execution_mode(prepared)
    }
    fn invoke<'a>(
        &'a self,
        prepared: ToolPreparedCall,
    ) -> ToolRuntimeFuture<'a, Arc<ToolInvocationResult>> {
        self.backend.invoke(prepared)
    }
    fn reject<'a>(
        &'a self,
        call: ToolCall,
        context: ToolCallContext,
        error: ToolRuntimeError,
    ) -> ToolRuntimeFuture<'a, Arc<ToolInvocationResult>> {
        self.backend.reject(call, context, error)
    }
}

/// Read-only notification before entering the registered tool body. It does not
/// authorize execution or promise that external side effects have begun.
///
/// ```compile_fail
/// fn cancel_notice(notice: &core_services::ToolRunningNotice) {
///     notice.cancellation_token.cancel();
/// }
/// ```
#[derive(Clone, Debug)]
pub struct ToolRunningNotice {
    pub invocation: crate::ToolInvocationReference,
    pub sequence: u64,
    pub call: Arc<ToolCall>,
    pub caller: crate::ToolCallerReference,
    pub effective_arguments: Arc<serde_json::Value>,
    pub registration: Arc<crate::ToolInvocationRegistration>,
    pub mode: ToolExecutionMode,
}
pub struct ToolRunningEvent;
impl cordis_rs::Event for ToolRunningEvent {
    const NAME: &'static str = "tool.execute.running";
    type Args = ToolRunningNotice;
    type Output = ();
}
#[derive(Clone, Debug)]
pub struct ToolResultNotice {
    pub invocation: crate::ToolInvocationReference,
    pub sequence: u64,
    pub result: Arc<ToolInvocationResult>,
}
/// Best-effort, read-only execution exception observation. It cannot replace a
/// product or settle a call, and is neither durable recording nor cleanup proof.
#[derive(Clone, Debug)]
pub struct ToolFailureNotice {
    pub invocation: crate::ToolInvocationReference,
    pub sequence: u64,
    pub failure: Arc<crate::ToolExecutionFailure>,
}
pub struct ToolFailureEvent;
/// Observers cannot return a replacement tool product.
/// ```compile_fail
/// let listener = cordis_rs::Listener::<core_services::ToolFailureEvent>::observer_sync(
///     |_, _| Ok(crate::ToolResult::text("replacement"))
/// );
/// ```
impl cordis_rs::Event for ToolFailureEvent {
    const NAME: &'static str = "tool.execute.failure";
    type Args = ToolFailureNotice;
    type Output = ();
}
pub struct ToolResultEvent;
impl cordis_rs::Event for ToolResultEvent {
    const NAME: &'static str = "tool.execute.result";
    type Args = ToolResultNotice;
    type Output = ();
}

/// Best-effort invalidation hint after an effective registry view commits.
/// Contains no names, schemas, sources, credentials or registration controls.
/// Retired dominates every revision of this view instance. Reconcile a live
/// snapshot by its view reference plus revision; delivery can be lost/reordered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolRegistryChangedNotice {
    pub view: crate::ToolRegistryViewReference,
    pub revision: u64,
    pub change: crate::ToolRegistryViewChange,
}
pub struct ToolRegistryChangedEvent;
impl cordis_rs::Event for ToolRegistryChangedEvent {
    const NAME: &'static str = "tool.registry.changed";
    type Args = ToolRegistryChangedNotice;
    type Output = ();
}

/// Read-only, lossy progress projection. Delivery may be late or reordered;
/// invocation plus sequence identifies the original publication attempt.
/// It is neither durable recording nor an effect-release receipt.
/// ```compile_fail
/// fn cancel(notice: &core_services::ToolProgressNotice) {
///     notice.cancellation_token.cancel();
/// }
/// ```
#[derive(Clone, Debug)]
pub struct ToolProgressNotice {
    pub invocation: crate::ToolInvocationReference,
    pub sequence: u64,
    pub call_id: core_contracts::ToolCallId,
    /// The assistant message that carries this call, as given by the caller.
    /// `None` when the call was not issued with a message location.
    pub message_id: Option<String>,
    pub caller: crate::ToolCallerReference,
    pub registration: Arc<crate::ToolInvocationRegistration>,
    pub progress: Arc<crate::ToolProgress>,
}
pub struct ToolProgressEvent;
impl cordis_rs::Event for ToolProgressEvent {
    const NAME: &'static str = "tool.execute.progress";
    type Args = ToolProgressNotice;
    type Output = ();
}
