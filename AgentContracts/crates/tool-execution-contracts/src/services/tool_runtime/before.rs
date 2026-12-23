//! Typed Cordis before-policy binding on the existing Runtime service.
use crate::{PreToolDecision, ScopeKey, ToolPolicyId, ToolPolicyInput};
use cordis_rs::{Event, EventNamespace, EventRouting, GenerationCancellation};
use std::{any::Any, fmt, sync::Arc};

/// Trusted assembly's binding of one policy instance to its Cordis owner.
#[derive(Clone)]
pub struct ToolBeforeBinding {
    id: ToolPolicyId,
    scope: ScopeKey,
    priority: i64,
    namespace: EventNamespace,
    routing: EventRouting,
    owner: GenerationCancellation,
}
impl ToolBeforeBinding {
    pub fn new(
        id: ToolPolicyId,
        scope: ScopeKey,
        priority: i64,
        namespace: EventNamespace,
        routing: EventRouting,
        owner: GenerationCancellation,
    ) -> Self {
        Self {
            id,
            scope,
            priority,
            namespace,
            routing,
            owner,
        }
    }
    pub fn id(&self) -> &ToolPolicyId {
        &self.id
    }
    pub fn scope(&self) -> &ScopeKey {
        &self.scope
    }
    pub fn priority(&self) -> i64 {
        self.priority
    }
    pub fn namespace(&self) -> EventNamespace {
        self.namespace
    }
    pub fn routing(&self) -> &EventRouting {
        &self.routing
    }
    pub fn is_active(&self) -> bool {
        !self.owner.is_cancelled()
    }
    pub async fn cancelled(&self) {
        self.owner.cancelled().await;
    }
}

/// Policy arguments carry no dispatch privilege. The issuing Runtime privately
/// binds a single evaluator assessment; middleware cannot mint that assessment
/// or record a replacement verdict by rebuilding these presentation fields.
#[derive(Clone)]
pub struct ToolBeforeRequest {
    input: Arc<ToolPolicyInput>,
    binding: Arc<dyn Any + Send + Sync>,
}
impl ToolBeforeRequest {
    pub fn new<T: Any + Send + Sync>(input: Arc<ToolPolicyInput>, binding: T) -> Self {
        Self {
            input,
            binding: Arc::new(binding),
        }
    }
    pub fn input(&self) -> &ToolPolicyInput {
        &self.input
    }
    pub fn binding<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.binding.downcast_ref()
    }
}
impl fmt::Debug for ToolBeforeRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolBeforeRequest")
            .field("input", &self.input)
            .finish_non_exhaustive()
    }
}
pub struct ToolBeforeEvent;
impl Event for ToolBeforeEvent {
    const NAME: &'static str = "tool.execute.before";
    type Args = ToolBeforeRequest;
    type Output = PreToolDecision;
}
