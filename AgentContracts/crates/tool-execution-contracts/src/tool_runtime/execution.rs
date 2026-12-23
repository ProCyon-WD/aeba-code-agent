//! Effectful execution extensions. Raw output still belongs to the definition's
//! descriptor; these interfaces carry no final result or registration control.
use super::{
    ToolBodyOutput, ToolExecutionFeedback, ToolPolicyInput, ToolRuntimeError, ToolRuntimeFuture,
};
use crate::ScopeKey;
use std::{fmt, sync::Arc, time::Instant};

#[derive(Clone, Debug)]
pub struct ToolExecutionInput {
    input: Arc<ToolPolicyInput>,
    deadline: Instant,
    feedback: ToolExecutionFeedback,
}
impl ToolExecutionInput {
    pub fn new(
        input: Arc<ToolPolicyInput>,
        deadline: Instant,
        feedback: ToolExecutionFeedback,
    ) -> Self {
        Self {
            input,
            deadline,
            feedback,
        }
    }
    /// Append data while this call is open. Selectors retain their no-effects
    /// contract; a Handled future/around callback uses this bound channel.
    pub fn defer_context(&self, value: serde_json::Value) -> Result<(), ToolRuntimeError> {
        self.feedback.defer_context(value)
    }
    pub fn report_progress(
        &self,
        channel: impl Into<String>,
        delta: serde_json::Value,
    ) -> Result<(), ToolRuntimeError> {
        self.feedback.report_progress(channel, delta)
    }
    pub fn input(&self) -> &ToolPolicyInput {
        &self.input
    }
    pub fn deadline(&self) -> Instant {
        self.deadline
    }
}
pub type ToolBodyFuture = ToolRuntimeFuture<'static, ToolBodyOutput>;
/// One bound continuation. Calling starts owned work immediately; dropping its
/// returned wait does not drop that work. Clones share the same one-use gate.
#[derive(Clone)]
pub struct ToolExecuteNext(Arc<dyn Fn(Option<Instant>) -> ToolBodyFuture + Send + Sync>);
impl ToolExecuteNext {
    pub fn new(next: impl Fn(Option<Instant>) -> ToolBodyFuture + Send + Sync + 'static) -> Self {
        Self(Arc::new(next))
    }
    pub fn run(&self) -> ToolBodyFuture {
        (self.0)(None)
    }
    /// Requests a deadline no later than this continuation's current deadline.
    /// The original caller cancellation remains active.
    pub fn run_before(&self, deadline: Instant) -> ToolBodyFuture {
        (self.0)(Some(deadline))
    }
}
pub type ToolAroundHandler =
    Arc<dyn Fn(Arc<ToolExecutionInput>, ToolExecuteNext) -> ToolBodyFuture + Send + Sync>;
/// Selection is synchronous and must have no interaction or execution effects.
/// Once Handled is claimed, its future cannot return NotHandled or try another
/// handler. Only its raw output or error can complete the admitted call.
/// Purity of selection is a trusted callback contract, not a sandbox for
/// arbitrary Rust code in the same process. Final outcomes are not raw output:
/// ```compile_fail
/// use core_contracts::{ToolDelegateRoute, ToolOutcome, ToolResult};
/// let route = ToolDelegateRoute::Handled(Box::pin(async {
///     Ok(ToolOutcome::Completed(ToolResult::text("already described")))
/// }));
/// ```
pub enum ToolDelegateRoute {
    NotHandled,
    Handled(ToolBodyFuture),
}
pub type ToolDelegateHandler = Arc<
    dyn Fn(Arc<ToolExecutionInput>) -> Result<ToolDelegateRoute, super::ToolRuntimeError>
        + Send
        + Sync,
>;

struct Identity {
    scope: ScopeKey,
    generation: u64,
}
/// Exact execution-extension revocation handle; a receipt is not a drain.
#[derive(Clone)]
pub struct ToolExecutionRegistration(Arc<Identity>);
impl ToolExecutionRegistration {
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
impl PartialEq for ToolExecutionRegistration {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ToolExecutionRegistration {}
impl fmt::Debug for ToolExecutionRegistration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolExecutionRegistration")
            .field("generation", &self.generation())
            .finish_non_exhaustive()
    }
}
