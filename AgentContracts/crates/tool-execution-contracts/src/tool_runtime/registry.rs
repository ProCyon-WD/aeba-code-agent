//! Trusted registration data and read-only schema projection.
mod deferral;
mod notices;
mod projection;

use super::{ToolRuntimeError, ToolSchema};
use crate::{ScopeKey, ToolAccessPolicy, ToolCapability, ToolName};
pub use deferral::*;
pub use notices::*;
pub use projection::ToolSchemaProjection;
use std::{collections::BTreeSet, fmt, sync::Arc};

/// An opaque source label. Its spelling never selects runtime behavior.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ToolSourceId(Arc<str>);

impl ToolSourceId {
    pub fn new(value: impl Into<String>) -> Result<Self, ToolRuntimeError> {
        let value = value.into();
        if value.is_empty() || value.len() > 256 {
            return Err(ToolRuntimeError::InvalidDefinition {
                detail: "source identifier must contain 1..=256 bytes".into(),
            });
        }
        Ok(Self(value.into()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Process-local registration ownership, independent of caller roles.
/// Clones retain ownership identity; a new value cannot identify an old owner.
#[derive(Clone)]
pub struct ToolRegistrationOwner(Arc<()>);

impl ToolRegistrationOwner {
    pub fn new() -> Self {
        Self(Arc::new(()))
    }
}
impl Default for ToolRegistrationOwner {
    fn default() -> Self {
        Self::new()
    }
}
impl PartialEq for ToolRegistrationOwner {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ToolRegistrationOwner {}
impl fmt::Debug for ToolRegistrationOwner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolRegistrationOwner")
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToolConflictPolicy {
    /// Reject an existing registration with the same name on a related route.
    #[default]
    Reject,
    /// Permit overlap. The nearest scope wins; within a scope, higher priority
    /// wins. Equal priorities within one scope are rejected, never tie-broken by
    /// source spelling, insertion order, or authorization.
    Shadow,
}

/// Immutable trusted assembly data. Disabled entries reserve their registration
/// but never participate in lookup or schema projection. Changing these options
/// requires a new registration and therefore a new instance.
#[derive(Clone, Debug)]
pub struct ToolRegistrationOptions {
    pub owner: ToolRegistrationOwner,
    pub source: ToolSourceId,
    pub conflict: ToolConflictPolicy,
    pub priority: i64,
    pub display_order: i64,
    pub enabled: bool,
}
impl ToolRegistrationOptions {
    pub fn new(owner: ToolRegistrationOwner, source: ToolSourceId) -> Self {
        Self {
            owner,
            source,
            conflict: ToolConflictPolicy::Reject,
            priority: 0,
            display_order: 0,
            enabled: true,
        }
    }
}

struct RegistrationIdentity {
    scope: ScopeKey,
    name: ToolName,
    generation: u64,
}

/// A backend-issued control receipt for exactly one registration instance.
/// Constructing the same labels creates another identity and cannot unregister
/// the original. Lookup and schemas never expose this control receipt.
#[derive(Clone)]
pub struct ToolRegistration(Arc<RegistrationIdentity>);
impl ToolRegistration {
    pub fn reference(&self) -> ToolRegistrationReference {
        ToolRegistrationReference(self.0.clone())
    }
    pub fn new(scope: ScopeKey, name: ToolName, generation: u64) -> Self {
        Self(Arc::new(RegistrationIdentity {
            scope,
            name,
            generation,
        }))
    }
    pub fn scope(&self) -> &ScopeKey {
        &self.0.scope
    }
    pub fn name(&self) -> &ToolName {
        &self.0.name
    }
    pub fn generation(&self) -> u64 {
        self.0.generation
    }
}

/// Non-controlling registration identity for notifications. This cannot be
/// converted into a registration handle, scope, capability or executor.
#[derive(Clone)]
pub struct ToolRegistrationReference(Arc<RegistrationIdentity>);
impl ToolRegistrationReference {
    pub fn name(&self) -> &ToolName {
        &self.0.name
    }
    pub fn generation(&self) -> u64 {
        self.0.generation
    }
}
impl PartialEq for ToolRegistrationReference {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ToolRegistrationReference {}
impl fmt::Debug for ToolRegistrationReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolRegistrationReference")
            .field("name", self.name())
            .field("generation", &self.generation())
            .finish_non_exhaustive()
    }
}
impl PartialEq for ToolRegistration {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ToolRegistration {}
impl fmt::Debug for ToolRegistration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolRegistration")
            .field("scope", self.scope())
            .field("name", self.name())
            .field("generation", &self.generation())
            .finish_non_exhaustive()
    }
}

/// Presentation data only: no executable callback or registration control.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolInfo {
    pub scope: ScopeKey,
    pub schema: ToolSchema,
    /// Only aliases currently mapped to this canonical instance and visible
    /// under the current query policy. Model bytes still contain canonical only.
    pub aliases: Vec<ToolName>,
    pub source: ToolSourceId,
    pub owner: ToolRegistrationOwner,
    pub generation: u64,
    pub display_order: i64,
    pub required_capabilities: Vec<ToolCapability>,
    /// Trusted registration declaration. "Presentation data only" still holds:
    /// neither field is an executor or an authorization decision.
    pub effect: super::ToolEffect,
    /// Registration supplies None here; the Runtime resolves the subject of an
    /// admitted call from its rewritten effective arguments.
    pub subject_path: Option<String>,
}
impl ToolInfo {
    /// Both the actual requested name and canonical name must be authorized.
    /// Selection or an alias declaration never expands an allow list.
    pub fn permits_requested(&self, requested: &ToolName, access: &ToolAccessPolicy) -> bool {
        access.inherits(&self.scope)
            && (requested == &self.schema.name || self.aliases.contains(requested))
            && access.permits(&self.schema.name, &self.required_capabilities)
            && access.permits(requested, &self.required_capabilities)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolSchemaOrder {
    Name,
    /// Trusted per-registration display order, then tool name.
    Registration,
}

/// Presentation selection never grants or revokes access. Unshown tools remain
/// callable exactly when the same access policy authorizes them. There is one
/// query interface; this replaces the former access-only schema query.
#[derive(Clone, Debug)]
pub struct ToolSchemaQuery {
    pub access: ToolAccessPolicy,
    pub selection: Option<BTreeSet<ToolName>>,
    pub order: ToolSchemaOrder,
    pub plan_version: u64,
    /// When true, registrations that declared `defer_loading` are hidden from
    /// callers that have not discovered them in this session. Defaults to false,
    /// so a query shows every authorized registration.
    pub defer_loading: bool,
}
impl ToolSchemaQuery {
    pub fn new(access: ToolAccessPolicy) -> Self {
        Self {
            access,
            selection: None,
            order: ToolSchemaOrder::Registration,
            plan_version: 0,
            defer_loading: false,
        }
    }
}

/// Frozen presentation snapshot. Versions identify the registry view and caller
/// plan; neither the bytes nor these numeric versions are execution credentials.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolSchemaSnapshot {
    view: ToolRegistryViewReference,
    view_version: u64,
    plan_version: u64,
    infos: Vec<ToolInfo>,
    projection: ToolSchemaProjection,
}
impl ToolSchemaSnapshot {
    /// Freeze the rows selected by the runtime. Reuse bytes only when their
    /// model-facing schemas exactly match the supplied rows in order.
    pub fn from_ordered_infos(
        view: ToolRegistryViewReference,
        view_version: u64,
        plan_version: u64,
        infos: Vec<ToolInfo>,
        cached: Option<&ToolSchemaProjection>,
    ) -> Self {
        let projection = match cached.filter(|cached| {
            cached.schemas().len() == infos.len()
                && cached
                    .schemas()
                    .iter()
                    .zip(&infos)
                    .all(|(schema, info)| schema == &info.schema)
        }) {
            Some(cached) => cached.clone(),
            None => {
                ToolSchemaProjection::new(infos.iter().map(|info| info.schema.clone()).collect())
            }
        };
        Self {
            view,
            view_version,
            plan_version,
            infos,
            projection,
        }
    }
    pub fn into_infos(self) -> Vec<ToolInfo> {
        self.infos
    }
    /// Pure, shared presentation data suitable for a bounded projection cache.
    pub fn projection(&self) -> &ToolSchemaProjection {
        &self.projection
    }
    /// The same opaque registry instance survives projection/refiltering.
    /// A remount has another identity even when its numeric revision repeats.
    pub fn view(&self) -> &ToolRegistryViewReference {
        &self.view
    }
    pub fn view_version(&self) -> u64 {
        self.view_version
    }
    pub fn plan_version(&self) -> u64 {
        self.plan_version
    }
    pub fn infos(&self) -> &[ToolInfo] {
        &self.infos
    }
    pub fn schemas(&self) -> &[ToolSchema] {
        self.projection.schemas()
    }
    pub fn bytes(&self) -> &[u8] {
        self.projection.bytes()
    }
}
