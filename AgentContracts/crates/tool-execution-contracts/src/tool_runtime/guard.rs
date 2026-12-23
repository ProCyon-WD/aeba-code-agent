//! Control receipt for an independently attached deny-only guard.
use super::{ToolRegistration, ToolRegistrationReference};
use crate::ScopeKey;
use std::{fmt, sync::Arc};

struct GuardIdentity {
    scope: ScopeKey,
    target: ToolRegistrationReference,
    generation: u64,
}
/// Identifies one installed guard instance, never another guard with matching
/// labels. It retains neither its callback nor the target's execution permit.
#[derive(Clone)]
pub struct ToolGuardRegistration(Arc<GuardIdentity>);
impl ToolGuardRegistration {
    /// Backend construction creates a fresh identity; it does not install a
    /// guard or reproduce the identity of an existing registration.
    pub fn new(target: &ToolRegistration, generation: u64) -> Self {
        Self(Arc::new(GuardIdentity {
            scope: target.scope().clone(),
            target: target.reference(),
            generation,
        }))
    }
    pub fn scope(&self) -> &ScopeKey {
        &self.0.scope
    }
    pub fn target(&self) -> &ToolRegistrationReference {
        &self.0.target
    }
    pub fn generation(&self) -> u64 {
        self.0.generation
    }
}
impl PartialEq for ToolGuardRegistration {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ToolGuardRegistration {}
impl fmt::Debug for ToolGuardRegistration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolGuardRegistration")
            .field("generation", &self.generation())
            .finish_non_exhaustive()
    }
}
