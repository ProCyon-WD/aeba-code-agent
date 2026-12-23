//! 代次登记闸门、清理领取及显式释放句柄。

use crate::{
    FiberId,
    operation::{CleanupOutcome, EffectId, EffectPhase, EffectProbe, HookSlot},
    wait_graph::{WaitEdge, WaitNode},
};
use std::{
    collections::BTreeMap,
    error::Error,
    fmt,
    future::Future,
    pin::Pin,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, Ordering},
    },
};
use tokio::{runtime::Handle, sync::watch};

mod ownership;
pub use ownership::{
    AdoptCleanupError, CleanupOwnershipError, DetachCleanupError, DetachedCleanup, OwnedCleanup,
};

pub(crate) type CleanupError = Box<dyn Error + Send + Sync>;
type CleanupFuture = Pin<Box<dyn Future<Output = Result<(), CleanupError>> + Send>>;
pub(crate) type Cleanup = Box<dyn FnOnce() -> CleanupFuture + Send>;

type CleanupResult = Result<(), CleanupFailure>;
type CloseResult = Arc<[CleanupFailure]>;

/// 已登记副作用的诊断信息。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectMeta {
    /// 创建副作用时指定的名称。
    pub label: Arc<str>,
    /// 属于该副作用的下级资源。
    pub children: Vec<EffectMeta>,
}

/// 目标运行代次已关闭，不能再接收资源。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GenerationClosed;

impl fmt::Display for GenerationClosed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("plugin generation is closed")
    }
}

impl Error for GenerationClosed {}

#[derive(Debug)]
pub(crate) enum RegistrationError<E> {
    Closed(GenerationClosed),
    Publish(E),
}

/// 清理任务未能正常完成的原因。
#[derive(Clone, Debug)]
pub enum CleanupFailureKind {
    /// 清理函数返回的原始错误。
    Action(Arc<dyn Error + Send + Sync>),
    /// 清理任务发生 panic。
    Panicked,
    /// 执行器取消了清理任务。
    Cancelled,
    /// 清理任务试图等待自身结束。
    RecursiveWait,
}

impl CleanupFailureKind {
    /// Stable cleanup failure key, independent of action labels and plugin messages.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Action(_) => "cordis.cleanup.action",
            Self::Panicked => "cordis.cleanup.panicked",
            Self::Cancelled => "cordis.cleanup.cancelled",
            Self::RecursiveWait => "cordis.cleanup.recursive_wait",
        }
    }

    pub(crate) fn diagnostic_reason(&self) -> &'static str {
        match self {
            Self::Action(_) => "cleanup action returned an error",
            Self::Panicked => "cleanup task panicked",
            Self::Cancelled => "executor cancelled the cleanup task",
            Self::RecursiveWait => "cleanup task would wait recursively",
        }
    }
}

/// 一次资源回收失败的记录。
#[derive(Clone, Debug)]
pub struct CleanupFailure {
    label: Arc<str>,
    kind: CleanupFailureKind,
}

impl CleanupFailure {
    /// 失败资源的登记名称。
    pub fn label(&self) -> &str {
        &self.label
    }

    /// 失败类别及可用的底层原因。
    pub fn kind(&self) -> &CleanupFailureKind {
        &self.kind
    }
}

impl fmt::Display for CleanupFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "cleanup of {} failed: ", self.label)?;
        match &self.kind {
            CleanupFailureKind::Action(error) => write!(f, "{error}"),
            kind => f.write_str(kind.diagnostic_reason()),
        }
    }
}

impl Error for CleanupFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.kind {
            CleanupFailureKind::Action(error) => Some(error.as_ref()),
            _ => None,
        }
    }
}

/// 可保留到代次退出之后的只读取消信号。
#[derive(Clone, Debug)]
pub struct GenerationCancellation {
    sealed: Arc<AtomicBool>,
    cancelled: Arc<AtomicBool>,
    signal: watch::Receiver<bool>,
    parents: Arc<[(Arc<AtomicBool>, watch::Receiver<bool>)]>,
}

impl GenerationCancellation {
    pub(crate) fn with_parent(mut self, parent: &Self) -> Self {
        let mut parents = self.parents.to_vec();
        parents.push((parent.cancelled.clone(), parent.signal.clone()));
        parents.extend(parent.parents.iter().cloned());
        self.parents = parents.into();
        self
    }
    /// 检查所属运行代次是否已请求取消。
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
            || self.signal.has_changed().is_err()
            || self.parents.iter().any(|(sealed, signal)| {
                sealed.load(Ordering::Acquire) || signal.has_changed().is_err()
            })
    }
    pub(crate) fn is_sealed(&self) -> bool {
        self.sealed.load(Ordering::Acquire)
    }

    /// 等待所属运行代次发出取消信号。
    pub async fn cancelled(&self) {
        let signal = self.signal.clone();
        if !self.is_cancelled() {
            let receivers = std::iter::once(signal)
                .chain(self.parents.iter().map(|(_, signal)| signal.clone()));
            let waits: Vec<_> = receivers
                .map(|mut signal| {
                    Box::pin(async move {
                        let _ = signal.wait_for(|&sealed| sealed).await;
                    })
                })
                .collect();
            futures_util::future::select_all(waits).await;
        }
    }
}

#[derive(Default)]
struct Gate {
    next_id: u64,
    entries: BTreeMap<u64, Arc<Effect>>,
    closing: bool,
}

pub(crate) struct Generation {
    pub(crate) executor: Handle,
    pub(crate) owner: Option<FiberId>,
    pub(crate) hooks: Arc<HookSlot>,
    pub(crate) admission_parents: Arc<[Weak<Generation>]>,
    sealed: Arc<AtomicBool>,
    cancel_requested: Arc<AtomicBool>,
    graceful: AtomicBool,
    cancellation: watch::Sender<bool>,
    gate: Mutex<Gate>,
    result: watch::Sender<Option<CloseResult>>,
    barrier: Mutex<Option<Pin<Box<dyn Future<Output = ()> + Send>>>>,
}

impl Generation {
    pub(crate) fn is_closed(&self) -> bool {
        self.result.borrow().is_some()
    }

    pub(crate) fn set_close_barrier(&self, barrier: impl Future<Output = ()> + Send + 'static) {
        *self.barrier.lock().unwrap() = Some(Box::pin(barrier));
    }
    pub(crate) fn effects(&self) -> Vec<EffectMeta> {
        let entries: Vec<_> = self
            .gate
            .lock()
            .expect("generation gate")
            .entries
            .values()
            .filter(|entry| entry.visible.load(Ordering::Acquire))
            .cloned()
            .collect();
        entries.iter().map(|entry| entry.meta()).collect()
    }
    #[cfg(test)]
    pub(crate) fn new(executor: Handle, owner: Option<FiberId>) -> Arc<Self> {
        Self::with_hooks(executor, owner, Arc::default())
    }
    pub(crate) fn with_hooks(
        executor: Handle,
        owner: Option<FiberId>,
        hooks: Arc<HookSlot>,
    ) -> Arc<Self> {
        Self::new_child(executor, owner, hooks, Arc::from([]))
    }
    pub(crate) fn new_child(
        executor: Handle,
        owner: Option<FiberId>,
        hooks: Arc<HookSlot>,
        admission_parents: Arc<[Weak<Generation>]>,
    ) -> Arc<Self> {
        Arc::new(Self {
            executor,
            owner,
            hooks,
            admission_parents,
            sealed: Arc::new(AtomicBool::new(false)),
            cancel_requested: Arc::new(AtomicBool::new(false)),
            graceful: AtomicBool::new(false),
            cancellation: watch::channel(false).0,
            gate: Mutex::new(Gate::default()),
            result: watch::channel(None).0,
            barrier: Mutex::new(None),
        })
    }

    pub(crate) fn descendant(self: &Arc<Self>) -> Arc<Self> {
        let mut ancestors = self.admission_parents.to_vec();
        ancestors.push(Arc::downgrade(self));
        Self::new_child(
            self.executor.clone(),
            self.owner,
            self.hooks.clone(),
            ancestors.into(),
        )
    }

    pub(crate) fn cancellation(&self) -> GenerationCancellation {
        GenerationCancellation {
            sealed: self.sealed.clone(),
            cancelled: self.cancel_requested.clone(),
            signal: self.cancellation.subscribe(),
            parents: Arc::from([]),
        }
    }

    pub(crate) fn is_cancelled(&self) -> bool {
        self.sealed.load(Ordering::Acquire)
            || self
                .admission_parents
                .iter()
                // descendant() already contains every ancestor. Re-entering
                // their lists would make admission exponential in group depth.
                .any(|parent| {
                    parent
                        .upgrade()
                        .is_none_or(|parent| parent.sealed.load(Ordering::Acquire))
                })
    }
    pub(crate) fn set_graceful(&self, graceful: bool) {
        self.graceful.store(graceful, Ordering::Release);
    }
    pub(crate) fn is_graceful(&self) -> bool {
        self.graceful.load(Ordering::Acquire)
    }

    pub(crate) async fn cancelled(&self) {
        self.cancellation().cancelled().await;
    }

    pub(crate) fn seal(&self) {
        self.seal_gate();
        self.signal_cancelled();
    }

    pub(crate) fn seal_gate(&self) {
        // 闸门与资源发布共用提交边界，唤醒操作由调用方在退出外层锁后执行。
        let _gate = self.gate.lock().expect("代次登记闸门已损坏");
        self.sealed.store(true, Ordering::Release);
    }

    pub(crate) fn signal_cancelled(&self) {
        self.cancel_requested.store(true, Ordering::Release);
        self.cancellation.send_if_modified(|state| {
            let changed = !*state;
            *state = true;
            changed
        });
    }

    pub(crate) fn with_open<T>(&self, action: impl FnOnce() -> T) -> Result<T, GenerationClosed> {
        let _gate = self.gate.lock().expect("代次登记闸门已损坏");
        if self.is_cancelled() {
            return Err(GenerationClosed);
        }
        // 仅允许运行时内部的短提交。回调、析构和唤醒由调用方放在锁外。
        Ok(action())
    }

    /// Existing service values remain writable during cleanup until their own
    /// provision is removed. This never admits a new resource/publication.
    pub(crate) fn with_alive<T>(&self, action: impl FnOnce() -> T) -> Result<T, GenerationClosed> {
        let _gate = self.gate.lock().expect("generation gate");
        if self.is_closed() {
            return Err(GenerationClosed);
        }
        Ok(action())
    }

    pub(crate) fn register<F, Fut, E>(
        self: &Arc<Self>,
        label: impl Into<Arc<str>>,
        cleanup: F,
    ) -> Result<EffectHandle, GenerationClosed>
    where
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = Result<(), E>> + Send + 'static,
        E: Into<CleanupError> + 'static,
    {
        let handle = self.register_unreported(label, cleanup)?;
        handle.report_executed();
        Ok(handle)
    }

    /// 只登记不报告执行。调用方仍持有框架锁时，由它在锁外调用 `report_executed`；
    /// 资源组的执行另由异步探针报告。
    pub(crate) fn register_unreported<F, Fut, E>(
        self: &Arc<Self>,
        label: impl Into<Arc<str>>,
        cleanup: F,
    ) -> Result<EffectHandle, GenerationClosed>
    where
        F: FnOnce() -> Fut + Send + 'static,
        Fut: Future<Output = Result<(), E>> + Send + 'static,
        E: Into<CleanupError> + 'static,
    {
        let cleanup: Cleanup = Box::new(|| Box::pin(async { cleanup().await.map_err(Into::into) }));
        match self.admit(label, cleanup, || Ok::<_, std::convert::Infallible>(())) {
            Ok(((), handle)) => Ok(handle),
            Err(RegistrationError::Closed(error)) => Err(error),
            Err(RegistrationError::Publish(error)) => match error {},
        }
    }

    pub(crate) fn register_with<R, E>(
        self: &Arc<Self>,
        label: impl Into<Arc<str>>,
        cleanup: Cleanup,
        publish: impl FnOnce() -> Result<R, E>,
    ) -> Result<(R, EffectHandle), RegistrationError<E>> {
        let (publication, handle) = self.admit(label, cleanup, publish)?;
        handle.report_executed();
        Ok((publication, handle))
    }

    fn admit<R, E>(
        self: &Arc<Self>,
        label: impl Into<Arc<str>>,
        cleanup: Cleanup,
        publish: impl FnOnce() -> Result<R, E>,
    ) -> Result<(R, EffectHandle), RegistrationError<E>> {
        let label = label.into();
        let mut gate = self.gate.lock().expect("代次登记闸门已损坏");
        if self.is_cancelled() {
            return Err(RegistrationError::Closed(GenerationClosed));
        }
        let id = gate.next_id;
        let next_id = id.checked_add(1).expect("代次清理 ID 已耗尽");
        // 只有登记成功才接收 cleanup。同步区间不运行用户清理动作。
        let publication = publish().map_err(RegistrationError::Publish)?;
        let effect = Arc::new(Effect {
            id: EffectId::allocate(),
            fiber_id: self.owner,
            hooks: self.hooks.clone(),
            children: Mutex::new(None),
            visible: AtomicBool::new(true),
            label,
            executor: self.executor.clone(),
            location: Mutex::new(Some(Attachment {
                owner: Arc::downgrade(self),
                id,
            })),
            cleanup: Mutex::new(Some(cleanup)),
            setup: Mutex::new(None),
            result: watch::channel(None).0,
        });
        gate.next_id = next_id;
        gate.entries.insert(id, effect.clone());
        Ok((publication, EffectHandle::new(effect)))
    }

    pub(crate) fn start_close(self: &Arc<Self>) {
        self.seal_gate();
        if !self.is_graceful() {
            self.signal_cancelled();
        }
        let entries = {
            let mut gate = self.gate.lock().expect("代次登记闸门已损坏");
            if gate.closing {
                None
            } else {
                gate.closing = true;
                Some(std::mem::take(&mut gate.entries))
            }
        };
        if let Some(entries) = entries {
            let owner = self.clone();
            let caller = WaitNode::current().or(self.owner.map(WaitNode::Fiber));
            let barrier = self.barrier.lock().unwrap().take();
            self.executor.spawn(async move {
                let generation = WaitNode::Generation(Arc::as_ptr(&owner) as usize);
                let _generation_wait = WaitEdge::mandatory(caller, generation);
                if let Some(barrier) = barrier {
                    barrier.await;
                }
                owner.signal_cancelled();
                let mut failures = Vec::new();
                for effect in entries.into_values().rev() {
                    let id = Arc::as_ptr(&effect) as usize;
                    let _wait = WaitEdge::mandatory(Some(generation), WaitNode::Effect(id));
                    if let Err(error) = effect.wait_cleanup().await {
                        failures.push(error);
                    }
                }
                owner.result.send_replace(Some(failures.into()));
            });
        }
    }

    pub(crate) async fn close(self: &Arc<Self>) -> CloseResult {
        self.start_close();
        completed(&self.result).await
    }

    fn forget_finished(&self, id: u64) {
        let removed = self
            .gate
            .lock()
            .expect("代次登记闸门已损坏")
            .entries
            .remove(&id);
        drop(removed);
    }
}

struct Effect {
    id: EffectId,
    fiber_id: Option<FiberId>,
    hooks: Arc<HookSlot>,
    children: Mutex<Option<Weak<Generation>>>,
    visible: AtomicBool,
    label: Arc<str>,
    executor: Handle,
    location: Mutex<Option<Attachment>>,
    cleanup: Mutex<Option<Cleanup>>,
    /// 尚未结束的执行。撤销在报告完成前领走它，执行完成因此总在撤销完成之前。
    setup: Mutex<Option<EffectProbe>>,
    result: watch::Sender<Option<CleanupResult>>,
}

#[derive(Clone)]
struct Attachment {
    owner: Weak<Generation>,
    id: u64,
}

impl Effect {
    fn meta(&self) -> EffectMeta {
        let children = self.children.lock().expect("effect diagnostics").clone();
        EffectMeta {
            label: self.label.clone(),
            children: children
                .and_then(|children| children.upgrade())
                .map_or_else(Vec::new, |children| children.effects()),
        }
    }
    async fn wait_cleanup(self: &Arc<Self>) -> CleanupResult {
        self.start();
        completed(&self.result).await
    }

    /// 撤销按领取时的归属报告：移交后由接收方的代次执行，脱离且未被接管时不归任何 Fiber。
    fn current_fiber(&self) -> Option<FiberId> {
        let location = self.location.lock().expect("cleanup owner");
        location.as_ref().and_then(|location| {
            location
                .owner
                .upgrade()
                .map_or(self.fiber_id, |owner| owner.owner)
        })
    }

    fn claim_setup(&self) -> Option<EffectProbe> {
        self.setup.lock().expect("effect setup probe").take()
    }

    fn failure(&self, kind: CleanupFailureKind) -> CleanupFailure {
        CleanupFailure {
            label: self.label.clone(),
            kind,
        }
    }

    fn start(self: &Arc<Self>) {
        let cleanup = self.cleanup.lock().expect("资源清理领取锁已损坏").take();
        let Some(cleanup) = cleanup else { return };
        // 执行器关停时第二个任务可能不被轮询就丢弃；探针在丢弃时补报取消，开始与完成恰好成对。
        let probe = CleanupReport {
            effect: self.clone(),
            probe: Some(EffectProbe::cleanup(
                self.hooks.clone(),
                self.id,
                self.current_fiber(),
                self.label.clone(),
            )),
        };

        let effect = self.clone();
        // 清理任务由运行时持有。等待者取消后仍执行，且用户 panic 不会中断其他清理。
        let action = self.executor.spawn(crate::execution::in_node(
            WaitNode::Effect(Arc::as_ptr(&effect) as usize),
            async move { cleanup().await },
        ));
        self.executor.spawn(async move {
            let result = match action.await {
                Ok(Ok(())) => Ok(()),
                Ok(Err(error)) => Err(effect.failure(CleanupFailureKind::Action(error.into()))),
                Err(error) if error.is_panic() => {
                    crate::panic_boundary::discard(error.into_panic());
                    Err(effect.failure(CleanupFailureKind::Panicked))
                }
                Err(_) => Err(effect.failure(CleanupFailureKind::Cancelled)),
            };
            probe.finish(EffectPhase::CleanupFinished(match &result {
                Ok(()) => CleanupOutcome::Completed,
                Err(failure) => match failure.kind {
                    CleanupFailureKind::Panicked => CleanupOutcome::Panicked,
                    CleanupFailureKind::Cancelled => CleanupOutcome::Cancelled,
                    _ => CleanupOutcome::Failed,
                },
            }));
            effect.result.send_replace(Some(result));
            let location = effect.location.lock().expect("cleanup owner").clone();
            if let Some(location) = location
                && let Some(owner) = location.owner.upgrade()
            {
                owner.forget_finished(location.id);
            }
        });
    }
}

/// 带执行体的 effect 的执行探针。撤销完成时执行仍未结束，由撤销先按执行失败报告；
/// 之后执行体自己的完成不再报告。
pub(crate) struct SetupProbe(Arc<Effect>);

impl SetupProbe {
    pub(crate) fn finish(self, phase: EffectPhase) {
        if let Some(probe) = self.0.claim_setup() {
            probe.finish(phase);
        }
    }
}

impl Drop for SetupProbe {
    fn drop(&mut self) {
        drop(self.0.claim_setup());
    }
}

/// 撤销的完成报告。完成或被丢弃时先领走未结束的执行，按执行失败报告，再报告撤销完成。
struct CleanupReport {
    effect: Arc<Effect>,
    probe: Option<EffectProbe>,
}

impl CleanupReport {
    fn finish(mut self, phase: EffectPhase) {
        drop(self.effect.claim_setup());
        if let Some(probe) = self.probe.take() {
            probe.finish(phase);
        }
    }
}

impl Drop for CleanupReport {
    fn drop(&mut self) {
        // 字段在此之后析构：撤销的补报总在执行的补报之后。
        drop(self.effect.claim_setup());
    }
}

/// 精确引用一条清理记录。丢弃句柄后代次仍持有清理责任。
#[derive(Clone)]
pub struct EffectHandle {
    effect: Arc<Effect>,
    wait_guard: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
}

pub(crate) struct WeakEffectHandle(Weak<Effect>);

impl WeakEffectHandle {
    // Resource admission and explicit cleanup use the same gate. The closure
    // only records framework ownership; it must never invoke plugin code.
    pub(crate) fn while_active<R>(&self, admit: impl FnOnce() -> R) -> Option<R> {
        let effect = self.0.upgrade()?;
        let cleanup = effect.cleanup.lock().expect("resource admission");
        cleanup.as_ref()?;
        Some(admit())
    }

    pub(crate) fn request_dispose(&self) {
        if let Some(effect) = self.0.upgrade() {
            effect.start();
        }
    }
}

impl fmt::Debug for EffectHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EffectHandle")
            .field("label", &self.effect.label)
            .finish()
    }
}

impl EffectHandle {
    /// 带执行体的 effect：执行开始时创建探针，按执行体的结果报告完成。
    pub(crate) fn setup_probe(&self) -> SetupProbe {
        let probe = EffectProbe::setup(
            self.effect.hooks.clone(),
            self.effect.id,
            self.effect.fiber_id,
            self.effect.label.clone(),
        );
        *self.effect.setup.lock().expect("effect setup probe") = Some(probe);
        SetupProbe(self.effect.clone())
    }
    /// 同步 effect 的执行就是登记本身，登记成功后在框架锁外报告执行开始与成功。
    pub(crate) fn report_executed(&self) {
        let effect = &self.effect;
        let event = |phase| crate::EffectEvent {
            effect: effect.id,
            fiber_id: effect.fiber_id,
            label: &effect.label,
            phase,
        };
        effect.hooks.emit(|hooks| {
            hooks.effect(&event(EffectPhase::SetupStarted));
            hooks.effect(&event(EffectPhase::SetupFinished { succeeded: true }));
        });
    }
    pub(crate) fn downgrade(&self) -> WeakEffectHandle {
        WeakEffectHandle(Arc::downgrade(&self.effect))
    }
    pub(crate) fn with_children(self, children: &Arc<Generation>) -> Self {
        *self.effect.children.lock().expect("effect diagnostics") = Some(Arc::downgrade(children));
        self
    }
    pub(crate) fn hidden(self) -> Self {
        self.effect.visible.store(false, Ordering::Release);
        self
    }
    /// Metadata for this registration. Reading it leaves cleanup untouched.
    pub fn meta(&self) -> EffectMeta {
        self.effect.meta()
    }

    /// Whether the effect has completed disposal.
    pub fn is_disposed(&self) -> bool {
        self.effect.result.borrow().is_some()
    }
    /// Logical resource liveness, distinct from cleanup completion. Revoked as
    /// soon as cleanup is claimed or any owner/group admission epoch is sealed.
    /// # Panics
    /// Panics if an internal cleanup or ownership lock has been poisoned.
    pub fn is_active(&self) -> bool {
        let cleanup = self.effect.cleanup.lock().expect("cleanup liveness");
        if cleanup.is_none() {
            return false;
        }
        let location = self.effect.location.lock().expect("cleanup owner");
        location.as_ref().is_none_or(|location| {
            location
                .owner
                .upgrade()
                .is_some_and(|owner| !owner.is_cancelled())
        })
    }
    /// Request framework-owned cleanup without waiting for its completion.
    pub fn request_dispose(&self) {
        self.effect.start();
    }
    fn new(effect: Arc<Effect>) -> Self {
        Self {
            effect,
            wait_guard: None,
        }
    }

    /// 资源实现可补足只在调用者上下文中可判定的等待禁用条件。
    pub(crate) fn reject_wait(mut self, guard: impl Fn() -> bool + Send + Sync + 'static) -> Self {
        self.wait_guard = Some(Arc::new(guard));
        self
    }

    /// 主动清理并等待结果。丢弃句柄不会提前撤销代次的清理责任。
    pub async fn dispose(&self) -> Result<(), CleanupFailure> {
        if self.wait_guard.as_ref().is_some_and(|guard| guard()) {
            return Err(self.effect.failure(CleanupFailureKind::RecursiveWait));
        }
        // 两端的 Arc 在等待期间存活，地址可作为本次资源 occurrence 的标识。
        let target = WaitNode::Effect(Arc::as_ptr(&self.effect) as usize);
        let recursive = |_| self.effect.failure(CleanupFailureKind::RecursiveWait);
        WaitEdge::enter(WaitNode::current(), target)
            .map_err(recursive)?
            .until(self.effect.wait_cleanup())
            .await
            .map_err(recursive)?
    }
}

async fn completed<T: Clone>(sender: &watch::Sender<Option<T>>) -> T {
    let mut receiver = sender.subscribe();
    let result = receiver
        .wait_for(Option::is_some)
        .await
        .expect("结果发布者仍在作用域内");
    result.as_ref().expect("已发布清理结果").clone()
}

#[cfg(test)]
#[path = "../tests/unit/effect/tests.rs"]
mod tests;
