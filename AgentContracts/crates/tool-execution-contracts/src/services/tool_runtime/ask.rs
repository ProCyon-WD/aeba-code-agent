//! Typed Ask waterfall. No approval service lookup or interaction dependency.
use crate::{AskResolution, ScopeKey, ToolAskInput};
use cordis_rs::{Event, EventNamespace, EventRouting, GenerationCancellation};
use std::{any::Any, fmt, sync::Arc};

#[derive(Clone)]
pub struct ToolAskBinding {
    identity: Arc<()>,
    scope: ScopeKey,
    priority: i64,
    namespace: EventNamespace,
    routing: EventRouting,
    owner: GenerationCancellation,
}
impl ToolAskBinding {
    pub fn new(
        scope: ScopeKey,
        priority: i64,
        namespace: EventNamespace,
        routing: EventRouting,
        owner: GenerationCancellation,
    ) -> Self {
        Self {
            identity: Arc::new(()),
            scope,
            priority,
            namespace,
            routing,
            owner,
        }
    }
    pub fn same_instance(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.identity, &other.identity)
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

/// Read-only input plus an issuing Runtime's private assessment. Rebuilding the
/// presentation data does not mint a valid claim or change the frozen binding.
#[derive(Clone)]
pub struct ToolAskRequest {
    input: Arc<ToolAskInput>,
    binding: Arc<dyn Any + Send + Sync>,
}
impl ToolAskRequest {
    pub fn new<T: Any + Send + Sync>(input: Arc<ToolAskInput>, binding: T) -> Self {
        Self {
            input,
            binding: Arc::new(binding),
        }
    }
    pub fn input(&self) -> &ToolAskInput {
        &self.input
    }
    pub fn binding<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.binding.downcast_ref()
    }
}
impl fmt::Debug for ToolAskRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolAskRequest")
            .field("input", &self.input)
            .finish_non_exhaustive()
    }
}
pub struct ToolAskEvent;
impl Event for ToolAskEvent {
    const NAME: &'static str = "tool.execute.ask";
    type Args = ToolAskRequest;
    type Output = AskResolution;
}
