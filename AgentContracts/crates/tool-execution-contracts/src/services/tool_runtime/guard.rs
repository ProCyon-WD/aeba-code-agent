//! Trusted direct guard callback and its actual Cordis generation owner.
use crate::{ToolGuard, ToolGuardFuture, ToolPolicyInput, ToolRegistration};
use cordis_rs::{FiberHandle, FiberState, GenerationCancellation};
use std::sync::Arc;

/// Direct callback plus the actual SDK producer and run. The control binding
/// retains that Fiber while registered/evaluating; it is not a read-only
/// notification reference. Withdrawal releases it outside Runtime state locks.
/// No Fiber or cancellation authority is passed to the guard's policy input.
#[derive(Clone)]
pub struct ToolGuardBinding {
    target: ToolRegistration,
    guard: ToolGuard,
    owner: GenerationCancellation,
    producer: FiberHandle,
}
impl ToolGuardBinding {
    /// The exact registration is mandatory. This binding never follows a tool
    /// name, requests approval, or grants the caller access to its target.
    pub fn new(
        target: ToolRegistration,
        guard: ToolGuard,
        owner: GenerationCancellation,
        producer: FiberHandle,
    ) -> Self {
        Self {
            target,
            guard,
            owner,
            producer,
        }
    }
    pub fn target(&self) -> &ToolRegistration {
        &self.target
    }
    pub fn is_active(&self) -> bool {
        !self.owner.is_cancelled()
    }
    /// Initial apply is not publication. Check the actual committed SDK Fiber
    /// state as well as the exact run's cancellation, including on remount.
    pub fn is_ready(&self) -> bool {
        self.is_active() && self.producer.state().state == FiberState::Active
    }
    pub fn evaluate(&self, input: Arc<ToolPolicyInput>) -> ToolGuardFuture {
        (self.guard)(input)
    }
    pub async fn cancelled(&self) {
        self.owner.cancelled().await;
    }
}
