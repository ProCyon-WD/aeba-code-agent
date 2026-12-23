//! In-process facts about committed catalog revisions. The route scope is
//! supplied by core-contracts so this leaf crate has no routing dependency.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum CatalogRefreshTrigger {
    ServiceStartup,
    ListModels,
    IdleTimer,
    ForceRefresh,
    LoginCompleted,
    BuildCandidates,
    LocalRejection,
    MissingAutoTier,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum CatalogRefreshPhase {
    CatalogReady,
    AuxiliaryReady,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum CatalogRefreshOutcome {
    Success,
    Failed,
}

/// Emit after route publication, only for a changed digest. The revision
/// increases monotonically for each provider and scope.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelCatalogUpdated<S> {
    pub provider_id: String,
    pub scope: Option<S>,
    pub revision: u64,
    pub content_sha256: String,
}

/// Completion is independent of content changes. Echo the host's unique
/// per-contributor request ID, including for failures and auxiliary work.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelCatalogRefreshFinished<S> {
    pub provider_id: String,
    pub scope: Option<S>,
    pub refresh_id: String,
    pub trigger: CatalogRefreshTrigger,
    pub phase: CatalogRefreshPhase,
    pub outcome: CatalogRefreshOutcome,
    pub revision: u64,
}
