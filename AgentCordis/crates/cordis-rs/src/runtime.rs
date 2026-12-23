//! 每个 Runtime 隔离插件驻留、资源和类型化服务目录。

use crate::context::Context;
use crate::event::EventStore;
use crate::lifecycle::FiberSnapshot;
use crate::registry::Registry;
use crate::service::ServiceStore;
use std::sync::{
    Arc, Mutex, MutexGuard,
    atomic::{AtomicU64, Ordering},
};
use tokio::runtime::Handle;

static NEXT_RUNTIME: AtomicU64 = AtomicU64::new(1);

/// 可克隆的运行时句柄。克隆共享目录和 Fiber 驻留信息，适合在应用层传递。
#[derive(Clone)]
pub struct Runtime {
    inner: Arc<RuntimeInner>,
}

/// 采样时刻的插件运行状态集合。
pub struct RuntimeSnapshot {
    /// 快照中各插件实例的状态。
    pub fibers: Vec<FiberSnapshot>,
}

impl Runtime {
    /// 使用调用方持有的 Tokio 执行器。应用应在执行器退出前收束已挂载的插件。
    ///
    /// # Panics
    /// 进程内的运行时标识耗尽时会触发 panic。
    pub fn new(executor: Handle) -> Self {
        let microtasks = crate::microtask::Microtasks::new(executor.clone());
        let id = NEXT_RUNTIME
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .expect("runtime identity exhausted");
        let operations = crate::operation_sink::OperationSlots::default();
        let mut catalog = Catalog::default();
        // 日志是根服务位置上的内建服务，Context 经服务目录取得它。
        let key = crate::service::ServiceView::root(id).key::<crate::LoggerService>();
        let builtin = catalog.services.candidate(
            key,
            Arc::new(crate::LoggerService::builtin(operations.clock.clone())),
        );
        catalog.services.publish_batch(&[builtin]);
        Self {
            inner: Arc::new(RuntimeInner {
                microtasks,
                root_view: crate::context::ContextView::root(),
                id,
                executor,
                registry: Registry::default(),
                hooks: Arc::default(),
                operations,
                catalog: Mutex::new(catalog),
                owned_plugins: Mutex::default(),
                next_realm: AtomicU64::new(1),
            }),
        }
    }

    /// Run host Rust code on the same FIFO reaction queue as plugin callbacks.
    /// Framework await boundaries yield even for already-completed results.
    pub fn run<F>(
        &self,
        future: F,
    ) -> impl std::future::Future<Output = Result<F::Output, crate::CallbackError>>
    + Send
    + 'static
    + use<F>
    where
        F: std::future::Future + Send + 'static,
        F::Output: Send + 'static,
    {
        let call = crate::execution::start(&self.inner.microtasks, future);
        async move { call.await.map_err(crate::CallbackError::with_source) }
    }

    /// 创建根访问视图，服务位置和事件作用域可由调用方继续派生。
    pub fn context(&self) -> Context {
        Context::from_runtime(Arc::clone(&self.inner))
    }

    /// 读取注册表中的观测快照，用于状态查询，采样本身不推进生命周期。
    pub fn snapshot(&self) -> RuntimeSnapshot {
        RuntimeSnapshot {
            fibers: self.inner.registry.snapshot(),
        }
    }

    /// 安装 Fiber 与 effect 的同步观察钩子，每个 Runtime 只能安装一次。
    /// 安装之前已经存在的 Fiber 与 effect，之后发生的迁移同样回调。
    pub fn install_lifecycle_hooks(
        &self,
        hooks: Arc<dyn crate::LifecycleHooks>,
    ) -> Result<(), crate::HooksInstalled> {
        self.inner.hooks.install(hooks)
    }

    /// 安装操作 sink，每个 Runtime 只能安装一次；之后 [`crate::Context::start_operation`]
    /// 经它建操作。
    pub fn install_operation_sink(
        &self,
        sink: Arc<dyn crate::OperationSink>,
    ) -> Result<(), crate::OperationSinkInstalled> {
        self.inner.operations.install_sink(sink)
    }

    /// 安装 trace context 编解码，每个 Runtime 只能安装一次。
    pub fn install_trace_codec(
        &self,
        codec: Arc<dyn crate::TraceContextCodec>,
    ) -> Result<(), crate::TraceCodecInstalled> {
        self.inner.operations.install_codec(codec)
    }

    /// 安装时钟，每个 Runtime 只能安装一次。日志时间取自它，宿主建操作时用同一个时钟，
    /// 日志与操作就在同一时间基上。未安装时逐条读墙钟。
    pub fn install_clock(&self, clock: Arc<dyn crate::Clock>) -> Result<(), crate::ClockInstalled> {
        self.inner.operations.clock.install(clock)
    }

    /// 取得设置当前操作的能力。插件拿不到 Runtime，因而只有宿主和宿主交给的插件能设置。
    pub fn operation_authority(&self) -> crate::OperationAuthority {
        crate::OperationAuthority::new()
    }
}

pub(crate) struct RuntimeInner {
    pub(crate) microtasks: crate::microtask::Microtasks,
    pub(crate) root_view: crate::context::ContextView,
    pub(crate) owned_plugins: Mutex<crate::resources::OwnershipTree>,
    pub(crate) id: u64,
    pub(crate) executor: Handle,
    pub(crate) registry: Registry,
    pub(crate) hooks: Arc<crate::operation::HookSlot>,
    pub(crate) operations: crate::operation_sink::OperationSlots,
    catalog: Mutex<Catalog>,
    next_realm: AtomicU64,
}

impl RuntimeInner {
    pub(crate) fn catalog(&self) -> MutexGuard<'_, Catalog> {
        self.catalog.lock().expect("runtime catalog mutex poisoned")
    }

    pub(crate) fn allocate_realm_id(&self) -> u64 {
        // 同一 Runtime 的根 Context 可能被重复获取，私有 Realm 仍需使用同一编号源。
        self.next_realm
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .expect("服务 Realm 编号已耗尽")
    }
}

// Service 和 Event 共用一个提交边界，避免观察到只发布了部分能力的 generation。
#[derive(Default)]
pub(crate) struct Catalog {
    pub(crate) services: ServiceStore,
    pub(crate) events: EventStore,
}

#[cfg(test)]
#[path = "../tests/unit/runtime/tests.rs"]
mod tests;
