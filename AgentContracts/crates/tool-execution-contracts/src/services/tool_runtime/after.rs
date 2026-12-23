//! Typed whole-artifact governance on the existing Runtime service.
use crate::{ScopeKey, ToolAfterInput, ToolOutputDraft, ToolPolicyId};
use cordis_rs::FiberState;
use cordis_rs::{
    Context, EffectHandle, Event, EventNamespace, EventRouting, EventScope, FiberId,
    GenerationCancellation, ListenerInfo, ListenerKind,
};
use std::{
    any::Any,
    fmt,
    sync::{Arc, OnceLock},
};

/// Trusted adapter proof for its one typed producer in a fresh namespace.
/// e618 has no public exact publication receipt: published metadata is checked
/// before admission, with exact resource liveness rechecked under registry lock.
/// No Context is retained and inspecting this proof never executes a callback.
#[derive(Clone)]
pub struct ToolAfterProducer {
    namespace: EventNamespace,
    scope: EventScope,
    resource: EffectHandle,
    owner: FiberId,
    publication: Arc<OnceLock<ListenerInfo>>,
}
impl ToolAfterProducer {
    pub fn new(
        namespace: EventNamespace,
        scope: EventScope,
        resource: EffectHandle,
        owner: FiberId,
    ) -> Self {
        Self {
            namespace,
            scope,
            resource,
            owner,
            publication: Arc::new(OnceLock::new()),
        }
    }
    pub fn namespace(&self) -> EventNamespace {
        self.namespace
    }
    pub fn routing(&self) -> EventRouting {
        EventRouting::TargetAndAncestors(self.scope.clone())
    }
    pub fn is_active(&self) -> bool {
        self.resource.is_active()
    }
    /// Recheck the weak exact publication location, not a cached ready boolean.
    pub fn is_ready(&self) -> bool {
        self.is_active()
            && self.publication.get().is_some_and(|info| {
                info.context()
                    .and_then(|c| c.fiber())
                    .is_some_and(|fiber| fiber.state().state == FiberState::Active)
            })
    }
    pub fn is_published(&self, runtime: &Context) -> bool {
        if !self.is_active() {
            return false;
        }
        let Ok(context) = runtime.with_event_namespace(self.namespace) else {
            return false;
        };
        let published = context.event_listeners().into_iter().find(|info| {
            info.event_name() == ToolAfterEvent::NAME
                && info.kind() == ListenerKind::Around
                && info.owner() == Some(self.owner)
                && info.event_scope() == Some(&self.scope)
                && info
                    .context()
                    .and_then(|c| c.fiber())
                    .is_some_and(|fiber| fiber.state().state == FiberState::Active)
        });
        if let Some(info) = published {
            let _ = self.publication.set(info);
            self.is_ready()
        } else {
            false
        }
    }
}

#[derive(Clone)]
pub struct ToolAfterBinding {
    identity: Arc<()>,
    id: ToolPolicyId,
    scope: ScopeKey,
    priority: i64,
    namespace: EventNamespace,
    routing: EventRouting,
    owner: GenerationCancellation,
    producer: ToolAfterProducer,
}
impl ToolAfterBinding {
    pub fn new(
        id: ToolPolicyId,
        scope: ScopeKey,
        priority: i64,
        namespace: EventNamespace,
        routing: EventRouting,
        owner: GenerationCancellation,
        producer: ToolAfterProducer,
    ) -> Self {
        Self {
            identity: Arc::new(()),
            id,
            scope,
            priority,
            namespace,
            routing,
            owner,
            producer,
        }
    }
    pub fn id(&self) -> &ToolPolicyId {
        &self.id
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
        !self.owner.is_cancelled() && self.producer.is_active()
    }
    pub fn producer(&self) -> &ToolAfterProducer {
        &self.producer
    }
    pub async fn cancelled(&self) {
        self.owner.cancelled().await;
    }
}
#[derive(Clone)]
pub struct ToolAfterRequest {
    input: Arc<ToolAfterInput>,
    binding: Arc<dyn Any + Send + Sync>,
}
impl ToolAfterRequest {
    pub fn new<T: Any + Send + Sync>(input: Arc<ToolAfterInput>, binding: T) -> Self {
        Self {
            input,
            binding: Arc::new(binding),
        }
    }
    pub fn input(&self) -> &ToolAfterInput {
        &self.input
    }
    pub fn binding<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.binding.downcast_ref()
    }
}
impl fmt::Debug for ToolAfterRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolAfterRequest")
            .field("input", &self.input)
            .finish_non_exhaustive()
    }
}
/// One policy's output in the governance waterfall, bound to the assessment
/// that issued it. Only the issuing Runtime recognizes its private binding;
/// a receipt forged or replayed from another call is rejected.
#[derive(Clone)]
pub struct ToolAfterReceipt {
    value: Arc<ToolOutputDraft>,
    binding: Arc<dyn Any + Send + Sync>,
}
impl ToolAfterReceipt {
    pub fn new<T: Any + Send + Sync>(value: Arc<ToolOutputDraft>, binding: T) -> Self {
        Self {
            value,
            binding: Arc::new(binding),
        }
    }
    pub fn value(&self) -> &ToolOutputDraft {
        &self.value
    }
    pub fn binding<T: Any + Send + Sync>(&self) -> Option<&T> {
        self.binding.downcast_ref()
    }
}
impl fmt::Debug for ToolAfterReceipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolAfterReceipt").finish_non_exhaustive()
    }
}
pub struct ToolAfterEvent;
impl Event for ToolAfterEvent {
    const NAME: &'static str = "tool.execute.after";
    type Args = ToolAfterRequest;
    type Output = ToolAfterReceipt;
}
