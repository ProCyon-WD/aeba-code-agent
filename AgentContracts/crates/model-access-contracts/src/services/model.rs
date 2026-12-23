//! 不携带 Provider 实现类型的公共模型服务槽。
use cordis_rs::Service;
use core_contracts::{
    CallContext, ErrorCategory, KernelModelProvider, KernelModelRequest, ModelAdapter,
    ModelAdapterIdentity, ModelChunkStream, ModelFailure, ModelReply, TextProviderIdentity,
};
use std::{future::Future, pin::Pin, sync::Arc};

mod contributor;
mod runtime;
pub use contributor::{
    CatalogContribution, CatalogContributor, CatalogContributorService, CatalogRefreshOutcome,
    CatalogRefreshPhase, CatalogRefreshRequest, CatalogRefreshTrigger, ContributionModel,
    ModelCatalogRefreshFinished, ModelCatalogUpdated, RefreshDisposition,
};
pub use runtime::{
    AdapterHandle, AdapterLease, AdapterRegistration, BoundModelRoute, BoundRouteBackend,
    LlmRuntime, ModelRuntimeBackend, ScopedAdapterHandle, ScopedAdapterLease,
};

/// 目录和执行共用同一运行时服务，兼容既有宿主的服务引用。
pub type ModelCatalogService = LlmRuntime;

pub type ModelFuture<'a> =
    Pin<Box<dyn Future<Output = Result<ModelReply, ModelFailure>> + Send + 'a>>;

pub trait ModelBackend: Send + Sync + 'static {
    fn is_active(&self) -> bool;
    fn bind_model(&self) -> Result<BoundModelRoute, ErrorCategory> {
        Err(ErrorCategory::Unavailable)
    }
    fn preflight(
        &self,
        request: &KernelModelRequest<'_>,
        context: &CallContext,
    ) -> Result<(), ErrorCategory>;
    fn text_provider_identity(&self) -> Option<TextProviderIdentity>;
    fn approval_provider_identity(&self) -> Option<TextProviderIdentity>;
    fn pins_dispatch_configuration(&self) -> bool;
    fn stream<'a>(
        &'a self,
        request: KernelModelRequest<'a>,
        context: CallContext,
    ) -> ModelChunkStream<'a>;
    fn complete<'a>(
        &'a self,
        request: KernelModelRequest<'a>,
        context: CallContext,
    ) -> ModelFuture<'a>;
}

#[derive(Clone)]
pub struct ModelProviderService(Arc<dyn ModelBackend>);

impl ModelProviderService {
    pub fn new(backend: impl ModelBackend) -> Self {
        Self(Arc::new(backend))
    }

    pub fn is_active(&self) -> bool {
        self.0.is_active()
    }

    /// Prepare against this exact bound route rather than resolving the model again.
    pub fn bind_model(&self) -> Result<BoundModelRoute, ErrorCategory> {
        self.0.bind_model()
    }
}

impl ModelAdapter for ModelProviderService {
    fn identity(&self) -> ModelAdapterIdentity {
        ModelAdapterIdentity {
            text: self.0.text_provider_identity(),
            approval: self.0.approval_provider_identity(),
            pins_dispatch_configuration: self.0.pins_dispatch_configuration(),
        }
    }

    fn is_active(&self) -> bool {
        self.0.is_active()
    }

    fn preflight(
        &self,
        request: &KernelModelRequest<'_>,
        context: &CallContext,
    ) -> Result<(), ErrorCategory> {
        self.0.preflight(request, context)
    }

    fn stream<'a>(
        &'a self,
        request: KernelModelRequest<'a>,
        context: CallContext,
    ) -> ModelChunkStream<'a> {
        self.0.stream(request, context)
    }
}
impl Service for ModelProviderService {
    const NAME: &'static str = "codeagent.model.provider";
}
impl KernelModelProvider for ModelProviderService {
    fn preflight(
        &self,
        request: &KernelModelRequest<'_>,
        context: &CallContext,
    ) -> Result<(), ErrorCategory> {
        self.0.preflight(request, context)
    }
    fn text_provider_identity(&self) -> Option<TextProviderIdentity> {
        self.0.text_provider_identity()
    }
    fn approval_provider_identity(&self) -> Option<TextProviderIdentity> {
        self.0.approval_provider_identity()
    }
    fn pins_dispatch_configuration(&self) -> bool {
        self.0.pins_dispatch_configuration()
    }
    async fn complete(
        &self,
        request: KernelModelRequest<'_>,
        context: CallContext,
    ) -> Result<ModelReply, ModelFailure> {
        self.0.complete(request, context).await
    }
}
