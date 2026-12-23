use cordis_rs::Service;
use core_contracts::ModelRouteScope;
use std::{collections::BTreeMap, sync::Arc};

pub use core_contracts::{
    CatalogRefreshOutcome, CatalogRefreshPhase, CatalogRefreshTrigger, ModelCatalogRefreshFinished,
    ModelCatalogUpdated,
};

/// The host allocates a distinct ID before calling each contributor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogRefreshRequest {
    pub refresh_id: String,
    pub scope: Option<ModelRouteScope>,
    pub trigger: CatalogRefreshTrigger,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefreshDisposition {
    /// The current snapshot can be consumed immediately.
    Completed,
    /// A CatalogReady completion will follow. If auxiliary is set, also
    /// complete AuxiliaryReady after a successful catalog phase.
    Pending { auxiliary: bool },
    /// The source could not schedule or complete the request.
    Failed,
}

/// Metadata contributed by a registered provider to a catalog response.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogContribution {
    pub provider_id: String,
    pub top_level: BTreeMap<String, serde_json::Value>,
    pub models: BTreeMap<String, ContributionModel>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContributionModel {
    pub max_context_tokens: Option<f64>,
    pub max_input_tokens: Option<f64>,
    pub fields: BTreeMap<String, serde_json::Value>,
}

/// Reads a local catalog snapshot for the authorized query scope.
pub trait CatalogContributor: Send + Sync + 'static {
    fn contribute(&self, scope: Option<&ModelRouteScope>) -> CatalogContribution;

    /// Active scopes for periodic refresh. None denotes the deployment.
    fn refresh_scopes(&self) -> Vec<Option<ModelRouteScope>> {
        Vec::new()
    }

    /// Schedule network work outside this call. Ordinary reads are cold-only.
    /// Legacy sources are never polled unless they opt into refresh_scopes.
    fn refresh(&self, request: CatalogRefreshRequest) -> RefreshDisposition {
        self.refresh_if_cold(
            request.scope.as_ref(),
            request.trigger == CatalogRefreshTrigger::ForceRefresh,
        );
        RefreshDisposition::Completed
    }

    /// Refreshes a local snapshot without making network calls.
    fn refresh_if_cold(&self, _scope: Option<&ModelRouteScope>, _force: bool) {}
}

/// A host publishes one ordered collection through the service slot.
pub struct CatalogContributorService(pub Vec<Arc<dyn CatalogContributor>>);

impl Service for CatalogContributorService {
    const NAME: &'static str = "codeagent.model.catalog.contributor";
}
