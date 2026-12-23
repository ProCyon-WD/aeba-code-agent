//! Cordis protocol for around and delegate over one admitted, frozen call.
use crate::{ScopeKey, ToolBodyOutput, ToolExecutionInput};
use cordis_rs::{Event, EventNamespace, EventRouting, GenerationCancellation};
use std::{any::Any, fmt, sync::Arc};

#[derive(Clone)]
pub struct ToolExecutionBinding {
    identity: Arc<()>,
    scope: ScopeKey,
    priority: i64,
    namespace: EventNamespace,
    routing: EventRouting,
    owner: GenerationCancellation,
    around: bool,
    delegate: bool,
}
impl ToolExecutionBinding {
    pub fn new(
        scope: ScopeKey,
        priority: i64,
        namespace: EventNamespace,
        routing: EventRouting,
        owner: GenerationCancellation,
        around: bool,
        delegate: bool,
    ) -> Self {
        Self {
            identity: Arc::new(()),
            scope,
            priority,
            namespace,
            routing,
            owner,
            around,
            delegate,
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
    pub fn has_around(&self) -> bool {
        self.around
    }
    pub fn has_delegate(&self) -> bool {
        self.delegate
    }
}
#[derive(Clone)]
pub struct ToolExecuteRequest {
    input: Arc<ToolExecutionInput>,
    binding: Arc<dyn Any + Send + Sync>,
}
impl ToolExecuteRequest {
    pub fn new<T: Any + Send + Sync>(input: Arc<ToolExecutionInput>, binding: T) -> Self {
        Self {
            input,
            binding: Arc::new(binding),
        }
    }
    pub fn input(&self) -> &ToolExecutionInput {
        &self.input
    }
    pub fn binding<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.binding.downcast_ref()
    }
}
impl fmt::Debug for ToolExecuteRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolExecuteRequest")
            .field("input", &self.input)
            .finish_non_exhaustive()
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum ToolDelegation {
    NotHandled,
    Handled(ToolBodyOutput),
}
pub struct ToolExecuteEvent;
impl Event for ToolExecuteEvent {
    const NAME: &'static str = "tool.execute";
    type Args = ToolExecuteRequest;
    type Output = ToolBodyOutput;
}
pub struct ToolDelegateEvent;
impl Event for ToolDelegateEvent {
    const NAME: &'static str = "tool.execute.delegate";
    type Args = ToolExecuteRequest;
    type Output = ToolDelegation;
}
