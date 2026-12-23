//! Explicit native setup and nested effect collection.
use super::PluginRunContext;
use crate::{
    CleanupFailure, EffectHandle, EffectMeta, GenerationCancellation, GenerationClosed,
    effect::{CleanupError, Generation},
};
use std::{
    error::Error,
    fmt,
    future::Future,
    sync::{Arc, Weak},
};

/// 资源组关闭时收集到的清理错误。
#[derive(Debug)]
pub struct EffectGroupFailure {
    /// 各项资源的清理失败记录。
    pub failures: Arc<[CleanupFailure]>,
}
impl fmt::Display for EffectGroupFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} nested effect cleanups failed", self.failures.len())
    }
}
impl Error for EffectGroupFailure {}

/// 可一并关闭的资源集合，由所属代次兜底清理。
#[derive(Clone)]
pub struct ResourceGroup {
    generation: Arc<Generation>,
    handle: EffectHandle,
    initialization: Option<Initialization>,
}
pub(crate) type Initialization = futures_util::future::Shared<
    futures_util::future::BoxFuture<'static, Result<(), Arc<crate::CallbackError>>>,
>;
impl fmt::Debug for ResourceGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResourceGroup")
            .field("handle", &self.handle)
            .finish_non_exhaustive()
    }
}
impl ResourceGroup {
    /// 资源组的执行与它在父代次里的撤销共用一个 effect 标识。
    pub(crate) fn setup_probe(&self) -> crate::effect::SetupProbe {
        self.handle.setup_probe()
    }
    pub(crate) fn set_initialization(
        &mut self,
        setup: futures_util::future::Shared<
            futures_util::future::BoxFuture<'static, Result<(), Arc<crate::CallbackError>>>,
        >,
    ) {
        self.initialization = Some(setup);
    }
    /// Wait for the effect body to finish producing disposers. Does not dispose it.
    pub async fn ready(&self) -> Result<(), Arc<crate::CallbackError>> {
        match &self.initialization {
            Some(setup) => setup.clone().await,
            None => Ok(()),
        }
    }
    pub(crate) fn create(
        parent: &Arc<Generation>,
        label: impl Into<Arc<str>>,
    ) -> Result<Self, GenerationClosed> {
        let group = Self::create_unreported(parent, label)?;
        group.handle.report_executed();
        Ok(group)
    }
    /// 不报告执行：带执行体的资源组由 `setup_probe` 报告，在锁内创建的由调用方锁外报告。
    pub(crate) fn create_unreported(
        parent: &Arc<Generation>,
        label: impl Into<Arc<str>>,
    ) -> Result<Self, GenerationClosed> {
        let generation = parent.descendant();
        let child = generation.clone();
        let sponsor = generation.admission_parents[0].clone();
        let handle = parent
            .register_unreported(label, move || async move {
                if let Some(root) = sponsor.upgrade() {
                    let _ = root.with_alive(|| child.seal_gate());
                    child.signal_cancelled();
                }
                let failures = child.close().await;
                if failures.is_empty() {
                    Ok(())
                } else {
                    Err(EffectGroupFailure { failures })
                }
            })?
            .with_children(&generation);
        Ok(Self {
            generation,
            handle,
            initialization: None,
        })
    }
    /// 创建随当前组关闭的子组。
    pub fn new_child_group(&self, label: impl Into<Arc<str>>) -> Result<Self, GenerationClosed> {
        let group = self.with_open(|| Self::create_unreported(&self.generation, label))?;
        group.handle.report_executed();
        Ok(group)
    }
    fn root(&self) -> &Weak<Generation> {
        &self.generation.admission_parents[0]
    }
    fn with_open<T>(
        &self,
        action: impl FnOnce() -> Result<T, GenerationClosed>,
    ) -> Result<T, GenerationClosed> {
        self.root()
            .upgrade()
            .ok_or(GenerationClosed)?
            .with_open(|| {
                if self.generation.admission_parents.iter().any(|generation| {
                    generation
                        .upgrade()
                        .is_none_or(|generation| generation.is_cancelled())
                }) {
                    return Err(GenerationClosed);
                }
                action()
            })?
    }
    /// 登记关闭时执行的清理动作。
    pub fn defer<F, Fut, E>(
        &self,
        label: impl Into<Arc<str>>,
        cleanup: F,
    ) -> Result<EffectHandle, GenerationClosed>
    where
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = Result<(), E>> + Send + 'static,
        E: Into<CleanupError> + 'static,
    {
        let handle = self.defer_unreported(label, cleanup)?;
        handle.report_executed();
        Ok(handle)
    }
    /// 不报告执行：带执行体的登记由调用方用探针报告。
    pub(crate) fn defer_unreported<F, Fut, E>(
        &self,
        label: impl Into<Arc<str>>,
        cleanup: F,
    ) -> Result<EffectHandle, GenerationClosed>
    where
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = Result<(), E>> + Send + 'static,
        E: Into<CleanupError> + 'static,
    {
        let owner = self.generation.owner.expect("resource group owner");
        self.with_open(|| {
            self.generation.register_unreported(label, move || {
                crate::lifecycle::in_fiber(owner, async { cleanup().await })
            })
        })
    }
    /// 读取本组已登记副作用的快照。
    pub fn get_effects(&self) -> Vec<EffectMeta> {
        self.generation.effects()
    }
    /// 取得可等待的关闭信号。
    pub fn cancellation(&self) -> GenerationCancellation {
        self.generation
            .admission_parents
            .iter()
            .filter_map(Weak::upgrade)
            .fold(self.generation.cancellation(), |signal, parent| {
                signal.with_parent(&parent.cancellation())
            })
    }
    /// 请求关闭本组，不等待全部清理结束。
    pub fn request_close(&self) {
        if let Some(root) = self.root().upgrade() {
            let _ = root.with_alive(|| self.generation.seal_gate());
        } else {
            self.generation.seal_gate();
        }
        self.generation.signal_cancelled();
        self.handle.request_dispose();
    }
    /// 等待本组释放资源并收集清理失败。
    pub async fn close(&self) -> Result<(), CleanupFailure> {
        self.request_close();
        self.handle.dispose().await
    }
}

impl std::future::IntoFuture for ResourceGroup {
    type Output = Result<Self, Arc<crate::CallbackError>>;
    type IntoFuture = futures_util::future::BoxFuture<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            self.ready().await?;
            Ok(self)
        })
    }
}

impl PluginRunContext {
    /// 创建由本代负责关闭的子资源组。
    pub fn new_resource_group(
        &self,
        label: impl Into<Arc<str>>,
    ) -> Result<ResourceGroup, GenerationClosed> {
        ResourceGroup::create(&self.generation, label)
    }
    /// 带执行体的资源组，执行由调用方用探针报告。
    pub(crate) fn new_resource_group_unreported(
        &self,
        label: impl Into<Arc<str>>,
    ) -> Result<ResourceGroup, GenerationClosed> {
        ResourceGroup::create_unreported(&self.generation, label)
    }
}
