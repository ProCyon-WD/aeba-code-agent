//! 公共模型目录服务及适配器注册与绑定路由端口。
use super::ModelProviderService;
use crate::{ModelSelectionCatalog, ModelSelectionCommit, ModelSelectionError};
use cordis_rs::Service;
use core_contracts::{
    CallContext, ErrorCategory, KernelModelRequest, ModelAdapter, ModelCapabilities,
    ModelChunkStream, ModelProviderInfo, ModelRef, ModelRole, ModelRouteScope,
    TextProviderIdentity,
};
use std::{any::Any, collections::BTreeMap, num::NonZeroU32, sync::Arc};

pub type AdapterRegistration = (ModelProviderInfo, BTreeMap<String, Arc<dyn ModelAdapter>>);

/// 由模型插件提供的目录、注册与路由端口。
pub trait ModelRuntimeBackend: ModelSelectionCatalog + 'static {
    fn default_model(&self) -> &ModelRef;
    fn effective_default(&self) -> Option<ModelRef>;
    fn providers(&self) -> Vec<ModelProviderInfo>;
    fn providers_for(&self, scope: &ModelRouteScope) -> Vec<ModelProviderInfo>;
    fn resolve(&self, model: &ModelRef) -> Option<ModelProviderService>;
    fn resolve_for(
        &self,
        scope: &ModelRouteScope,
        model: &ModelRef,
    ) -> Option<ModelProviderService>;
    fn default_for(&self, scope: &ModelRouteScope) -> Option<ModelRef>;
    fn resolve_unique_approval_identity(
        &self,
        identity: &TextProviderIdentity,
    ) -> Option<ModelProviderService>;
    fn resolve_unique_approval_identity_for(
        &self,
        scope: &ModelRouteScope,
        identity: &TextProviderIdentity,
    ) -> Option<ModelProviderService>;
    fn bind_model(&self, model: &ModelRef) -> Result<BoundModelRoute, ErrorCategory>;
    fn bind_model_for(
        &self,
        scope: &ModelRouteScope,
        model: &ModelRef,
    ) -> Result<BoundModelRoute, ErrorCategory>;
    fn model_capabilities_for(
        &self,
        scope: Option<&ModelRouteScope>,
        model: &ModelRef,
    ) -> Option<ModelCapabilities>;
    fn register_adapter(
        &self,
        provider: ModelProviderInfo,
        adapters: BTreeMap<String, Arc<dyn ModelAdapter>>,
    ) -> Result<AdapterHandle, ErrorCategory>;
    fn register_adapters(
        &self,
        registrations: Vec<AdapterRegistration>,
        unlisted_provider_ids: &[String],
    ) -> Result<Vec<AdapterHandle>, ErrorCategory>;
    fn replace_registered_adapters(
        &self,
        handles: &mut Vec<AdapterHandle>,
        registrations: Vec<AdapterRegistration>,
        unlisted_provider_ids: &[String],
    ) -> Result<(), ErrorCategory>;
    fn replace_registered_adapters_with_default(
        &self,
        handles: &mut Vec<AdapterHandle>,
        registrations: Vec<AdapterRegistration>,
        unlisted_provider_ids: &[String],
        default: Option<ModelRef>,
    ) -> Result<(), ErrorCategory>;
    fn register_scoped_adapters(
        &self,
        scope: &ModelRouteScope,
        registrations: Vec<AdapterRegistration>,
        shadowed_provider_ids: Vec<String>,
    ) -> Result<ScopedAdapterHandle, ErrorCategory>;
    fn register_scoped_adapters_with_visibility(
        &self,
        scope: &ModelRouteScope,
        registrations: Vec<AdapterRegistration>,
        shadowed_provider_ids: Vec<String>,
        unlisted_provider_ids: &[String],
    ) -> Result<ScopedAdapterHandle, ErrorCategory>;
    /// 在同一模型和审批身份仍有效时同步执行回调。回调至多执行一次，且不得重入目录。
    fn with_pinned_model(
        &self,
        scope: Option<&ModelRouteScope>,
        model: &ModelRef,
        identity: &TextProviderIdentity,
        commit: &mut dyn FnMut(),
    );
}

/// Cordis 发布的公共模型目录服务。
pub struct LlmRuntime(Arc<dyn ModelRuntimeBackend>);

impl LlmRuntime {
    pub fn new(backend: Arc<dyn ModelRuntimeBackend>) -> Self {
        Self(backend)
    }

    pub fn default_model(&self) -> &ModelRef {
        self.0.default_model()
    }

    pub fn effective_default(&self) -> Option<ModelRef> {
        self.0.effective_default()
    }

    pub fn providers(&self) -> Vec<ModelProviderInfo> {
        self.0.providers()
    }

    pub fn providers_for(&self, scope: &ModelRouteScope) -> Vec<ModelProviderInfo> {
        self.0.providers_for(scope)
    }

    pub fn resolve(&self, model: &ModelRef) -> Option<ModelProviderService> {
        self.0.resolve(model)
    }

    pub fn resolve_for(
        &self,
        scope: &ModelRouteScope,
        model: &ModelRef,
    ) -> Option<ModelProviderService> {
        self.0.resolve_for(scope, model)
    }

    pub fn default_for(&self, scope: &ModelRouteScope) -> Option<ModelRef> {
        self.0.default_for(scope)
    }

    pub fn resolve_unique_approval_identity(
        &self,
        identity: &TextProviderIdentity,
    ) -> Option<ModelProviderService> {
        self.0.resolve_unique_approval_identity(identity)
    }

    pub fn resolve_unique_approval_identity_for(
        &self,
        scope: &ModelRouteScope,
        identity: &TextProviderIdentity,
    ) -> Option<ModelProviderService> {
        self.0.resolve_unique_approval_identity_for(scope, identity)
    }

    pub fn bind_model(&self, model: &ModelRef) -> Result<BoundModelRoute, ErrorCategory> {
        self.0.bind_model(model)
    }

    pub fn bind_model_for(
        &self,
        scope: &ModelRouteScope,
        model: &ModelRef,
    ) -> Result<BoundModelRoute, ErrorCategory> {
        self.0.bind_model_for(scope, model)
    }

    pub fn model_capabilities_for(
        &self,
        scope: Option<&ModelRouteScope>,
        model: &ModelRef,
    ) -> Option<ModelCapabilities> {
        self.0.model_capabilities_for(scope, model)
    }

    pub fn register_adapter(
        &self,
        provider: ModelProviderInfo,
        adapters: BTreeMap<String, Arc<dyn ModelAdapter>>,
    ) -> Result<AdapterHandle, ErrorCategory> {
        self.0.register_adapter(provider, adapters)
    }

    pub fn register_adapters(
        &self,
        registrations: Vec<AdapterRegistration>,
        unlisted_provider_ids: &[String],
    ) -> Result<Vec<AdapterHandle>, ErrorCategory> {
        self.0
            .register_adapters(registrations, unlisted_provider_ids)
    }

    pub fn replace_registered_adapters(
        &self,
        handles: &mut Vec<AdapterHandle>,
        registrations: Vec<AdapterRegistration>,
        unlisted_provider_ids: &[String],
    ) -> Result<(), ErrorCategory> {
        self.0
            .replace_registered_adapters(handles, registrations, unlisted_provider_ids)
    }

    pub fn replace_registered_adapters_with_default(
        &self,
        handles: &mut Vec<AdapterHandle>,
        registrations: Vec<AdapterRegistration>,
        unlisted_provider_ids: &[String],
        default: Option<ModelRef>,
    ) -> Result<(), ErrorCategory> {
        self.0.replace_registered_adapters_with_default(
            handles,
            registrations,
            unlisted_provider_ids,
            default,
        )
    }

    pub fn register_scoped_adapters(
        &self,
        scope: &ModelRouteScope,
        registrations: Vec<AdapterRegistration>,
        shadowed_provider_ids: Vec<String>,
    ) -> Result<ScopedAdapterHandle, ErrorCategory> {
        self.0
            .register_scoped_adapters(scope, registrations, shadowed_provider_ids)
    }

    pub fn register_scoped_adapters_with_visibility(
        &self,
        scope: &ModelRouteScope,
        registrations: Vec<AdapterRegistration>,
        shadowed_provider_ids: Vec<String>,
        unlisted_provider_ids: &[String],
    ) -> Result<ScopedAdapterHandle, ErrorCategory> {
        self.0.register_scoped_adapters_with_visibility(
            scope,
            registrations,
            shadowed_provider_ids,
            unlisted_provider_ids,
        )
    }

    pub fn with_pinned_model<R>(
        &self,
        scope: Option<&ModelRouteScope>,
        model: &ModelRef,
        identity: &TextProviderIdentity,
        commit: impl FnOnce() -> R,
    ) -> Option<R> {
        let mut commit = Some(commit);
        let mut result = None;
        self.0.with_pinned_model(scope, model, identity, &mut || {
            if let Some(commit) = commit.take() {
                result = Some(commit());
            }
        });
        result
    }
}

impl Service for LlmRuntime {
    const NAME: &'static str = "codeagent.model.catalog";
}

impl ModelSelectionCatalog for LlmRuntime {
    fn deployment_default(&self) -> &ModelRef {
        self.0.deployment_default()
    }

    fn deployment_default_snapshot(&self) -> Option<ModelRef> {
        self.0.deployment_default_snapshot()
    }

    fn is_available(&self, model: &ModelRef) -> bool {
        self.0.is_available(model)
    }

    fn deployment_default_for(&self, scope: &ModelRouteScope) -> Option<ModelRef> {
        self.0.deployment_default_for(scope)
    }

    fn is_available_for(&self, scope: &ModelRouteScope, model: &ModelRef) -> bool {
        self.0.is_available_for(scope, model)
    }

    fn role_model(
        &self,
        scope: Option<&ModelRouteScope>,
        preferred_provider: Option<&str>,
        role: core_contracts::ModelRole,
    ) -> Option<ModelRef> {
        self.0.role_model(scope, preferred_provider, role)
    }

    fn commit_if_available(
        &self,
        model: &ModelRef,
        commit: ModelSelectionCommit<'_>,
    ) -> Result<(), ModelSelectionError> {
        self.0.commit_if_available(model, commit)
    }

    fn commit_if_available_for(
        &self,
        scope: &ModelRouteScope,
        model: &ModelRef,
        commit: ModelSelectionCommit<'_>,
    ) -> Result<(), ModelSelectionError> {
        self.0.commit_if_available_for(scope, model, commit)
    }
}

pub trait AdapterLease: Any + Send + Sync + 'static {
    fn provider_id(&self) -> &str;
    fn update_catalog(
        &self,
        provider: ModelProviderInfo,
        adapters: BTreeMap<String, Arc<dyn ModelAdapter>>,
    ) -> Result<(), ErrorCategory>;
    fn replace(
        &mut self,
        provider: ModelProviderInfo,
        adapters: BTreeMap<String, Arc<dyn ModelAdapter>>,
    ) -> Result<(), ErrorCategory>;
}

/// 部署级注册句柄。生命周期由模型插件持有的实现控制。
pub struct AdapterHandle(Box<dyn AdapterLease>);

impl AdapterHandle {
    pub fn new(backend: impl AdapterLease) -> Self {
        Self(Box::new(backend))
    }

    /// 供注册器验证句柄是否由其实现签发。
    pub fn backend_as<T: AdapterLease>(&self) -> Option<&T> {
        (self.0.as_ref() as &dyn Any).downcast_ref()
    }

    pub fn provider_id(&self) -> &str {
        self.0.provider_id()
    }

    pub fn update_catalog(
        &self,
        provider: ModelProviderInfo,
        adapters: BTreeMap<String, Arc<dyn ModelAdapter>>,
    ) -> Result<(), ErrorCategory> {
        self.0.update_catalog(provider, adapters)
    }

    pub fn replace(
        &mut self,
        provider: ModelProviderInfo,
        adapters: BTreeMap<String, Arc<dyn ModelAdapter>>,
    ) -> Result<(), ErrorCategory> {
        self.0.replace(provider, adapters)
    }
}

pub trait ScopedAdapterLease: Send + Sync + 'static {
    fn update_catalog(
        &self,
        provider: ModelProviderInfo,
        adapters: BTreeMap<String, Arc<dyn ModelAdapter>>,
    ) -> Result<(), ErrorCategory>;
    fn replace(
        &self,
        registrations: Vec<AdapterRegistration>,
        shadowed_provider_ids: Vec<String>,
    ) -> Result<(), ErrorCategory>;
    fn replace_with_visibility(
        &self,
        registrations: Vec<AdapterRegistration>,
        shadowed_provider_ids: Vec<String>,
        unlisted_provider_ids: &[String],
    ) -> Result<(), ErrorCategory>;
}

/// 作用域注册句柄。生命周期由模型插件持有的实现控制。
pub struct ScopedAdapterHandle(Box<dyn ScopedAdapterLease>);

impl ScopedAdapterHandle {
    pub fn new(backend: impl ScopedAdapterLease) -> Self {
        Self(Box::new(backend))
    }

    pub fn update_catalog(
        &self,
        provider: ModelProviderInfo,
        adapters: BTreeMap<String, Arc<dyn ModelAdapter>>,
    ) -> Result<(), ErrorCategory> {
        self.0.update_catalog(provider, adapters)
    }

    pub fn replace(
        &self,
        registrations: Vec<AdapterRegistration>,
        shadowed_provider_ids: Vec<String>,
    ) -> Result<(), ErrorCategory> {
        self.0.replace(registrations, shadowed_provider_ids)
    }

    pub fn replace_with_visibility(
        &self,
        registrations: Vec<AdapterRegistration>,
        shadowed_provider_ids: Vec<String>,
        unlisted_provider_ids: &[String],
    ) -> Result<(), ErrorCategory> {
        self.0
            .replace_with_visibility(registrations, shadowed_provider_ids, unlisted_provider_ids)
    }
}

pub trait BoundRouteBackend: Send + Sync + 'static {
    fn model_ref(&self) -> &ModelRef;
    fn model_capabilities(&self) -> &ModelCapabilities;
    fn retry_max_attempts(&self) -> NonZeroU32;
    fn publication_revision(&self) -> Option<[u8; 32]>;
    fn protocol_profile(&self) -> Option<&str>;
    fn supports_stop_sequences(&self) -> bool {
        false
    }
    fn dispatch_structured(
        &mut self,
        _call: crate::inference::AdapterCall,
        _context: CallContext,
        _remaining_tokens: u64,
    ) -> Result<crate::inference::ChunkStream, ErrorCategory> {
        Err(ErrorCategory::Validation)
    }
    fn dispatch_chunks<'a>(
        &'a mut self,
        request: KernelModelRequest<'a>,
        context: CallContext,
    ) -> Result<ModelChunkStream<'a>, ErrorCategory>;
}

/// 已绑定模型路由。生命周期由模型插件持有的实现控制。
pub struct BoundModelRoute(Box<dyn BoundRouteBackend>);

impl BoundModelRoute {
    pub fn new(backend: impl BoundRouteBackend) -> Self {
        Self(Box::new(backend))
    }

    pub fn model_ref(&self) -> &ModelRef {
        self.0.model_ref()
    }

    pub fn model_capabilities(&self) -> &ModelCapabilities {
        self.0.model_capabilities()
    }

    pub fn retry_max_attempts(&self) -> NonZeroU32 {
        self.0.retry_max_attempts()
    }

    pub fn publication_revision(&self) -> Option<[u8; 32]> {
        self.0.publication_revision()
    }

    pub fn protocol_profile(&self) -> Option<&str> {
        self.0.protocol_profile()
    }

    pub fn supports_stop_sequences(&self) -> bool {
        self.0.supports_stop_sequences()
    }

    pub fn dispatch_structured(
        &mut self,
        call: crate::inference::AdapterCall,
        context: CallContext,
        remaining_tokens: u64,
    ) -> Result<crate::inference::ChunkStream, ErrorCategory> {
        self.0.dispatch_structured(call, context, remaining_tokens)
    }

    pub fn dispatch_chunks<'a>(
        &'a mut self,
        request: KernelModelRequest<'a>,
        context: CallContext,
    ) -> Result<ModelChunkStream<'a>, ErrorCategory> {
        self.0.dispatch_chunks(request, context)
    }
}
