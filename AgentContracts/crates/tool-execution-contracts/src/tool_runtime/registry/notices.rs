//! Non-authorizing registry-instance and effective-view change correlation.
use crate::ToolScopeReference;
use std::{fmt, sync::Arc};

/// A Runtime-private generation projected onto the observation plane. It cannot
/// recover the generation token, registry, route, authority or any executor.
#[derive(Clone)]
pub struct ToolRegistryViewReference(Arc<()>);
impl ToolRegistryViewReference {
    /// Trusted Runtime construction: keep the generation token private. A new
    /// unrelated token cannot name an existing registry instance. The reference
    /// itself never exposes that token or grants registration/dispatch rights.
    pub fn from_runtime_generation(generation: Arc<()>) -> Self {
        Self(generation)
    }
}
impl PartialEq for ToolRegistryViewReference {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ToolRegistryViewReference {}
impl fmt::Debug for ToolRegistryViewReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolRegistryViewReference")
            .finish_non_exhaustive()
    }
}

/// Actual winner-instance changes. Retired closes the entire view, not one
/// scope: on that instance it dominates all revisions, including equal MAX or
/// delayed registration notices. Notifications may be lost or delivered out of
/// order; they are invalidation hints, not a durable log or execution leases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolRegistryViewChange {
    Registered {
        scope: ToolScopeReference,
        registration_generation: u64,
    },
    Unregistered {
        scope: ToolScopeReference,
        registration_generation: u64,
    },
    Retired,
}
