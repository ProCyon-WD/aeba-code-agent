//! Explicit caller binding and typed intercept resolution for native services.
use super::{Service, ServiceLookupError};
use crate::{Context, FiberId, effect::Generation};
use std::sync::{Arc, Weak};

/// A service chooses its configuration representation and deterministic merge.
/// The framework always applies base -> ancestor -> descendant -> explicit head.
pub trait InterceptedService: Service {
    /// 最终传给服务的配置类型。
    type Config;
    /// 单层拦截器提供的增量配置。
    type Intercept: Send + Sync + 'static;
    /// 将当前层叠加到已合并的配置上。
    fn merge(config: &mut Self::Config, layer: &Self::Intercept);
}

/// 发布方保存在服务对象里的不透明绑定。只允许框架在调用时读取执行视图，
/// 获取服务引用的插件不能通过这个对象取得发布方权限。
pub struct ProviderBinding<S: Service> {
    generation: Option<Weak<Generation>>,
    service: std::marker::PhantomData<fn() -> S>,
}

impl<S: Service> ProviderBinding<S> {
    /// 弱引用提供方的当前代次。调用时从匹配的发布记录恢复执行视图。
    pub fn new(owner: &crate::PluginRunContext) -> Self {
        Self {
            generation: Some(Arc::downgrade(&owner.generation)),
            service: std::marker::PhantomData,
        }
    }

    fn execution(
        &self,
        publication: &super::Publication,
    ) -> Result<Option<Context>, ServiceLookupError> {
        let Some(bound) = &self.generation else {
            return Ok(None);
        };
        let ctx = publication
            .provider_view
            .as_deref()
            .and_then(crate::context::WeakContext::upgrade)
            .ok_or(ServiceLookupError::InactiveContext)?;
        if ctx
            .access
            .as_ref()
            .is_some_and(|access| access.generation().ptr_eq(bound))
        {
            Ok(Some(ctx))
        } else {
            Err(ServiceLookupError::InactiveContext)
        }
    }
}

/// 插件提供的服务处理入口。实现此接口即可由 [ServiceRef::invoke] 调用，
/// 无需再实现 [InvocableService]。处理函数默认使用提供方的权限和资源。
/// 需要调用方视图的旧协议仍可直接实现 [InvocableService]。
pub trait ProviderService: Service + Sized {
    /// 业务请求参数。
    type Args: Send + 'static;
    /// 处理请求产生的结果。
    type Output: Send + 'static;
    /// 返回发布此服务时保存的本代绑定。
    fn provider(&self) -> &ProviderBinding<Self>;
    /// 在提供方身份下处理请求，调用来源由 [crate::CallbackContext::caller] 提供。
    fn handle(
        &self,
        ctx: crate::CallbackContext,
        args: Self::Args,
    ) -> impl std::future::Future<Output = Self::Output> + Send;
}

impl<S: InvocableService> ProviderService for S {
    type Args = S::Args;
    type Output = S::Output;
    fn provider(&self) -> &ProviderBinding<Self> {
        const {
            &ProviderBinding {
                generation: None,
                service: std::marker::PhantomData,
            }
        }
    }
    async fn handle(&self, ctx: crate::CallbackContext, args: Self::Args) -> Self::Output {
        self.invoke(ctx.caller().clone(), args).await
    }
}

/// Typed native counterpart of a callable Service's invocation protocol.
pub trait InvocableService: Service {
    /// 调用提供者时传递的参数。
    type Args: Send + 'static;
    /// 调用完成后返回的结果。
    type Output: Send + 'static;
    /// 使用发起方视图执行服务。通过 [ServiceRef::invoke] 调用时持有发布租约。
    fn invoke(
        &self,
        caller: Context,
        args: Self::Args,
    ) -> impl std::future::Future<Output = Self::Output> + Send;
}

/// An explicit typed overlay may wrap, replace or delegate the base invocation.
pub trait ServiceExtension<S: ProviderService>: Send + Sync + 'static {
    /// 包装原服务调用，可委托给原实现或直接产生响应。
    fn invoke(
        &self,
        base: &S,
        caller: Context,
        args: S::Args,
    ) -> impl std::future::Future<Output = S::Output> + Send;
}

/// 拦截配置的实际类型与服务声明不一致。
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error("intercept for {service} uses {actual}, expected {expected}")]
pub struct InterceptError {
    /// 接收拦截配置的服务。
    pub service: &'static str,
    /// 服务声明的配置类型。
    pub expected: &'static str,
    /// 读取到的配置类型。
    pub actual: &'static str,
}

/// 解析服务引用或调用配置失败。
#[derive(Debug, thiserror::Error)]
pub enum ServiceCallError {
    /// 服务不可见或引用已经失效。
    #[error(transparent)]
    Lookup(#[from] ServiceLookupError),
    /// 服务拦截层不兼容。
    #[error(transparent)]
    Intercept(#[from] InterceptError),
}

/// 绑定调用者的服务引用，每次调用重新检查代次并取得提供者租约。
pub struct ServiceRef<S: Service> {
    value: Arc<S>,
    publication: super::Publication,
    caller: Context,
    provider: Option<FiberId>,
    generation: Option<Weak<Generation>>,
}
impl<S: Service> Clone for ServiceRef<S> {
    fn clone(&self) -> Self {
        Self {
            value: self.value.clone(),
            publication: self.publication.clone(),
            caller: self.caller.clone(),
            provider: self.provider,
            generation: self.generation.clone(),
        }
    }
}
impl<S: Service> ServiceRef<S> {
    /// Replace the visible value while retaining its exact provider and caller.
    pub fn with_value(mut self, value: Arc<S>) -> Self {
        self.value = value;
        self
    }
    pub(crate) fn value_snapshot(&self) -> Arc<S> {
        self.value.clone()
    }
    pub(crate) fn for_caller(mut self, caller: Context) -> Self {
        self.generation = caller.access.as_ref().map(|access| access.generation());
        self.caller = caller;
        self
    }
    pub(crate) fn into_lease(self) -> Result<super::ServiceLease<S>, ServiceLookupError> {
        self.check()?;
        Ok(super::ServiceLease::snapshot(
            self.value,
            self.publication.pin()?,
            self.provider,
        ))
    }
    pub(crate) fn new(
        publication: super::Publication,
        caller: Context,
        generation: Option<Weak<Generation>>,
    ) -> Result<Self, ServiceLookupError> {
        Ok(Self {
            value: publication.value::<S>()?,
            provider: publication.owner,
            publication,
            caller,
            generation,
        })
    }
    /// View used to read this service, including its initiating operation.
    pub fn caller(&self) -> &Context {
        &self.caller
    }
    /// Publishing fiber, if the publication belongs to a plugin.
    pub fn provider(&self) -> Option<FiberId> {
        self.provider
    }
    /// Track nested service objects through a caller while retaining the exact
    /// publication's invocation guard. The definition site is explicit metadata.
    pub fn trace(&self, definition: Context) -> super::Traceable<S> {
        super::Traceable::service(
            self.value.clone(),
            self.publication.clone(),
            self.caller.clone(),
            definition,
            self.generation.clone(),
        )
    }
    /// 为当前引用包装一个类型化的扩展层。
    #[must_use]
    pub fn extend<E: Send + Sync + 'static>(&self, extension: E) -> ExtendedServiceRef<S, E> {
        ExtendedServiceRef {
            base: self.clone(),
            extension: Arc::new(extension),
        }
    }
    fn check(&self) -> Result<(), ServiceLookupError> {
        if self.generation.as_ref().is_some_and(|generation| {
            generation
                .upgrade()
                .is_none_or(|generation| generation.is_closed())
        }) {
            return Err(ServiceLookupError::InactiveContext);
        }
        Ok(())
    }
    /// Supply the exact caller explicitly to a service method/closure.
    pub fn call<R>(
        &self,
        callback: impl FnOnce(&S, &Context) -> R,
    ) -> Result<R, ServiceLookupError> {
        self.check()?;
        let guard = self.publication.pin()?;
        Ok(guard.invoke(|| callback(&self.value, &self.caller)))
    }
    /// Run a callback with a provider lease and the caller's view. Providers
    /// can pair it with their own [crate::PluginRunContext::callback_context].
    /// The caller's plugin permissions are distinct from the provider's.
    pub async fn call_async<F, Fut, R>(&self, callback: F) -> Result<R, ServiceLookupError>
    where
        F: FnOnce(super::ServiceLease<S>, Context) -> Fut,
        Fut: std::future::Future<Output = R>,
    {
        self.check()?;
        let guard = self.publication.pin()?;
        let lease = super::ServiceLease::snapshot(self.value.clone(), guard.clone(), self.provider);
        Ok(guard
            .invoke_async(async { callback(lease, self.caller.clone()).await })
            .await)
    }
}
impl<S: ProviderService> ServiceRef<S> {
    /// 持有发布租约直至调用完成。提供方绑定已失效或属于另一代时，在进入处理函数前返回 InactiveContext。
    pub async fn invoke(&self, args: S::Args) -> Result<S::Output, ServiceLookupError> {
        self.check()?;
        let guard = self.publication.pin()?;
        guard
            .invoke_async(async {
                let execution = self
                    .value
                    .provider()
                    .execution(&self.publication)?
                    .unwrap_or_else(|| self.caller.clone());
                let ctx = crate::CallbackContext::new(execution, &self.caller);
                Ok(self.value.handle(ctx, args).await)
            })
            .await
    }
}

/// 保留原始服务引用及附加行为的组合视图。
pub struct ExtendedServiceRef<S: Service, E> {
    base: ServiceRef<S>,
    extension: Arc<E>,
}
impl<S: Service, E> Clone for ExtendedServiceRef<S, E> {
    fn clone(&self) -> Self {
        Self {
            base: self.base.clone(),
            extension: self.extension.clone(),
        }
    }
}
impl<S: Service, E> ExtendedServiceRef<S, E> {
    /// 读取被包装的基础服务引用。
    pub fn base(&self) -> &ServiceRef<S> {
        &self.base
    }
    /// 读取当前扩展对象。
    pub fn extension(&self) -> &E {
        &self.extension
    }
    /// 在租约内把基础服务、扩展和调用者交给回调。
    pub fn call<R>(
        &self,
        callback: impl FnOnce(&S, &E, &Context) -> R,
    ) -> Result<R, ServiceLookupError> {
        self.base
            .call(|value, caller| callback(value, &self.extension, caller))
    }
}
impl<S: ProviderService, E: ServiceExtension<S>> ExtendedServiceRef<S, E> {
    /// 委托给扩展层处理本次调用。
    pub async fn invoke(&self, args: S::Args) -> Result<S::Output, ServiceLookupError> {
        self.base.check()?;
        let guard = self.base.publication.pin()?;
        guard
            .invoke_async(async {
                self.base
                    .value
                    .provider()
                    .execution(&self.base.publication)?;
                Ok(self
                    .extension
                    .invoke(&self.base.value, self.base.caller.clone(), args)
                    .await)
            })
            .await
    }
}
impl<S: InterceptedService> ServiceRef<S> {
    /// 合并基础值、继承的拦截层和本次显式配置。
    pub fn resolve_config(
        &self,
        base: S::Config,
        head: impl IntoIterator<Item = S::Intercept>,
    ) -> Result<S::Config, ServiceCallError> {
        self.check()?;
        Ok(self.caller.resolve_intercept::<S>(base, head)?)
    }
}

impl Context {
    /// Read a declared dependency, or the visible directory for a root host.
    /// Use call/call_async on the returned reference to protect provider resources.
    pub fn get<S: Service>(&self) -> Result<ServiceRef<S>, ServiceLookupError> {
        super::control::get::<S>(self)
    }
    /// 沿视图链从父到子合并服务拦截配置。
    pub fn resolve_intercept<S: InterceptedService>(
        &self,
        mut base: S::Config,
        head: impl IntoIterator<Item = S::Intercept>,
    ) -> Result<S::Config, InterceptError> {
        for layer in self.service_view.checked_intercepts::<S, S::Intercept>()? {
            S::merge(&mut base, &layer);
        }
        for layer in head {
            S::merge(&mut base, &layer);
        }
        Ok(base)
    }
}
