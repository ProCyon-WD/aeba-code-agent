//! 类型化事件、监听角色和路由契约。

use crate::effect::GenerationCancellation;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use thiserror::Error;

mod bail;
mod dispatch;
mod facade;
mod interceptor;
mod internal;
mod policy;
mod result;
pub use interceptor::{ListenerCall, ListenerResult};
mod snapshot;
pub(crate) type SyncInvocation<E> = Box<
    dyn FnOnce(<E as Event>::Args) -> Result<Option<<E as Event>::Output>, DispatchError> + Send,
>;
mod store;

pub use bail::{Bail, BailValue};
pub(crate) use dispatch::EventDispatch;
pub use facade::EventsService;
pub use internal::{
    InternalPlugin, InternalService, InternalStatus, PluginChange, PluginChangeKind, ServiceChange,
    StatusChange,
};
pub(crate) use policy::DispatchChecks;
pub use policy::{
    AnyDispatchRequest, AnyListenerRegistration, DispatchArgumentError, DispatchCheckError,
    DispatchMode, DispatchRequest, ListenerRegistration, ListenerRegistrationError,
    ListenerReplacementError,
};
pub(crate) use policy::{ListenerPolicy, Policy, PolicyRequest};
pub use result::BailResult;
pub use snapshot::{Dispatch, DispatchCallback};
pub(crate) use store::{EventStore, ListenerOccurrence, RetiredListener, StagedListener};

/// 定义事件名称、入参及监听器的输出类型。
pub trait Event: Send + Sync + 'static {
    /// 运行时用来识别事件的名称。
    const NAME: &'static str;
    /// 传给每个回调的事件参数。
    type Args: Clone + Send + Sync + 'static;
    /// 回调产生的业务结果。
    type Output: Send + Sync + 'static;
}

/// A runtime-owned event namespace, independent of ancestor routing scopes.
/// A protocol bridge can allocate one per runtime-defined event name without
/// leaking strings or letting an unrelated event consume a once listener.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct EventNamespace {
    pub(crate) runtime_id: u64,
    pub(crate) identity: u64,
}

/// EventScope 只参与事件路由。相同父级派生出的两个 EventScope 是不同位置。
#[derive(Clone)]
pub struct EventScope(Arc<ScopeNode>);

struct ScopeNode {
    provenance: Arc<()>,
    parent: Option<EventScope>,
}

impl EventScope {
    fn root() -> Self {
        Self(Arc::new(ScopeNode {
            provenance: Arc::new(()),
            parent: None,
        }))
    }

    fn child(&self) -> Self {
        Self(Arc::new(ScopeNode {
            provenance: self.0.provenance.clone(),
            parent: Some(self.clone()),
        }))
    }

    fn same_runtime(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0.provenance, &other.0.provenance)
    }

    fn contains(&self, candidate: &Self) -> bool {
        let mut scope = Some(candidate);
        while let Some(current) = scope {
            if self == current {
                return true;
            }
            scope = current.0.parent.as_ref();
        }
        false
    }
}

impl PartialEq for EventScope {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for EventScope {}

impl std::fmt::Debug for EventScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventScope").finish_non_exhaustive()
    }
}

/// 事件选择监听器的范围。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventRouting {
    /// Dispatch without a target filter, including scoped listeners.
    Broadcast,
    /// 只选择全局监听器。
    GlobalOnly,
    /// Notify scoped listeners at the target and its ancestors, plus global listeners.
    TargetAndAncestors(EventScope),
    /// Notify scoped listeners at the target and its descendants, plus global listeners.
    Subtree(EventScope),
}

/// 控制监听器范围、顺序及调用次数的选项。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ListenerOptions {
    global: bool,
    priority: i32,
    once: bool,
    prepend: bool,
}

/// Immutable registration metadata; inspecting it never claims a callback.
#[derive(Clone, Debug)]
pub struct ListenerInfo {
    event_name: &'static str,
    registration: u64,
    owner: Option<crate::FiberId>,
    scope: Option<EventScope>,
    kind: ListenerKind,
    options: ListenerOptions,
    context: Option<crate::context::WeakContext>,
}
impl ListenerInfo {
    /// 读取监听的事件名。
    pub fn event_name(&self) -> &'static str {
        self.event_name
    }
    /// The exact derived view used to register this listener. Returns None once
    /// that view's runtime or plugin access has been released. This metadata
    /// does not keep a plugin alive or acquire permission to invoke it.
    pub fn context(&self) -> Option<crate::Context> {
        self.context.as_ref()?.upgrade()
    }
    /// 读取本次注册的唯一编号。
    pub fn registration(&self) -> u64 {
        self.registration
    }
    /// 读取注册监听的插件实例。
    pub fn owner(&self) -> Option<crate::FiberId> {
        self.owner
    }
    /// 读取注册时绑定的事件范围。
    pub fn event_scope(&self) -> Option<&EventScope> {
        self.scope.as_ref()
    }
    /// 读取回调的分发方式。
    pub fn kind(&self) -> ListenerKind {
        self.kind
    }
    /// 读取监听排序优先级。
    pub fn priority(&self) -> i32 {
        self.options.priority
    }
    /// 检查是否为一次性注册。
    pub fn is_once(&self) -> bool {
        self.options.once
    }
    /// 检查同级排序是否前置。
    pub fn is_prepend(&self) -> bool {
        self.options.prepend
    }
}

/// 筛选目标监听器时发生的错误。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SelectionError {
    /// 用户提供的选择谓词发生 panic。
    #[error("event selection predicate panicked")]
    PredicatePanicked,
}

impl ListenerOptions {
    /// 检查监听器是否至多领取一次调用。
    pub fn is_once(&self) -> bool {
        self.once
    }
    /// 检查是否跨作用域接收事件。
    pub fn is_global(&self) -> bool {
        self.global
    }
    /// 检查是否优先于同级的普通监听器。
    pub fn is_prepend(&self) -> bool {
        self.prepend
    }
    /// 读取排序使用的优先级。
    pub fn priority_value(&self) -> i32 {
        self.priority
    }
    /// 创建受当前事件作用域限制的选项。
    #[must_use]
    pub fn scoped() -> Self {
        Self::default()
    }

    /// 创建跨作用域接收事件的选项。
    #[must_use]
    pub fn global() -> Self {
        Self {
            global: true,
            ..Self::default()
        }
    }

    /// 设置监听器的排序优先级。
    #[must_use]
    pub fn priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    /// 限制为一次调用，多个快照共享领取状态。
    #[must_use]
    pub fn once(mut self) -> Self {
        self.once = true;
        self
    }

    /// Insert before previous listeners of the same integer priority.
    pub fn prepend(mut self) -> Self {
        self.prepend = true;
        self
    }
}

/// 监听回调的失败信息，可保留原始原因。
#[derive(Debug, Error)]
#[error("{0}")]
pub struct CallbackError(#[source] Box<dyn std::error::Error + Send + Sync>);

impl CallbackError {
    pub(crate) fn into_box(self) -> Box<dyn std::error::Error + Send + Sync> {
        self.0
    }
    pub(crate) fn from_box(error: Box<dyn std::error::Error + Send + Sync>) -> Self {
        Self(error)
    }
    /// 用诊断说明构造回调错误。
    pub fn new(message: impl Into<String>) -> Self {
        Self(Box::new(std::io::Error::other(message.into())))
    }

    /// 附加可由错误链追溯的底层原因。
    pub fn with_source(error: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self(Box::new(error))
    }
}

/// 带有注册位置的监听回调失败。
#[derive(Debug)]
pub struct CallbackFailure {
    /// 发生失败的注册编号。
    pub registration: u64,
    /// 回调返回的错误。
    pub error: CallbackError,
}

/// 准备或执行一次事件分发时的错误。
#[derive(Debug, Error)]
pub enum DispatchError {
    /// 执行方式与准备快照时的方式不同。
    #[error("snapshot prepared for {prepared:?}, invoked as {requested:?}")]
    WrongMode {
        /// 准备监听快照时指定的方式。
        prepared: DispatchMode,
        /// 实际执行时请求的方式。
        requested: DispatchMode,
    },
    /// 该监听器不能用于所选分发方式。
    #[error("listener {registration} ({kind:?}) cannot be invoked in {mode:?} mode")]
    UnsupportedListener {
        /// 不兼容的注册编号。
        registration: u64,
        /// 监听回调的类别。
        kind: ListenerKind,
        /// 尝试使用的分发方式。
        mode: DispatchMode,
    },
    /// 分发前的检查未通过。
    #[error("event dispatch check failed at registration {registration}")]
    Check {
        /// 拒绝本次分发的注册编号。
        registration: u64,
        /// 检查失败的原因。
        #[source]
        reason: DispatchCheckError,
    },
    /// 事件名不符合注册规则。
    #[error("invalid event name")]
    InvalidEventName,
    /// 事件视图来自其他运行时。
    #[error("scope belongs to another runtime")]
    ForeignRuntime,
    /// 同名事件已绑定到其他类型。
    #[error("event {0} is already registered with another type")]
    EventTypeConflict(&'static str),
    /// 分发序号耗尽。
    #[error("event listener registration sequence exhausted")]
    SequenceExhausted,
    /// 一个或多个监听回调失败。
    #[error("event callbacks failed")]
    Callbacks(Vec<CallbackFailure>),
    /// 分发的末端处理失败。
    #[error("waterfall terminal failed: {0}")]
    Terminal(#[source] CallbackError),
}

type EventFuture<T> = Pin<Box<dyn Future<Output = Result<T, CallbackError>> + Send + 'static>>;
/// 可借用本次事件数据、受调用生命周期约束的异步结果。
pub type ScopedEventFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, CallbackError>> + Send + 'a>>;
type Handler<E, T> =
    dyn Fn(ListenerContext, <E as Event>::Args) -> EventFuture<T> + Send + Sync + 'static;
type SyncHandler<E, T> =
    dyn Fn(ListenerContext, <E as Event>::Args) -> Result<T, CallbackError> + Send + Sync + 'static;
type AroundHandler<E> = dyn Fn(ListenerContext, <E as Event>::Args, EventNext<E>) -> EventFuture<<E as Event>::Output>
    + Send
    + Sync
    + 'static;

// Callback/observer/responder are authoring shapes, not execution strategies.
// Normalize their optional value here and retain their public classification
// on Listener for routing eligibility and registration diagnostics.
enum Role<E: Event> {
    Async(Box<Handler<E, Option<E::Output>>>),
    Sync(Box<SyncHandler<E, Option<E::Output>>>),
    Mapper(Box<Handler<E, E::Args>>),
    Around(Box<AroundHandler<E>>),
}

/// 监听器可参与的事件处理方式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ListenerKind {
    /// 异步回调。
    Callback,
    /// 同步回调。
    SyncCallback,
    /// 检查任意事件的监听注册。
    AnyListenerPolicy,
    /// 检查任意事件的分发请求。
    AnyDispatchPolicy,
    /// 检查指定事件的分发请求。
    DispatchPolicy,
    /// 异步接收通知，不提供响应值。
    Observer,
    /// 同步接收通知，不提供响应值。
    SyncObserver,
    /// 异步提供事件响应。
    Responder,
    /// 同步提供事件响应。
    SyncResponder,
    /// 变换传给下一步的参数。
    Mapper,
    /// 包围后续处理并决定是否继续。
    Around,
    /// 检查或替换监听注册。
    RegistrationPolicy,
}

/// 对带类型事件作出响应的回调。
pub struct Listener<E: Event>(Arc<Role<E>>, ListenerOptions, ListenerKind);

impl<E: Event> Clone for Listener<E> {
    fn clone(&self) -> Self {
        Self(self.0.clone(), self.1, self.2)
    }
}

impl<E: Event> Listener<E> {
    fn from_role(role: Role<E>, kind: ListenerKind) -> Self {
        Self(Arc::new(role), ListenerOptions::default(), kind)
    }

    /// Configure registration without adding another on/once entry point.
    pub fn options(mut self, options: ListenerOptions) -> Self {
        self.1 = options;
        self
    }

    pub(crate) fn registration_options(&self) -> ListenerOptions {
        self.1
    }

    fn kind(&self) -> ListenerKind {
        self.2
    }

    /// A normal asynchronous listener. The same callback participates in emit,
    /// parallel and serial; notification dispatch ignores its return value.
    pub fn new<F, Fut>(callback: F) -> Self
    where
        F: Fn(ListenerContext, E::Args) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<E::Output, CallbackError>> + Send + 'static,
    {
        Self::from_role(
            Role::Async(Box::new(move |ctx, args| {
                let future = callback(ctx, args);
                Box::pin(async move { future.await.map(Some) })
            })),
            ListenerKind::Callback,
        )
    }

    /// A normal synchronous listener, also usable with synchronous bail.
    pub fn sync<F>(callback: F) -> Self
    where
        F: Fn(ListenerContext, E::Args) -> Result<E::Output, CallbackError> + Send + Sync + 'static,
    {
        Self::from_role(
            Role::Sync(Box::new(move |ctx, args| callback(ctx, args).map(Some))),
            ListenerKind::SyncCallback,
        )
    }

    /// 构造异步通知监听器。
    pub fn observer<F, Fut>(callback: F) -> Self
    where
        F: Fn(ListenerContext, E::Args) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), CallbackError>> + Send + 'static,
    {
        Self::from_role(
            Role::Async(Box::new(move |ctx, args| {
                let future = callback(ctx, args);
                Box::pin(async move { future.await.map(|()| None) })
            })),
            ListenerKind::Observer,
        )
    }

    /// 构造同步通知监听器。
    pub fn observer_sync<F>(callback: F) -> Self
    where
        F: Fn(ListenerContext, E::Args) -> Result<(), CallbackError> + Send + Sync + 'static,
    {
        Self::from_role(
            Role::Sync(Box::new(move |ctx, args| {
                callback(ctx, args).map(|()| None)
            })),
            ListenerKind::SyncObserver,
        )
    }

    /// 构造同步响应监听器。
    pub fn responder_sync<F>(callback: F) -> Self
    where
        F: Fn(ListenerContext, E::Args) -> Result<Option<E::Output>, CallbackError>
            + Send
            + Sync
            + 'static,
    {
        Self::from_role(Role::Sync(Box::new(callback)), ListenerKind::SyncResponder)
    }

    /// 构造异步响应监听器。
    pub fn responder<F, Fut>(callback: F) -> Self
    where
        F: Fn(ListenerContext, E::Args) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Option<E::Output>, CallbackError>> + Send + 'static,
    {
        Self::from_role(
            Role::Async(Box::new(move |ctx, args| Box::pin(callback(ctx, args)))),
            ListenerKind::Responder,
        )
    }

    /// 构造变换后续参数的监听器。
    pub fn mapper<F, Fut>(callback: F) -> Self
    where
        F: Fn(ListenerContext, E::Args) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<E::Args, CallbackError>> + Send + 'static,
    {
        Self::from_role(
            Role::Mapper(Box::new(move |ctx, args| Box::pin(callback(ctx, args)))),
            ListenerKind::Mapper,
        )
    }

    /// 构造可选择是否继续传递的中间件。
    pub fn around<F>(callback: F) -> Self
    where
        F: Fn(ListenerContext, E::Args, EventNext<E>) -> EventFuture<E::Output>
            + Send
            + Sync
            + 'static,
    {
        Self::from_role(Role::Around(Box::new(callback)), ListenerKind::Around)
    }
}

/// An owned continuation. Calling it starts the downstream front immediately;
/// saving the handle or dropping a returned wait does not borrow the caller.
pub struct EventNext<E: Event> {
    callback: Arc<dyn Fn(E::Args) -> EventFuture<E::Output> + Send + Sync>,
    executor: crate::microtask::Microtasks,
}

impl<E: Event> Clone for EventNext<E> {
    fn clone(&self) -> Self {
        Self {
            callback: self.callback.clone(),
            executor: self.executor.clone(),
        }
    }
}

impl<E: Event> EventNext<E> {
    pub(crate) fn new(
        executor: crate::microtask::Microtasks,
        callback: impl Fn(E::Args) -> EventFuture<E::Output> + Send + Sync + 'static,
    ) -> Self {
        Self {
            callback: Arc::new(callback),
            executor,
        }
    }

    /// 启动剩余处理并返回等待结果的 Future。多个副本共享游标，丢弃等待不会撤回已启动的调用。
    pub fn run(
        &self,
        args: E::Args,
    ) -> impl Future<Output = Result<E::Output, CallbackError>> + Send + 'static + use<E> {
        let call = crate::execution::start(&self.executor, (self.callback)(args));
        async move {
            call.await
                .map_err(|error| CallbackError::new(format!("next operation stopped: {error}")))?
        }
    }
}

/// 本次监听的身份、发送方视图和取消信号。
#[derive(Clone)]
pub struct ListenerContext {
    occurrence: ListenerOccurrence,
    generation: Option<GenerationCancellation>,
    caller: Option<Arc<crate::Context>>,
    registration: Option<crate::context::WeakContext>,
}

impl ListenerContext {
    /// The view which started this dispatch, including its typed extensions.
    /// Keeping it does not keep a callback claim or plugin generation alive.
    pub fn caller_context(&self) -> Option<&crate::Context> {
        self.caller.as_deref()
    }
    /// The exact view used to register the callback. It retains the original
    /// plugin's access checks even when the callback context is saved.
    pub fn registration_context(&self) -> Option<crate::Context> {
        self.registration.as_ref()?.upgrade()
    }
    /// 检查本次注册或所属插件是否已取消。
    pub fn is_cancelled(&self) -> bool {
        self.occurrence.is_cancelled()
            || self
                .generation
                .as_ref()
                .is_some_and(GenerationCancellation::is_cancelled)
    }

    /// 等待监听注册或所属插件取消。
    pub async fn cancelled(&self) {
        match &self.generation {
            Some(generation) => {
                tokio::select! {
                    () = self.occurrence.cancelled() => {},
                    () = generation.cancelled() => {},
                }
            }
            None => self.occurrence.cancelled().await,
        }
    }
}

#[cfg(test)]
#[path = "../tests/unit/event/tests.rs"]
mod tests;
