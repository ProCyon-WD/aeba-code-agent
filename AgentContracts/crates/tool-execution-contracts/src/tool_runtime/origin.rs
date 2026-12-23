//! Trusted read-only request correlation shared by control callbacks.
use core_contracts::{
    AgentIdentity, CallContext, RequestId, SessionId, SubjectId, TraceId, TurnId, WorkspaceId,
};
use std::time::Instant;

/// Captured request data, without cancellation control, credentials or sinks.
/// Runtime preserves missing identifiers; model arguments never supply them.
/// This correlation grants no file, tool or approval permission.
/// ```compile_fail
/// fn control(input: &core_contracts::ToolPolicyInput) {
///     input.origin().cancellation_token.cancel();
/// }
/// ```
#[derive(Clone, Debug)]
pub struct ToolCallOrigin {
    request_id: RequestId,
    trace_id: TraceId,
    subject_id: SubjectId,
    workspace_id: Option<WorkspaceId>,
    session_id: Option<SessionId>,
    turn_id: Option<TurnId>,
    #[allow(deprecated)]
    identity: Option<AgentIdentity>,
    run_id: Option<String>,
    deadline: Instant,
}
impl ToolCallOrigin {
    pub fn from_context(context: &CallContext) -> Self {
        Self {
            request_id: context.request_id.clone(),
            trace_id: context.trace_id.clone(),
            subject_id: context.subject_id.clone(),
            workspace_id: context.workspace_id.clone(),
            session_id: context.session_id.clone(),
            turn_id: context.turn_id.clone(),
            identity: context.identity.clone(),
            run_id: context.run_id.clone(),
            deadline: context.deadline,
        }
    }
    pub fn request_id(&self) -> &RequestId {
        &self.request_id
    }
    pub fn trace_id(&self) -> &TraceId {
        &self.trace_id
    }
    pub fn subject_id(&self) -> &SubjectId {
        &self.subject_id
    }
    pub fn workspace_id(&self) -> Option<&WorkspaceId> {
        self.workspace_id.as_ref()
    }
    pub fn session_id(&self) -> Option<&SessionId> {
        self.session_id.as_ref()
    }
    pub fn turn_id(&self) -> Option<&TurnId> {
        self.turn_id.as_ref()
    }
    /// 发起调用代理实例的身份；非运行内发起、未登记或旧调用为 `None`。
    pub fn identity(&self) -> Option<&AgentIdentity> {
        self.identity.as_ref()
    }
    /// 本次调用所属的运行；非运行内发起的调用、旧调用方没有设置时为 `None`。
    pub fn run_id(&self) -> Option<&str> {
        self.run_id.as_deref()
    }
    pub fn deadline(&self) -> Instant {
        self.deadline
    }
}
