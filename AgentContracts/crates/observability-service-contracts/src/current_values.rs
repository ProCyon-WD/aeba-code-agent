//! ITF-I16「当前值登记」的契约类型：回调怎样提交数据点、登记怎样撤销、哪些错误会返回。
//!
//! 行为约定：登记是调用方 Fiber 的 effect，调用方卸载时撤销；回调在每个导出周期被调用一次，
//! 只读内存里现成的值；回调出错时本周期不出该点并计数。

use crate::registry::{AttributeId, InstrumentKind, MetricId, NumberType};
use cordis_rs::Context;
use std::{
    borrow::Cow,
    error::Error,
    fmt,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

/// 数据点的数值；变体名即它的数值类型。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CurrentValue {
    /// 有符号 64 位整数。
    I64(i64),
    /// 无符号 64 位整数。
    U64(u64),
    /// 64 位浮点数。
    F64(f64),
}

impl CurrentValue {
    /// 该数值的类型。
    pub const fn number_type(self) -> NumberType {
        match self {
            Self::I64(_) => NumberType::I64,
            Self::U64(_) => NumberType::U64,
            Self::F64(_) => NumberType::F64,
        }
    }
}

/// 维度取值；目前只有文本一种。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttributeValue {
    /// 文本取值。
    Text(Cow<'static, str>),
}

/// 回调在一次调用期间用来提交数据点的接口。
pub trait ValueObserver {
    /// 提交一个数据点；`dimensions` 的顺序与登记时声明的维度一致。
    fn observe(
        &mut self,
        value: CurrentValue,
        dimensions: &[AttributeValue],
    ) -> Result<(), ObserveError>;
}

/// 回调返回的错误。
pub type CallbackError = Box<dyn Error + Send + Sync>;

/// 在导出周期里读取当前值的回调。只读内存里现成的值，不加锁，不做 I/O。
pub type CurrentValueCallback =
    Arc<dyn Fn(&mut dyn ValueObserver) -> Result<(), CallbackError> + Send + Sync>;

/// 提交数据点时被拒绝的原因。
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ObserveError {
    /// 登记已撤销。
    #[error("registration is revoked")]
    Revoked,
    /// 数值类型与条目登记的不符。
    #[error("metric expects {expected} values, got {actual}")]
    NumberTypeMismatch {
        /// 条目登记的数值类型。
        expected: NumberType,
        /// 提交的数值类型。
        actual: NumberType,
    },
    /// 维度值数量与登记时声明的维度数不符。
    #[error("metric expects {expected} dimension values, got {actual}")]
    DimensionCount {
        /// 登记时声明的维度数。
        expected: usize,
        /// 提交的维度值数量。
        actual: usize,
    },
    /// 单次回调提交的数据点超过上限。
    #[error("callback submitted more data points than allowed")]
    TooManyPoints,
}

/// 登记被拒绝的原因。
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RegistrationError {
    /// 提供方已退役。
    #[error("current-value registration is closed")]
    Closed,
    /// 调用方上下文没有可以承载 effect 的 Fiber。
    #[error("caller context has no fiber to own the registration")]
    CallerUnavailable,
    /// 调用方 Fiber 正在卸载，不能再登记 effect。
    #[error("caller fiber is unloading and cannot own the registration")]
    CallerClosing,
    /// 条目登记的仪表类型与所用登记方法不符。
    #[error("metric {metric} is registered as {expected}, not {requested}")]
    KindMismatch {
        /// 条目名。
        metric: &'static str,
        /// 条目登记的仪表类型。
        expected: InstrumentKind,
        /// 所用登记方法对应的仪表类型。
        requested: InstrumentKind,
    },
    /// 登记时声明的维度不在该条目的登记范围内。
    #[error("metric {metric} does not register dimension {attribute}")]
    UnknownDimension {
        /// 条目名。
        metric: &'static str,
        /// 被拒绝的维度属性名。
        attribute: &'static str,
    },
    /// 调用方插件或本代次的登记项达到上限。
    #[error("current-value registration capacity is exhausted")]
    Capacity,
    /// 在采集回调执行期间发起登记。
    #[error("current-value registration is not allowed during collection")]
    Reentrant,
}

/// 可被幂等撤销的登记。
pub trait Revocable: Send + Sync {
    /// 撤销登记；重复调用无副作用。
    fn revoke(&self);
    /// 登记是否仍然有效。
    fn is_active(&self) -> bool;
}

/// 登记句柄；显式撤销或丢弃都会撤销登记，且只撤销一次。
pub struct Registration {
    inner: Arc<dyn Revocable>,
    revoked: AtomicBool,
}

impl Registration {
    /// 包裹一项登记。
    pub fn new(inner: Arc<dyn Revocable>) -> Self {
        Self {
            inner,
            revoked: AtomicBool::new(false),
        }
    }

    /// 撤销登记；重复调用无副作用。
    pub fn revoke(&self) {
        if !self.revoked.swap(true, Ordering::AcqRel) {
            self.inner.revoke();
        }
    }

    /// 登记是否仍然有效。
    pub fn is_active(&self) -> bool {
        !self.revoked.load(Ordering::Acquire) && self.inner.is_active()
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        self.revoke();
    }
}

impl fmt::Debug for Registration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Registration")
            .field("active", &self.is_active())
            .finish()
    }
}

/// 当前值登记服务的统计。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CurrentValueStats {
    /// 仍然有效的登记数。
    pub live_registrations: usize,
    /// 被拒绝的登记请求数。
    pub rejected_registrations: u64,
    /// 回调返回错误或 panic 的次数。
    pub callback_failures: u64,
    /// 数据点违反登记规则的次数。
    pub schema_violations: u64,
}

/// ITF-I16 当前值登记。
pub trait CurrentValues: Send + Sync + 'static {
    /// 登记 Observable Gauge 的回调；`metric` 须登记为 `observable_gauge`。
    fn register_gauge(
        &self,
        caller: &Context,
        metric: MetricId,
        dimensions: &[AttributeId],
        callback: CurrentValueCallback,
    ) -> Result<Registration, RegistrationError>;

    /// 登记 Observable UpDownCounter 的回调；`metric` 须登记为 `observable_up_down_counter`。
    fn register_up_down_counter(
        &self,
        caller: &Context,
        metric: MetricId,
        dimensions: &[AttributeId],
        callback: CurrentValueCallback,
    ) -> Result<Registration, RegistrationError>;

    /// 读取统计。
    fn stats(&self) -> CurrentValueStats;
}
