//! Trusted registration and transport receipts for optional input rewriting.
use crate::{ScopeKey, ToolInputRewriteInput};
use cordis_rs::{Event, EventNamespace, EventRouting, GenerationCancellation};
use serde_json::Value;
use std::{any::Any, fmt, sync::Arc};

/// Where a rewriter runs relative to permission evaluation.
///
/// `PreApproval` runs before schema validation and every permission check;
/// `PostApproval` runs after before/ask/guards have all allowed the call and
/// immediately before execution. A `PostApproval` rewriter is therefore the
/// final authority on the arguments a tool body observes, and only trusted
/// assembly may register one.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RewriteStage {
    #[default]
    PreApproval,
    PostApproval,
}

#[derive(Clone)]
pub struct ToolInputRewriteBinding {
    identity: Arc<()>,
    scope: ScopeKey,
    priority: i64,
    namespace: EventNamespace,
    routing: EventRouting,
    owner: GenerationCancellation,
    stage: RewriteStage,
}
impl ToolInputRewriteBinding {
    pub fn new(
        scope: ScopeKey,
        priority: i64,
        namespace: EventNamespace,
        routing: EventRouting,
        owner: GenerationCancellation,
    ) -> Self {
        Self::at_stage(
            scope,
            priority,
            namespace,
            routing,
            owner,
            RewriteStage::PreApproval,
        )
    }
    /// Build a binding for an explicit stage; `new` is `PreApproval`.
    pub fn at_stage(
        scope: ScopeKey,
        priority: i64,
        namespace: EventNamespace,
        routing: EventRouting,
        owner: GenerationCancellation,
        stage: RewriteStage,
    ) -> Self {
        Self {
            identity: Arc::new(()),
            scope,
            priority,
            namespace,
            routing,
            owner,
            stage,
        }
    }
    pub fn stage(&self) -> RewriteStage {
        self.stage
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
#[derive(Clone)]
pub struct ToolInputRewriteRequest {
    input: Arc<ToolInputRewriteInput>,
    binding: Arc<dyn Any + Send + Sync>,
}
impl ToolInputRewriteRequest {
    pub fn new<T: Any + Send + Sync>(input: Arc<ToolInputRewriteInput>, binding: T) -> Self {
        Self {
            input,
            binding: Arc::new(binding),
        }
    }
    pub fn input(&self) -> &ToolInputRewriteInput {
        &self.input
    }
    pub fn binding<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.binding.downcast_ref()
    }
}
impl fmt::Debug for ToolInputRewriteRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolInputRewriteRequest")
            .field("input", &self.input)
            .finish_non_exhaustive()
    }
}
/// A transport acknowledgment, not a second API for proposing replacement
/// values. Only the issuing Runtime recognizes its private call/producer bind.
#[derive(Clone)]
pub struct ToolInputRewriteReceipt {
    value: Arc<Value>,
    binding: Arc<dyn Any + Send + Sync>,
}
impl ToolInputRewriteReceipt {
    pub fn new<T: Any + Send + Sync>(value: Arc<Value>, binding: T) -> Self {
        Self {
            value,
            binding: Arc::new(binding),
        }
    }
    pub fn value(&self) -> &Value {
        &self.value
    }
    pub fn binding<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.binding.downcast_ref()
    }
}
impl fmt::Debug for ToolInputRewriteReceipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolInputRewriteReceipt")
            .finish_non_exhaustive()
    }
}
pub struct ToolInputRewriteEvent;
impl Event for ToolInputRewriteEvent {
    const NAME: &'static str = "tool.input.rewrite";
    type Args = ToolInputRewriteRequest;
    type Output = ToolInputRewriteReceipt;
}
