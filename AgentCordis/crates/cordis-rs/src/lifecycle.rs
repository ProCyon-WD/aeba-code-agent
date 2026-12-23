//! Fiber 的公开生命周期类型和用户回调归属。

mod controls;
mod driver;
mod effects;
mod handle;
#[cfg(feature = "loader")]
pub(crate) use handle::AdmissionCallback;
pub(crate) use handle::wait_for_fiber;

use crate::{Context, effect::Generation, plugin::PluginPayload};
use std::{
    error::Error,
    future::Future,
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicU64, Ordering},
    },
};
use tokio::sync::{mpsc, oneshot, watch};

pub use controls::{ConfigReadError, ConfigRef, ConfigSnapshot, UpdateDecision, UpdatePreview};
pub(crate) use controls::{UpdateControl, UpdateControls};
pub use effects::FiberEffectScope;
pub use handle::FiberHandle;
pub(crate) use handle::PendingAdoption;

/// 插件否决更新时返回的证据。
#[derive(Clone, Debug)]
pub struct UpdateVeto {
    snapshot: Box<FiberSnapshot>,
    reason: Arc<dyn Error + Send + Sync>,
}
impl UpdateVeto {
    /// 否决时仍在使用的状态快照。
    pub fn snapshot(&self) -> &FiberSnapshot {
        &self.snapshot
    }
    /// 插件给出的否决原因。
    pub fn reason(&self) -> &(dyn Error + Send + Sync) {
        self.reason.as_ref()
    }
}
/// 更新命令已知的提交结果。
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum UpdateOutcome {
    /// 候选配置已提交。
    Committed(FiberSnapshot),
    /// 候选配置被否决，原配置继续生效。
    Vetoed(UpdateVeto),
}
impl UpdateOutcome {
    /// 读取提交或否决后的状态。
    pub fn snapshot(&self) -> &FiberSnapshot {
        match self {
            Self::Committed(snapshot) => snapshot,
            Self::Vetoed(veto) => &veto.snapshot,
        }
    }
    /// 取出已提交状态，否决时交还原因。
    pub fn into_committed(self) -> Result<FiberSnapshot, UpdateVeto> {
        match self {
            Self::Committed(snapshot) => Ok(snapshot),
            Self::Vetoed(veto) => Err(veto),
        }
    }
}
/// 更新失败及失败时能否确定提交状态。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum UpdateError {
    /// 更新未提交。
    #[error("update did not commit: {0}")]
    NotCommitted(#[source] LifecycleError),
    /// 新修订已经提交，但后续处理失败。
    #[error("configuration revision {revision} committed, but activation did not settle: {cause}")]
    AfterCommit {
        /// 已经生效的配置修订号。
        revision: u64,
        /// 提交后产生的错误。
        #[source]
        cause: LifecycleError,
    },
    /// 提交结果无法确认，重试前需核对当前修订。
    #[error("update completion was not observed: {0}")]
    OutcomeUnknown(#[source] LifecycleError),
}
impl From<LifecycleError> for UpdateError {
    fn from(error: LifecycleError) -> Self {
        Self::NotCommitted(error)
    }
}

/// A raw configuration update preserves both preparation and commit errors.
#[derive(Debug, thiserror::Error)]
pub enum ConfigUpdateError<E: Error + Send + Sync + 'static> {
    /// 将输入转换为候选配置时失败。
    #[error(transparent)]
    Preparation(#[from] crate::UpdatePreparationError<E>),
    /// 提交准备好的配置时失败。
    #[error(transparent)]
    Commit(#[from] UpdateError),
}

/// 运行时分配的插件实例标识，同一实例重启后仍沿用。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FiberId(u64);

/// 标识一次插件运行，重启后不复用。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GenerationId(u64);

static NEXT_FIBER: AtomicU64 = AtomicU64::new(1);
static NEXT_GENERATION: AtomicU64 = AtomicU64::new(1);

fn allocate(next: &AtomicU64) -> u64 {
    next.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
        .expect("进程内运行标识耗尽")
}

/// 插件实例当前所处的生命周期阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FiberState {
    /// 正在安装或启动。
    Loading,
    /// 本代已成功激活。
    Active,
    /// 等待必要依赖，暂时不能提供服务。
    Pending,
    /// 本次启动失败。
    Failed,
    /// 正在停止并回收资源。
    Unloading,
    /// 已完成卸载，不再激活。
    Disposed,
}

/// Activation diagnostic retained by a failed snapshot. Use the original cause
/// for trusted debugging. It may contain arbitrary plugin data.
#[derive(Debug, Clone)]
pub struct FiberFailure {
    /// Generation that attempted activation.
    pub generation_id: GenerationId,
    /// Concrete plugin error, available for downcasting.
    pub cause: Arc<dyn Error + Send + Sync>,
    /// Secondary errors from rolling back this generation.
    pub cleanup_failures: Arc<[crate::CleanupFailure]>,
}

impl std::fmt::Display for FiberFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("plugin activation failed")
    }
}

impl Error for FiberFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.cause.as_ref())
    }
}

/// 读取时刻的插件状态，后续变化不会改写此快照。
#[derive(Debug, Clone)]
pub struct FiberSnapshot {
    /// 所属插件实例。
    pub fiber_id: FiberId,
    /// 插件声明的名称。
    pub plugin_name: Arc<str>,
    /// 实例的挂载来源。
    pub spawn_origin: Option<FiberId>,
    /// 快照对应的生命周期阶段。
    pub state: FiberState,
    /// 状态发生变化时递增的修订号。
    pub revision: u64,
    /// 当前已提交的配置修订号。
    pub config_revision: u64,
    /// 对应的运行代次，未运行时可能为空。
    pub generation_id: Option<GenerationId>,
    /// 阻止激活的未满足依赖。
    pub missing_dependencies: Vec<&'static str>,
    /// 本次失败的诊断信息。
    pub failure: Option<Arc<FiberFailure>>,
}

/// 插件停止后的最终状态与清理结果。
#[derive(Debug, Clone)]
pub struct DisposeReport {
    /// 卸载结束时的状态。
    pub final_snapshot: FiberSnapshot,
    /// 回收资源时记录的失败。
    pub cleanup_failures: Arc<[crate::CleanupFailure]>,
}

/// Lifecycle command failure. Group by [Self::code] independently of Display.
#[derive(Debug, thiserror::Error)]
pub enum LifecycleError {
    /// Startup failed and the generation rolled back.
    #[error("plugin activation failed")]
    ActivationFailed(#[source] Arc<FiberFailure>),
    /// Shutdown has already started.
    #[error("fiber is closing")]
    Closing,
    /// The requested wait would introduce a cycle.
    #[error("fiber operation would wait recursively")]
    RecursiveWait,
    /// The candidate belongs to a different fiber or revision.
    #[error("update does not match the current fiber or configuration revision")]
    StaleChange,
    /// An update control rejected the candidate.
    #[error("configuration update denied")]
    UpdateDenied(#[source] crate::plugin::BoxError),
    /// An update control panicked.
    #[error("update control callback panicked")]
    UpdatePanicked,
    /// The executor stopped the lifecycle driver.
    #[error("executor stopped the fiber lifecycle task")]
    DriverStopped,
    /// Creation of the generation event scope failed.
    #[error("failed to create an event scope for the new generation")]
    EventScope(#[source] crate::event::DispatchError),
}

impl LifecycleError {
    /// Stable diagnostic key. Inspect the variant and error chain for details.
    pub fn code(&self) -> &'static str {
        match self {
            Self::ActivationFailed(_) => "cordis.activate",
            Self::Closing => "cordis.closing",
            Self::RecursiveWait => "cordis.recursive_wait",
            Self::StaleChange => "cordis.stale_change",
            Self::UpdateDenied(_) => "cordis.update_denied",
            Self::UpdatePanicked => "cordis.update_panicked",
            Self::DriverStopped => "cordis.driver_stopped",
            Self::EventScope(_) => "cordis.event_scope",
        }
    }
}

/// Failure to observe an active Fiber. The original lifecycle errors stay intact.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum FiberActiveError {
    /// 读取或等待状态时收到的原始生命周期错误。
    #[error("{0}")]
    Lifecycle(#[from] LifecycleError),
    /// 实例尚未激活或已停止。快照中保留状态和缺失的依赖。
    #[error("plugin {} is {:?} (missing dependencies: {:?})", .0.plugin_name, .0.state, .0.missing_dependencies)]
    NotActive(Box<FiberSnapshot>),
}

impl From<crate::wait_graph::RecursiveWait> for LifecycleError {
    fn from(_: crate::wait_graph::RecursiveWait) -> Self {
        Self::RecursiveWait
    }
}

pub(crate) fn invoking_fibers() -> Arc<[FiberId]> {
    crate::execution::owners()
}

pub(crate) fn invoking_fiber() -> Option<FiberId> {
    crate::execution::current_owner()
}

pub(crate) async fn in_fiber<F: Future>(id: FiberId, future: F) -> F::Output {
    crate::execution::in_owner(id, future).await
}

pub(crate) fn in_fiber_sync<T>(id: FiberId, callback: impl FnOnce() -> T) -> T {
    crate::execution::in_owner_sync(id, callback)
}

type Reply = oneshot::Sender<Result<FiberSnapshot, LifecycleError>>;

enum Command {
    Ready(Reply),
    Restart(Reply),
    Update {
        base_revision: u64,
        payload: PluginPayload,
        reply: oneshot::Sender<Result<UpdateOutcome, UpdateError>>,
    },
}

struct Control {
    config_revision: u64,
    payload: Option<PluginPayload>,
    generation: Option<Arc<Generation>>,
    fiber_effects: Arc<Generation>,
    live_context: Option<Context>,
    terminal: bool,
    cancel_on_stop: bool,
}

pub(crate) struct Fiber {
    id: FiberId,
    plugin_identity: crate::PluginIdentity,
    parent: Context,
    context: Context,
    /// 拉起时父 Context 上的当前操作。Fiber 的生命周期不从属于它，只作链接。
    trigger: Option<Arc<crate::OperationContext>>,
    control: Mutex<Control>,
    state: RwLock<FiberSnapshot>,
    revisions: watch::Sender<u64>,
    stop: watch::Sender<bool>,
    disposed: watch::Sender<Option<TerminalOutcome>>,
    commands: mpsc::UnboundedSender<Command>,
}

#[derive(Clone)]
enum TerminalOutcome {
    Disposed(DisposeReport),
    DriverStopped,
}

impl Fiber {
    pub(crate) fn plugin_identity(&self) -> crate::PluginIdentity {
        self.plugin_identity
    }
    pub(crate) fn has_plugin_identity(&self, identity: crate::PluginIdentity) -> bool {
        self.control
            .lock()
            .unwrap()
            .payload
            .as_ref()
            .is_some_and(|payload| payload.identity() == identity)
    }
    pub(crate) fn is_plugin<P: crate::Plugin>(&self) -> bool {
        self.control
            .lock()
            .unwrap()
            .payload
            .as_ref()
            .is_some_and(|payload| payload.is::<P>())
    }
    pub(crate) fn id(&self) -> FiberId {
        self.id
    }

    pub(crate) fn snapshot(&self) -> FiberSnapshot {
        self.state.read().unwrap().clone()
    }

    fn replace_snapshot(&self, next: FiberSnapshot) -> FiberSnapshot {
        std::mem::replace(&mut self.state.write().unwrap(), next)
    }

    fn notify_revision(&self, revision: u64) {
        self.revisions.send_replace(revision);
    }

    fn driver_stopped(&self) -> bool {
        matches!(
            &*self.disposed.borrow(),
            Some(TerminalOutcome::DriverStopped)
        )
    }

    async fn observe_state(
        &self,
        predicate: impl Fn(&FiberSnapshot) -> bool,
    ) -> Result<FiberSnapshot, LifecycleError> {
        let mut observer = self.revisions.subscribe();
        loop {
            if self.driver_stopped() {
                return Err(LifecycleError::DriverStopped);
            }
            let snapshot = self.snapshot();
            if predicate(&snapshot) {
                return Ok(snapshot);
            }
            observer
                .changed()
                .await
                .map_err(|_| LifecycleError::DriverStopped)?;
        }
    }

    fn request_stop(self: &Arc<Self>) -> bool {
        self.request_end(true)
    }
    fn request_retire(self: &Arc<Self>) -> bool {
        self.request_end(false)
    }
    fn request_end(self: &Arc<Self>, cancel: bool) -> bool {
        let (generation, fiber_effects, admitted) = {
            let mut control = self.control.lock().unwrap();
            if control.terminal && (!cancel || control.cancel_on_stop) {
                return false;
            }
            let admitted = !control.terminal;
            control.terminal = true;
            control.cancel_on_stop |= cancel;
            if let Some(generation) = &control.generation {
                generation.set_graceful(!control.cancel_on_stop);
                generation.seal_gate();
            }
            control.fiber_effects.set_graceful(!control.cancel_on_stop);
            control.fiber_effects.seal_gate();
            (
                control.generation.clone(),
                control.fiber_effects.clone(),
                admitted,
            )
        };
        // Gates close first. Cancellation is readable before stop observers;
        // the driver's cleanup barrier opens only after their synchronous front.
        if cancel && let Some(generation) = generation {
            generation.signal_cancelled();
        }
        if cancel {
            fiber_effects.signal_cancelled();
        }
        if admitted {
            self.notify_plugin(crate::PluginChangeKind::Stopping);
            self.stop.send_replace(true);
        }
        admitted
    }

    fn notify_plugin(self: &Arc<Self>, kind: crate::PluginChangeKind) {
        // No framework lock is held across user callbacks. Announcements cannot
        // veto registry/stop decisions; per-generation cancellation is separate.
        self.context.notify_internal::<crate::InternalPlugin>(
            crate::PluginChange {
                fiber: FiberHandle::from_fiber(self.clone()),
                kind,
            },
            Ok,
            "plugin listener failed",
        );
    }

    pub(crate) fn emit_transition(&self, previous: Option<FiberState>, snapshot: &FiberSnapshot) {
        self.context.inner().hooks.emit(|hooks| {
            hooks.fiber_transition(&crate::FiberTransition {
                fiber_id: self.id,
                plugin_name: &snapshot.plugin_name,
                previous,
                current: snapshot.state,
                revision: snapshot.revision,
                trigger: self.trigger.as_deref(),
            })
        });
    }

    fn announce_removed(self: &Arc<Self>) {
        let id = self.id;
        self.context
            .inner()
            .hooks
            .emit(|hooks| hooks.fiber_removed(id));
        self.notify_plugin(crate::PluginChangeKind::Removed);
    }

    fn is_stopping(&self) -> bool {
        self.control.lock().unwrap().terminal
    }

    async fn wait_stop(&self) {
        let mut signal = self.stop.subscribe();
        let _ = signal.wait_for(|stopping| *stopping).await;
    }

    async fn wait_disposed(&self) -> Result<DisposeReport, LifecycleError> {
        let mut reports = self.disposed.subscribe();
        let outcome = reports
            .wait_for(Option::is_some)
            .await
            .map_err(|_| LifecycleError::DriverStopped)?;
        match &*outcome {
            Some(TerminalOutcome::Disposed(report)) => Ok(report.clone()),
            _ => Err(LifecycleError::DriverStopped),
        }
    }
}
