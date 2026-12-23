//! One-call Ask resolution, independent of approval persistence or interaction.
use super::{ToolCallOrigin, ToolPolicyInput, ToolRuntimeError};
use crate::ScopeKey;
use std::{fmt, future::Future, pin::Pin, sync::Arc};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AskResolution {
    Allow,
    Rejected { reason: String },
    Cancelled,
    Unavailable,
}

/// Presentation of one frozen call. Reasons are ordinary policy explanations,
/// not persistent grant scopes. All applicable policy reasons are retained;
/// this protocol does not authorize combining arbitrary persistent grants.
#[derive(Clone, Debug)]
pub struct ToolAskInput {
    execution: Arc<ToolPolicyInput>,
    reasons: Arc<[String]>,
}
impl ToolAskInput {
    pub fn new(execution: Arc<ToolPolicyInput>, reasons: Vec<String>) -> Self {
        Self {
            execution,
            reasons: reasons.into(),
        }
    }
    pub fn execution(&self) -> &ToolPolicyInput {
        &self.execution
    }
    pub fn reasons(&self) -> &[String] {
        &self.reasons
    }
    pub fn origin(&self) -> &ToolCallOrigin {
        self.execution.origin()
    }
}

pub type ToolAskFuture =
    Pin<Box<dyn Future<Output = Result<AskResolution, ToolRuntimeError>> + Send + 'static>>;
/// Routing is synchronous and must have no interaction side effects. Only a
/// Handle future may create interaction; its adapter claims this call before
/// polling it, and never supplies it with a continuation to another handler.
pub enum ToolAskRoute {
    Next,
    Handle(ToolAskFuture),
}
pub type ToolAskHandler =
    Arc<dyn Fn(Arc<ToolAskInput>) -> Result<ToolAskRoute, ToolRuntimeError> + Send + Sync>;

struct AskIdentity {
    scope: ScopeKey,
    generation: u64,
}
/// Revokes this exact handler registration, not a later remount. Revocation
/// closes future admission; its synchronous receipt is not a resource drain.
#[derive(Clone)]
pub struct ToolAskRegistration(Arc<AskIdentity>);
impl ToolAskRegistration {
    pub fn new(scope: ScopeKey, generation: u64) -> Self {
        Self(Arc::new(AskIdentity { scope, generation }))
    }
    pub fn scope(&self) -> &ScopeKey {
        &self.0.scope
    }
    pub fn generation(&self) -> u64 {
        self.0.generation
    }
}
impl PartialEq for ToolAskRegistration {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ToolAskRegistration {}
impl fmt::Debug for ToolAskRegistration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolAskRegistration")
            .field("generation", &self.generation())
            .finish_non_exhaustive()
    }
}
