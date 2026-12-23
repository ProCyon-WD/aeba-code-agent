//! 当前操作的标识与生命周期观察钩子。
//!
//! 标识与 W3C Trace Context 兼容：操作标识即 span id。记录、导出与编解码不在本 crate，
//! 由宿主经钩子与 Context 上的当前操作接入。

use crate::{FiberId, FiberState};
use std::{
    fmt,
    num::NonZeroU64,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

/// 16 字节的 trace 标识，全零无效。
#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TraceId([u8; 16]);

impl TraceId {
    /// 从字节建立跟踪标识，拒绝全零值。
    pub fn from_bytes(bytes: [u8; 16]) -> Option<Self> {
        (bytes != [0; 16]).then_some(Self(bytes))
    }
    /// 返回跟踪标识的字节表示。
    pub fn to_bytes(self) -> [u8; 16] {
        self.0
    }
}

/// 操作标识，即导出时的 span id；非零。
#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct OperationId(NonZeroU64);

impl OperationId {
    /// 从非零数值建立操作标识。
    pub fn new(value: u64) -> Option<Self> {
        NonZeroU64::new(value).map(Self)
    }
    /// 读取原始操作编号。
    pub fn get(self) -> u64 {
        self.0.get()
    }
    /// W3C span id 的字节序。
    pub fn to_bytes(self) -> [u8; 8] {
        self.0.get().to_be_bytes()
    }
}

/// W3C trace-flags。
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct TraceFlags(u8);

impl TraceFlags {
    /// 表示该跟踪已采样的标志位。
    pub const SAMPLED: Self = Self(0x01);
    /// 保留给定跟踪标志位。
    #[must_use]
    pub const fn new(bits: u8) -> Self {
        Self(bits)
    }
    /// 读取未经解释的全部标志位。
    pub const fn bits(self) -> u8 {
        self.0
    }
    /// 检查是否置位采样标志。
    pub fn is_sampled(self) -> bool {
        self.0 & Self::SAMPLED.0 != 0
    }
}

fn write_hex(f: &mut fmt::Formatter<'_>, bytes: &[u8]) -> fmt::Result {
    bytes.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
}

impl fmt::Display for TraceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_hex(f, &self.0)
    }
}
impl fmt::Debug for TraceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TraceId({self})")
    }
}
impl fmt::Display for OperationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_hex(f, &self.to_bytes())
    }
}
impl fmt::Debug for OperationId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OperationId({self})")
    }
}

/// 设置当前操作的能力，只能从 [`crate::Runtime::operation_authority`] 取得。
///
/// 宿主持有它，可以把它交给负责边界入口（如 HTTP 请求、SDK 调用）的插件；其他插件拿不到它，
/// 只能经 [`crate::Context::current_operation`] 读取当前操作，不能改写。
#[derive(Clone, Debug)]
pub struct OperationAuthority(());

impl OperationAuthority {
    pub(crate) fn new() -> Self {
        Self(())
    }

    /// 返回以 `operation` 为当前操作的 Context，其余视图与访问权不变。
    pub fn enter(&self, context: &crate::Context, operation: OperationContext) -> crate::Context {
        context.with_operation(operation)
    }
}

/// Context 上的当前操作：派生的 Context 继承它，跨 spawn 随 Context 移动。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationContext {
    trace_id: TraceId,
    operation_id: OperationId,
    trace_flags: TraceFlags,
    trace_state: Option<Arc<str>>,
}

impl OperationContext {
    /// 组合跟踪标识、操作标识和跟踪标志。
    pub fn new(trace_id: TraceId, operation_id: OperationId, trace_flags: TraceFlags) -> Self {
        Self {
            trace_id,
            operation_id,
            trace_flags,
            trace_state: None,
        }
    }
    /// 为当前操作附加跟踪状态。
    #[must_use]
    pub fn with_trace_state(mut self, trace_state: impl Into<Arc<str>>) -> Self {
        self.trace_state = Some(trace_state.into());
        self
    }
    /// 读取所属跟踪的标识。
    pub fn trace_id(&self) -> TraceId {
        self.trace_id
    }
    /// 读取本次操作的标识。
    pub fn operation_id(&self) -> OperationId {
        self.operation_id
    }
    /// 读取跟踪采样等标志。
    pub fn trace_flags(&self) -> TraceFlags {
        self.trace_flags
    }
    /// 读取透传的跟踪状态。
    pub fn trace_state(&self) -> Option<&str> {
        self.trace_state.as_deref()
    }
}

/// 本进程内唯一的 effect 标识，用来配对同一 effect 的开始与完成。
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EffectId(NonZeroU64);

static NEXT_EFFECT: AtomicU64 = AtomicU64::new(1);

impl EffectId {
    pub(crate) fn allocate() -> Self {
        let id = NEXT_EFFECT.fetch_add(1, Ordering::Relaxed);
        Self(NonZeroU64::new(id).expect("effect identity exhausted"))
    }
    /// 取得生命周期事件中的副作用编号。
    pub fn get(self) -> u64 {
        self.0.get()
    }
}

/// Fiber 的一次状态迁移。`previous` 为 `None` 表示刚被接纳。
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct FiberTransition<'a> {
    /// 发生状态变化的插件实例。
    pub fiber_id: FiberId,
    /// 插件声明的名称。
    pub plugin_name: &'a str,
    /// 转换前的状态。
    pub previous: Option<FiberState>,
    /// 转换后的状态。
    pub current: FiberState,
    /// 本次状态转换的修订号。
    pub revision: u64,
    /// 拉起该 Fiber 的 Context 上的当前操作；Fiber 的生命周期不随它结束，只作链接。
    pub trigger: Option<&'a OperationContext>,
}

/// 清理动作的结果类别。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum CleanupOutcome {
    /// 清理正常完成。
    Completed,
    /// 清理函数返回错误。
    Failed,
    /// 清理执行时发生 panic。
    Panicked,
    /// 清理任务被取消。
    Cancelled,
}

/// 同一个 effect 的执行与撤销各自恰好一对开始/完成。
///
/// 两段可能交错：资源组的执行尚未结束时父代次关闭，撤销立即开始，顺序为
/// `SetupStarted`、`CleanupStarted`、`SetupFinished`、`CleanupFinished`。撤销完成时执行
/// 仍未结束，先报告执行失败，再报告撤销完成；执行体之后结束也不再报告。登记与关闭在不同
/// 线程上竞争时，撤销事件（开始乃至完成）可能先于执行事件到达，见 [`EffectEvent`]。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum EffectPhase {
    /// 开始建立副作用。
    SetupStarted,
    /// 副作用建立阶段结束。
    SetupFinished {
        /// 本次建立是否成功。
        succeeded: bool,
    },
    /// 开始清理副作用。
    CleanupStarted,
    /// 清理结束及其结果。
    CleanupFinished(CleanupOutcome),
}

/// effect 的执行或撤销。服务、监听、导出器、清理动作等登记即执行的 effect，在登记成功后
/// 报告一次执行开始与成功；资源组的执行是它的执行体，与它在父代次里的撤销共用同一个
/// `effect`，两段的顺序见 [`EffectPhase`]。事件按 `effect` 配对：登记与关闭在不同线程上
/// 竞争时，撤销事件（开始乃至完成）可能先于执行事件到达。
///
/// `fiber_id` 是事件发生时的归属：执行归登记它的 Fiber；撤销归领取清理时的归属，
/// `adopt_cleanup` 移交后是接收方，脱离且未被接管时为 `None`。按 Fiber 统计持有数时，
/// 用 `effect` 找回执行时的 Fiber。钩子安装前已经开始的一对不报告。
#[non_exhaustive]
pub struct EffectEvent<'a> {
    /// 本次通知对应的副作用标识。
    pub effect: EffectId,
    /// 拥有该副作用的插件实例。
    pub fiber_id: Option<FiberId>,
    /// 登记时提供的名称。
    pub label: &'a str,
    /// 通知所对应的资源阶段。
    pub phase: EffectPhase,
}

/// Fiber 与 effect 的同步观察钩子。
///
/// 回调在状态变化的线程上同步执行：只做内存追加，不 await、不做 I/O、不调用插件代码。
/// 回调 panic 被吞掉，不影响生命周期。
///
/// 同一次变化先回调钩子，再通知插件：`fiber_transition` 先于 `InternalStatus` 与插件的
/// `Added` 变更，`fiber_removed` 先于插件的 `Removed` 变更。
///
/// 钩子安装后随 Runtime 存活、不能卸载。实现不要持有 `Runtime`、`Context` 或插件句柄的
/// 强引用，否则形成引用环，Runtime 丢弃后不会释放；回调需要的信息都在参数里。
pub trait LifecycleHooks: Send + Sync + 'static {
    /// 接收插件状态转换通知。
    fn fiber_transition(&self, _transition: &FiberTransition<'_>) {}
    /// 注册表已移除该 Fiber，包括执行器停止时没有经过 `Disposed` 的移除。
    fn fiber_removed(&self, _fiber_id: FiberId) {}
    /// 接收副作用创建和清理阶段的通知。
    fn effect(&self, _event: &EffectEvent<'_>) {}
}

/// 每个 Runtime 一个钩子槽，只能安装一次；代次在创建时持有槽的引用，安装前后创建的都生效。
#[derive(Default)]
pub(crate) struct HookSlot(OnceLock<Arc<dyn LifecycleHooks>>);

impl HookSlot {
    pub(crate) fn install(&self, hooks: Arc<dyn LifecycleHooks>) -> Result<(), HooksInstalled> {
        self.0.set(hooks).map_err(|_| HooksInstalled)
    }
    pub(crate) fn emit(&self, action: impl FnOnce(&dyn LifecycleHooks)) {
        if let Some(hooks) = self.0.get() {
            call(&**hooks, action);
        }
    }
}

/// 回调 panic 的载荷析构也可能 panic，交给 panic_boundary 一并隔离。
fn call(hooks: &dyn LifecycleHooks, action: impl FnOnce(&dyn LifecycleHooks)) {
    let _ = crate::panic_boundary::run(|| action(hooks));
}

/// 该 Runtime 已经安装过生命周期钩子。
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("lifecycle hooks are already installed on this runtime")]
pub struct HooksInstalled;

/// 执行或撤销开始时创建，结束时恰好报告一次完成。未显式结束即丢弃时（执行器关停丢弃任务、
/// await 中途被丢弃）补报：执行按失败，撤销按取消。接收方在开始时固定：开始时还没有安装
/// 钩子，这一对的开始与完成都不报告，迟安装的钩子从下一对开始收到事件。
pub(crate) struct EffectProbe {
    hooks: Option<Arc<dyn LifecycleHooks>>,
    effect: EffectId,
    fiber_id: Option<FiberId>,
    label: Arc<str>,
    abandoned: Option<EffectPhase>,
}

impl EffectProbe {
    pub(crate) fn setup(
        slot: Arc<HookSlot>,
        effect: EffectId,
        fiber_id: Option<FiberId>,
        label: Arc<str>,
    ) -> Self {
        Self::start(
            slot,
            effect,
            fiber_id,
            label,
            EffectPhase::SetupStarted,
            EffectPhase::SetupFinished { succeeded: false },
        )
    }
    pub(crate) fn cleanup(
        slot: Arc<HookSlot>,
        effect: EffectId,
        fiber_id: Option<FiberId>,
        label: Arc<str>,
    ) -> Self {
        Self::start(
            slot,
            effect,
            fiber_id,
            label,
            EffectPhase::CleanupStarted,
            EffectPhase::CleanupFinished(CleanupOutcome::Cancelled),
        )
    }
    fn start(
        slot: Arc<HookSlot>,
        effect: EffectId,
        fiber_id: Option<FiberId>,
        label: Arc<str>,
        started: EffectPhase,
        abandoned: EffectPhase,
    ) -> Self {
        let probe = Self {
            hooks: slot.0.get().cloned(),
            effect,
            fiber_id,
            label,
            abandoned: Some(abandoned),
        };
        probe.emit(started);
        probe
    }
    fn emit(&self, phase: EffectPhase) {
        if let Some(hooks) = &self.hooks {
            call(&**hooks, |hooks| {
                hooks.effect(&EffectEvent {
                    effect: self.effect,
                    fiber_id: self.fiber_id,
                    label: &self.label,
                    phase,
                })
            });
        }
    }
    pub(crate) fn finish(mut self, phase: EffectPhase) {
        self.abandoned = None;
        self.emit(phase);
    }
}

impl Drop for EffectProbe {
    fn drop(&mut self) {
        if let Some(phase) = self.abandoned.take() {
            self.emit(phase);
        }
    }
}

#[cfg(test)]
#[path = "../tests/unit/operation/tests.rs"]
mod tests;
