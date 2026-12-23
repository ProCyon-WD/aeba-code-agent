//! Generic pre-dispatch decisions and non-controlling policy input.
use super::{ToolCall, ToolCallOrigin, ToolInvocationRegistration};
use crate::{ScopeKey, ToolCallerReference};
use core_contracts::CancellationToken;
use serde_json::Value;
use std::{fmt, future::Future, pin::Pin, sync::Arc, time::Instant};

#[derive(Clone)]
pub struct ToolPolicyId(Arc<()>);
impl ToolPolicyId {
    pub fn new() -> Self {
        Self(Arc::new(()))
    }
}
impl Default for ToolPolicyId {
    fn default() -> Self {
        Self::new()
    }
}
impl PartialEq for ToolPolicyId {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ToolPolicyId {}
impl fmt::Debug for ToolPolicyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolPolicyId").finish_non_exhaustive()
    }
}

/// Observe fused cancellation without the authority to cancel the caller.
/// ```compile_fail
/// fn cancel(input: &core_contracts::ToolPolicyInput) { input.cancellation().cancel(); }
/// ```
#[derive(Clone, Debug)]
pub struct ToolCancellationView(CancellationToken);
impl ToolCancellationView {
    pub fn new(token: CancellationToken) -> Self {
        Self(token)
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.is_cancelled()
    }
}

/// Immutable input for before policies and guards. No caller credential,
/// registration control, dispatch receipt or mutable cancellation token.
#[derive(Clone, Debug)]
pub struct ToolPolicyInput {
    call: Arc<ToolCall>,
    caller: ToolCallerReference,
    registration: Arc<ToolInvocationRegistration>,
    effective: Arc<Value>,
    cancellation: ToolCancellationView,
    origin: ToolCallOrigin,
}
impl ToolPolicyInput {
    pub fn new(
        call: Arc<ToolCall>,
        caller: ToolCallerReference,
        registration: Arc<ToolInvocationRegistration>,
        effective: Arc<Value>,
        cancellation: ToolCancellationView,
        origin: ToolCallOrigin,
    ) -> Self {
        Self {
            call,
            caller,
            registration,
            effective,
            cancellation,
            origin,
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
    pub fn effective_arguments(&self) -> &Value {
        &self.effective
    }
    /// Whether the tool declared that this executor cannot modify durable
    /// state. This is registration metadata, not a policy decision.
    pub fn is_read_only(&self) -> bool {
        self.registration.is_read_only()
    }
    /// The absolute durable subject declared for this call, when it has one.
    pub fn subject_path(&self) -> Option<String> {
        self.registration.subject_path().map(str::to_owned)
    }
    pub fn cancellation(&self) -> &ToolCancellationView {
        &self.cancellation
    }
    pub fn origin(&self) -> &ToolCallOrigin {
        &self.origin
    }
    pub fn deadline(&self) -> Instant {
        self.origin.deadline()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PreToolDecision {
    Allow,
    /// 非交互调用先不执行，保留这次调用，宿主恢复后可再次触发。
    Deferred {
        reason: String,
    },
    Deny {
        reason: String,
        /// Stable denial category set by the policy that produced it, carried
        /// through to `ToolOutcome::Denied.code`. `None` when the policy does
        /// not classify its own refusals.
        code: Option<String>,
    },
    Ask {
        reason: String,
    },
}
/// Guards cannot request approval or turn a refusal into authorization.
/// ```compile_fail
/// let decision = core_contracts::ToolGuardDecision::Ask { reason: "ask".into() };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ToolGuardDecision {
    Allow,
    Deny { reason: String },
}
pub type ToolBeforeFuture = Pin<
    Box<dyn Future<Output = Result<PreToolDecision, super::ToolRuntimeError>> + Send + 'static>,
>;
pub type ToolBeforeEvaluator = Arc<dyn Fn(Arc<ToolPolicyInput>) -> ToolBeforeFuture + Send + Sync>;
pub type ToolGuardFuture = Pin<
    Box<dyn Future<Output = Result<ToolGuardDecision, super::ToolRuntimeError>> + Send + 'static>,
>;
pub type ToolGuard = Arc<dyn Fn(Arc<ToolPolicyInput>) -> ToolGuardFuture + Send + Sync>;

struct BeforeIdentity {
    id: ToolPolicyId,
    scope: ScopeKey,
    generation: u64,
}
/// Control handle for exactly one registered before-policy instance.
#[derive(Clone)]
pub struct ToolBeforeRegistration(Arc<BeforeIdentity>);
impl ToolBeforeRegistration {
    pub fn new(id: ToolPolicyId, scope: ScopeKey, generation: u64) -> Self {
        Self(Arc::new(BeforeIdentity {
            id,
            scope,
            generation,
        }))
    }
    pub fn id(&self) -> &ToolPolicyId {
        &self.0.id
    }
    pub fn scope(&self) -> &ScopeKey {
        &self.0.scope
    }
    pub fn generation(&self) -> u64 {
        self.0.generation
    }
}
impl PartialEq for ToolBeforeRegistration {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ToolBeforeRegistration {}
impl fmt::Debug for ToolBeforeRegistration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolBeforeRegistration")
            .field("generation", &self.generation())
            .finish_non_exhaustive()
    }
}
