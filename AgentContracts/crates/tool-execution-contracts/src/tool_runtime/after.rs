//! Whole-artifact output governance and bounded context data collection.
use super::{
    ToolCancellationView, ToolExecutionFeedback, ToolPolicyId, ToolPolicyInput, ToolRawOutput,
    ToolResult, ToolRuntimeError,
};
use crate::ScopeKey;
use serde_json::Value;
use std::{fmt, future::Future, pin::Pin, sync::Arc, time::Instant};

/// The value flowing through the output governance waterfall. Each policy
/// receives the draft produced by its downstream policies and returns the
/// draft its upstream policies will see. The innermost draft is the tool's
/// original result with no context additions.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolOutputDraft {
    pub result: ToolResult,
    pub context: Vec<Value>,
}
impl ToolOutputDraft {
    pub fn new(result: ToolResult) -> Self {
        Self {
            result,
            context: Vec::new(),
        }
    }
}
#[derive(Clone, Debug)]
/// Immutable governance input, including only observable stop state.
/// ```compile_fail
/// fn cancel(input: &core_contracts::ToolAfterInput) {
///     input.governance_cancellation().cancel();
/// }
/// ```
/// Context must be returned transactionally in the complete output draft:
/// ```compile_fail
/// fn bypass(input: &core_contracts::ToolAfterInput) {
///     input.defer_context(serde_json::json!("partial governance"));
/// }
/// ```
pub struct ToolAfterInput {
    execution: Arc<ToolPolicyInput>,
    raw: ToolRawOutput,
    previous: Arc<ToolResult>,
    stop: ToolCancellationView,
    deadline: Instant,
    feedback: ToolExecutionFeedback,
    /// 工具体实际运行的毫秒数；未启动时为 `None`。
    duration_ms: Option<u64>,
}
impl ToolAfterInput {
    pub fn new(
        execution: Arc<ToolPolicyInput>,
        raw: ToolRawOutput,
        previous: Arc<ToolResult>,
        stop: ToolCancellationView,
        deadline: Instant,
        feedback: ToolExecutionFeedback,
        duration_ms: Option<u64>,
    ) -> Self {
        Self {
            execution,
            raw,
            previous,
            stop,
            deadline,
            feedback,
            duration_ms,
        }
    }
    pub fn execution(&self) -> &ToolPolicyInput {
        &self.execution
    }
    /// Whether the tool declared that this executor cannot modify durable
    /// state. This is registration metadata, not a policy decision.
    pub fn is_read_only(&self) -> bool {
        self.execution.registration().is_read_only()
    }
    /// The absolute durable subject declared for this call, when it has one.
    pub fn subject_path(&self) -> Option<String> {
        self.execution
            .registration()
            .subject_path()
            .map(str::to_owned)
    }
    pub fn raw(&self) -> &ToolRawOutput {
        &self.raw
    }
    /// The tool's original result, before any output governance policy ran.
    pub fn previous(&self) -> &ToolResult {
        &self.previous
    }
    /// Independent settlement budget. The original caller cancellation and
    /// deadline remain observable on execution(); cancellation does not skip
    /// required output governance after actual execution.
    pub fn governance_deadline(&self) -> Instant {
        self.deadline
    }
    pub fn governance_cancellation(&self) -> &ToolCancellationView {
        &self.stop
    }
    /// 工具体实际运行的毫秒数；未启动时为 `None`。
    pub fn duration_ms(&self) -> Option<u64> {
        self.duration_ms
    }
    /// Progress is observational. Context additions still belong in the complete
    /// output draft, so a failed governance step cannot leak partial context.
    pub fn report_progress(
        &self,
        channel: impl Into<String>,
        delta: Value,
    ) -> Result<(), ToolRuntimeError> {
        self.feedback.report_progress(channel, delta)
    }
}
pub type ToolAfterFuture =
    Pin<Box<dyn Future<Output = Result<ToolOutputDraft, ToolRuntimeError>> + Send + 'static>>;
/// One link in the output governance waterfall. `downstream` is the draft the
/// next policy produced, or the tool's original result when this is the last
/// policy. Return it unchanged to pass it through, or return a modified copy.
/// Returning `Err` fails the whole governance pass: a required policy fails
/// the call, an optional one is bypassed and the original result is used.
pub type ToolAfterHandler =
    Arc<dyn Fn(Arc<ToolAfterInput>, ToolOutputDraft) -> ToolAfterFuture + Send + Sync>;

struct Identity {
    id: ToolPolicyId,
    scope: ScopeKey,
    generation: u64,
}
/// Revocation receipt for one exact producer. Unregister closes new admission;
/// only an explicit drain observes actual future/capture release.
#[derive(Clone)]
pub struct ToolAfterRegistration(Arc<Identity>);
impl ToolAfterRegistration {
    pub fn new(id: ToolPolicyId, scope: ScopeKey, generation: u64) -> Self {
        Self(Arc::new(Identity {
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
impl PartialEq for ToolAfterRegistration {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ToolAfterRegistration {}
impl fmt::Debug for ToolAfterRegistration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolAfterRegistration")
            .field("generation", &self.generation())
            .finish_non_exhaustive()
    }
}
