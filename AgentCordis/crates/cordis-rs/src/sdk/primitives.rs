//! Common authoring names operate on the existing Context and Plugin types.
use super::{AcquireError, FunctionPlugin};
use crate::{
    Context, FiberHandle, InjectSpec, MountError, Plugin, PluginRunContext, PreparationError,
    PreparedPlugin, ResourceGroup, Service,
};
use std::{error::Error, future::Future, sync::Arc};

/// 通过插件快捷入口安装插件时的错误。
#[derive(Debug, thiserror::Error)]
pub enum PluginError<E: Error + Send + Sync + 'static> {
    /// 配置准备失败。
    #[error(transparent)]
    Preparation(#[from] PreparationError<E>),
    /// 父插件不能接管新实例。
    #[error(transparent)]
    Mount(#[from] MountError),
    /// 运行时未能完成生命周期操作。
    #[error(transparent)]
    Lifecycle(#[from] crate::LifecycleError),
}

enum PluginOwner {
    Root(Context),
    Child(PluginRunContext),
}
fn install<P: Plugin>(
    owner: PluginOwner,
    plugin: P,
    config: P::Config,
) -> impl Future<Output = Result<FiberHandle, PluginError<P::PrepareError>>> + Send + 'static + use<P>
{
    let prepared = PreparedPlugin::prepare(plugin, config).map(|mut prepared| {
        prepared.payload.live_events = true;
        prepared
    });
    let executor = match &owner {
        PluginOwner::Root(ctx) => ctx.inner().microtasks.clone(),
        PluginOwner::Child(ctx) => ctx.context().inner().microtasks.clone(),
    };
    let call = crate::execution::start(&executor, async move {
        let fiber = match owner {
            PluginOwner::Root(ctx) => ctx.spawn(prepared?).await?,
            PluginOwner::Child(ctx) => ctx.mount(prepared?).await?,
        };
        fiber.ready().await?;
        Ok(fiber)
    });
    async move {
        call.await
            .map_err(|_| crate::LifecycleError::DriverStopped)?
    }
}

impl Context {
    /// Root/host installation. PluginRunContext::plugin instead owns a child.
    pub fn plugin<P: Plugin>(
        &self,
        plugin: P,
        config: P::Config,
    ) -> impl Future<Output = Result<FiberHandle, PluginError<P::PrepareError>>> + Send + 'static + use<P>
    {
        install(PluginOwner::Root(self.clone()), plugin, config)
    }

    /// 为满足依赖条件时运行的逻辑建立插件。
    pub fn inject<F, Fut, E>(
        &self,
        name: impl Into<Arc<str>>,
        spec: InjectSpec,
        callback: F,
    ) -> futures_util::future::BoxFuture<
        'static,
        Result<FiberHandle, PluginError<crate::CallbackError>>,
    >
    where
        F: Fn(PluginRunContext) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), E>> + Send + 'static,
        E: Error + Send + Sync + 'static,
    {
        let plugin = FunctionPlugin::new(name, move |ctx, _: Arc<()>| callback(ctx)).inject(spec);
        Box::pin(self.plugin(plugin, ()))
    }

    /// 为指定服务派生独立的可见范围。
    ///
    /// # Panics
    /// 内部创建的隔离范围不属于当前运行时时会触发 panic。
    pub fn isolate<S: Service>(&self) -> Self {
        self.with_realm::<S>(self.new_realm::<S>())
            .expect("new realm belongs to this context")
    }
    /// 在派生视图中添加服务配置拦截层。
    pub fn intercept<S: crate::InterceptedService>(&self, config: S::Intercept) -> Self {
        self.with_intercept::<S>(config)
    }
}

impl PluginRunContext {
    /// 挂载由当前插件负责卸载的子插件。
    pub fn plugin<P: Plugin>(
        &self,
        plugin: P,
        config: P::Config,
    ) -> impl Future<Output = Result<FiberHandle, PluginError<P::PrepareError>>> + Send + 'static + use<P>
    {
        install(PluginOwner::Child(self.clone()), plugin, config)
    }

    /// 按依赖可用性管理子插件的运行。
    pub fn inject<F, Fut, E>(
        &self,
        name: impl Into<Arc<str>>,
        spec: InjectSpec,
        callback: F,
    ) -> futures_util::future::BoxFuture<
        'static,
        Result<FiberHandle, PluginError<crate::CallbackError>>,
    >
    where
        F: Fn(PluginRunContext) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), E>> + Send + 'static,
        E: Error + Send + Sync + 'static,
    {
        let plugin = FunctionPlugin::new(name, move |ctx, _: Arc<()>| callback(ctx)).inject(spec);
        Box::pin(self.plugin(plugin, ()))
    }

    /// 为服务派生隔离的运行视图。
    ///
    /// # Panics
    /// 内部创建的隔离范围不属于当前运行时时会触发 panic。
    pub fn isolate<S: Service>(&self) -> Self {
        self.with_realm::<S>(self.new_realm::<S>())
            .expect("new realm belongs to this context")
    }
    /// 为当前运行视图增加服务配置拦截层。
    pub fn intercept<S: crate::InterceptedService>(&self, config: S::Intercept) -> Self {
        self.with_intercept::<S>(config)
    }

    /// Execute setup immediately; collect only returned or yielded disposers.
    pub fn effect<F, D, E>(&self, setup: F) -> Result<ResourceGroup, AcquireError<E>>
    where
        F: FnOnce(PluginRunContext) -> Result<D, E>,
        D: super::IntoEffect,
        E: Error + Send + Sync + 'static,
    {
        self.effect_named("anonymous", setup)
    }

    /// 登记具名的同步副作用和清理逻辑。
    pub fn effect_named<F, D, E>(
        &self,
        label: impl Into<Arc<str>>,
        setup: F,
    ) -> Result<ResourceGroup, AcquireError<E>>
    where
        F: FnOnce(PluginRunContext) -> Result<D, E>,
        D: super::IntoEffect,
        E: Error + Send + Sync + 'static,
    {
        let mut group = self.effect_scope().effect_group(label)?;
        let runner = super::effect_body::Runner::prepare(&group)?;
        let body = match crate::panic_boundary::run(|| setup(self.clone())) {
            Ok(Ok(body)) => body,
            result => {
                drop(runner);
                group.request_close();
                return Err(match result {
                    Ok(Err(error)) => AcquireError::Setup(error),
                    _ => AcquireError::Panicked,
                });
            }
        };
        let queue = &self.context().inner().microtasks;
        let call = runner.start(&mut group, queue, std::future::ready(Ok::<_, E>(body)));
        // Synchronous iterators are consumed in the first inline poll.
        // Async streams keep their completion on the returned group's ready().
        use futures_util::FutureExt;
        drop(call);
        match group.ready().now_or_never() {
            Some(Err(error)) => Err(AcquireError::Body(error)),
            _ => Ok(group),
        }
    }

    /// Starts on call; dropping this wait never cancels setup or its cleanup.
    pub fn effect_async<F, Fut, D, E>(
        &self,
        setup: F,
    ) -> futures_util::future::BoxFuture<'static, Result<ResourceGroup, AcquireError<E>>>
    where
        F: FnOnce(PluginRunContext) -> Fut + Send + 'static,
        Fut: Future<Output = Result<D, E>> + Send + 'static,
        D: super::IntoEffect,
        E: Error + Send + Sync + 'static,
    {
        self.effect_async_named("anonymous", setup)
    }

    /// 登记具名的异步副作用和清理逻辑。
    pub fn effect_async_named<F, Fut, D, E>(
        &self,
        label: impl Into<Arc<str>>,
        setup: F,
    ) -> futures_util::future::BoxFuture<'static, Result<ResourceGroup, AcquireError<E>>>
    where
        F: FnOnce(PluginRunContext) -> Fut + Send + 'static,
        Fut: Future<Output = Result<D, E>> + Send + 'static,
        D: super::IntoEffect,
        E: Error + Send + Sync + 'static,
    {
        let ctx = self.clone();
        let initialize = (|| {
            let mut group = self.effect_scope().effect_group(label)?;
            let runner = super::effect_body::Runner::prepare(&group)?;
            let queue = &self.context().inner().microtasks;
            let call = runner.start(&mut group, queue, async move { setup(ctx).await });
            Ok::<_, AcquireError<E>>((group, call))
        })();
        Box::pin(async move {
            let (group, call) = initialize?;
            if let Err(error) = call.await {
                let _ = group.close().await;
                return Err(error);
            }
            Ok(group)
        })
    }
}
