//! 宿主注入的操作 sink、trace context 编解码与时钟。
//!
//! Cordis 侧的创建方（插件调用、hook 调用的入口）经 Context 开始与结束操作，并把当前操作
//! 编码进出向消息，不依赖宿主的打点实现：建操作、核对创建方、采样与导出都在宿主的实现里。
use crate::{Context, FiberId, OperationContext};
use std::{
    sync::{Arc, OnceLock},
    time::{SystemTime, UNIX_EPOCH},
};

/// 操作的结果类别。所属 Fiber 卸载、父操作先结束与进程退出由 sink 一侧的未结束操作表判定。
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum OperationOutcome {
    /// 操作正常完成。
    Completed,
    /// `category` 是错误类别，取值由宿主的注册表约定。
    Failed {
        /// 可用于聚合的失败类别。
        category: Arc<str>,
    },
    /// 作用域未结束就被丢弃，如 Future 被取消。
    Cancelled,
    /// 作用域在 panic 展开中被丢弃。
    Panicked,
}

/// 开始一个操作的请求。
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct OperationStart<'a> {
    /// 操作类型，取值由宿主的注册表约定。
    pub kind: &'a str,
    /// 创建方所在 Context 的 Fiber；宿主按它核对创建方。
    pub fiber_id: Option<FiberId>,
    /// 创建时 Context 上的当前操作。
    pub initiator: Option<&'a OperationContext>,
    /// 为 `true` 时脱离父操作：`initiator` 只作链接，它结束时不关闭本操作。
    pub detached: bool,
}

/// 宿主实现的操作 sink，每个 Runtime 安装一个。
///
/// 回调在创建方的线程上同步执行：只做内存追加，不 await、不做 I/O、不调用插件代码。
/// 回调 panic 被吞掉，创建方照常执行。实现不要持有 `Runtime`、`Context` 或插件句柄的强引用。
pub trait OperationSink: Send + Sync + 'static {
    /// 返回新建的操作；返回 `None` 表示不建（如类型未登记、创建方不符），创建方照常执行。
    fn start(&self, start: &OperationStart<'_>) -> Option<OperationContext>;
    /// `start` 返回的每个操作恰好回调一次，可能在 `Drop` 里。
    fn end(&self, operation: &OperationContext, outcome: OperationOutcome);
}

/// W3C Trace Context 的两个字段。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraceHeaders {
    /// 传播跟踪与上游操作标识的头字段。
    pub traceparent: String,
    /// 随调用传播的附加跟踪状态。
    pub tracestate: Option<String>,
}

/// 宿主实现的 trace context 编解码，每个 Runtime 安装一个。
pub trait TraceContextCodec: Send + Sync + 'static {
    /// 把操作上下文编码成可跨进程传递的跟踪头。
    fn encode(&self, operation: &OperationContext) -> TraceHeaders;
    /// 传入值不合法时返回 `None`。
    fn decode(&self, traceparent: &str, tracestate: Option<&str>) -> Option<OperationContext>;
}

/// 该 Runtime 已经安装过操作 sink。
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("operation sink is already installed on this runtime")]
pub struct OperationSinkInstalled;

/// 该 Runtime 已经安装过 trace context 编解码。
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("trace context codec is already installed on this runtime")]
pub struct TraceCodecInstalled;

/// 宿主实现的时钟，每个 Runtime 安装一个。宿主建操作与 Cordis 写日志取同一个时钟。
///
/// 在写日志的线程上同步调用：只读时钟，不 await、不做 I/O。调用 panic 时这一条取默认时钟。
pub trait Clock: Send + Sync + 'static {
    /// Unix 纪元起的纳秒。
    fn now_unix_nanos(&self) -> u64;
}

/// 该 Runtime 已经安装过时钟。
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("clock is already installed on this runtime")]
pub struct ClockInstalled;

/// 宿主安装的时钟；未安装时逐条读墙钟。日志与宿主建的操作要同一时间基时，由宿主安装时钟。
#[derive(Default)]
pub(crate) struct RuntimeClock {
    installed: OnceLock<Arc<dyn Clock>>,
}

impl RuntimeClock {
    pub(crate) fn install(&self, clock: Arc<dyn Clock>) -> Result<(), ClockInstalled> {
        self.installed.set(clock).map_err(|_| ClockInstalled)
    }

    pub(crate) fn now(&self) -> u64 {
        self.installed
            .get()
            .and_then(|clock| crate::panic_boundary::run(|| clock.now_unix_nanos()).ok())
            .unwrap_or_else(|| {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|elapsed| u64::try_from(elapsed.as_nanos()).unwrap_or(u64::MAX))
                    .unwrap_or_default()
            })
    }
}

#[derive(Default)]
pub(crate) struct OperationSlots {
    sink: OnceLock<Arc<dyn OperationSink>>,
    codec: OnceLock<Arc<dyn TraceContextCodec>>,
    pub(crate) clock: Arc<RuntimeClock>,
}

impl OperationSlots {
    pub(crate) fn install_sink(
        &self,
        sink: Arc<dyn OperationSink>,
    ) -> Result<(), OperationSinkInstalled> {
        self.sink.set(sink).map_err(|_| OperationSinkInstalled)
    }
    pub(crate) fn install_codec(
        &self,
        codec: Arc<dyn TraceContextCodec>,
    ) -> Result<(), TraceCodecInstalled> {
        self.codec.set(codec).map_err(|_| TraceCodecInstalled)
    }
}

/// 已开始的操作。[`OperationScope::finish`] 以给定结果结束；未调用就丢弃时按取消结束，
/// 在 panic 展开中丢弃按 panic 结束，恰好结束一次。
#[must_use = "dropping the scope ends the operation as cancelled"]
pub struct OperationScope {
    context: Context,
    started: Option<(Arc<dyn OperationSink>, OperationContext)>,
}

impl OperationScope {
    /// 以新操作为当前操作的 Context，在其中做的工作与写的日志都归入本操作。
    /// 没有安装 sink 或 sink 不建时，就是开始时的 Context。
    pub fn context(&self) -> &Context {
        &self.context
    }
    /// 新建的操作；没有建时为 `None`。
    pub fn operation(&self) -> Option<&OperationContext> {
        self.started.as_ref().map(|(_, operation)| operation)
    }
    /// 明确记录操作的结束结果，避免丢弃时按未完成处理。
    pub fn finish(mut self, outcome: OperationOutcome) {
        self.end(outcome);
    }
    fn end(&mut self, outcome: OperationOutcome) {
        if let Some((sink, operation)) = self.started.take() {
            let _ = crate::panic_boundary::run(|| sink.end(&operation, outcome));
        }
    }
}

impl Drop for OperationScope {
    fn drop(&mut self) {
        let outcome = if std::thread::panicking() {
            OperationOutcome::Panicked
        } else {
            OperationOutcome::Cancelled
        };
        self.end(outcome);
    }
}

impl std::fmt::Debug for OperationScope {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        output
            .debug_struct("OperationScope")
            .field("operation", &self.operation())
            .finish_non_exhaustive()
    }
}

impl Context {
    /// 在当前操作下开始一个操作，父操作是本 Context 上的当前操作。
    pub fn start_operation(&self, kind: &str) -> OperationScope {
        self.start_operation_with(kind, self.current_operation(), false)
    }

    /// 开始一个脱离父操作的操作：本 Context 上的当前操作只作链接，它结束时不关闭新操作。
    pub fn start_detached_operation(&self, kind: &str) -> OperationScope {
        self.start_operation_with(kind, self.current_operation(), true)
    }

    /// 服务提供方、事件监听者以自己的身份开始操作，父操作取调用方 `caller` 上的当前操作。
    /// 返回的作用域里是本 Context，带上新操作：之后的调用与日志归属自己、归入新操作。
    pub fn start_operation_of(&self, caller: &Context, kind: &str) -> OperationScope {
        self.start_operation_with(kind, caller.current_operation(), false)
    }

    fn start_operation_with(
        &self,
        kind: &str,
        initiator: Option<&OperationContext>,
        detached: bool,
    ) -> OperationScope {
        let started = self.inner.operations.sink.get().and_then(|sink| {
            let request = OperationStart {
                kind,
                fiber_id: self.fiber_id(),
                initiator,
                detached,
            };
            crate::panic_boundary::run(|| sink.start(&request))
                .ok()
                .flatten()
                .map(|operation| (sink.clone(), operation))
        });
        let context = match &started {
            Some((_, operation)) => self.with_operation(operation.clone()),
            None => self.clone(),
        };
        OperationScope { context, started }
    }

    /// 按当前操作编码的 trace context，供写进出向消息、子进程环境与请求头。
    /// 没有当前操作或没有安装编解码时为 `None`。
    pub fn trace_headers(&self) -> Option<TraceHeaders> {
        let codec = self.inner.operations.codec.get()?;
        let operation = self.current_operation()?;
        crate::panic_boundary::run(|| codec.encode(operation)).ok()
    }

    /// 解析传入的 trace context。只返回值，不改变当前操作；要以它为当前操作须经
    /// [`crate::OperationAuthority::enter`]。
    pub fn decode_trace_headers(
        &self,
        traceparent: &str,
        tracestate: Option<&str>,
    ) -> Option<OperationContext> {
        let codec = self.inner.operations.codec.get()?;
        crate::panic_boundary::run(|| codec.decode(traceparent, tracestate))
            .ok()
            .flatten()
    }
}

#[cfg(test)]
#[path = "../tests/unit/operation_sink/tests.rs"]
mod tests;
