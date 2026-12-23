//! Registration checks can change the callback/options before anything is stored.
use super::{CallbackError, Event, Listener, ListenerKind, ListenerOptions};
use crate::{Context, EventRouting};
use std::sync::Arc;

mod any;
pub(crate) use any::{AnyDispatchEvent, AnyListenerEvent};
pub use any::{
    AnyDispatchRequest, AnyListenerRegistration, DispatchArgumentError, ListenerReplacementError,
};

/// 注册拦截器收到的待注册监听器。
pub struct ListenerRegistration<E: Event> {
    owner: crate::PluginRunContext,
    seal: Arc<()>,
    context: Context,
    listener: Listener<E>,
    options: ListenerOptions,
    takeover: Option<crate::EffectHandle>,
}
impl<E: Event> ListenerRegistration<E> {
    pub(crate) fn new(
        owner: crate::PluginRunContext,
        listener: Listener<E>,
        options: ListenerOptions,
    ) -> Self {
        Self {
            context: owner.context().clone(),
            owner,
            seal: Arc::new(()),
            listener,
            options,
            takeover: None,
        }
    }
    /// 读取提交注册时的上下文。
    pub fn context(&self) -> &Context {
        &self.context
    }
    /// 读取注册的所属插件。
    pub fn owner(&self) -> &crate::PluginRunContext {
        &self.owner
    }
    pub(crate) fn seal(&self) -> Arc<()> {
        self.seal.clone()
    }
    /// 读取待注册的回调。
    pub fn listener(&self) -> &Listener<E> {
        &self.listener
    }
    /// 读取回调类型。
    pub fn kind(&self) -> ListenerKind {
        self.listener.kind()
    }
    /// 读取本次注册的选项。
    pub fn options(&self) -> ListenerOptions {
        self.options
    }
    /// 在保留注册归属的前提下替换回调。
    pub fn with_listener(mut self, listener: Listener<E>) -> Self {
        self.listener = listener;
        self
    }
    /// 用新选项替换本次注册的选项。
    pub fn with_options(mut self, options: ListenerOptions) -> Self {
        self.options = options;
        self
    }
    /// Stop registration checks and return this disposer instead of registering
    /// the original listener, matching TS internal/listener's bail contract.
    pub fn takeover(mut self, disposer: crate::EffectHandle) -> Self {
        self.takeover = Some(disposer);
        self
    }
    /// 在原监听外增加一层同步处理。
    pub fn wrap(
        mut self,
        interceptor: impl Fn(crate::ListenerCall) -> Result<crate::ListenerResult, CallbackError>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.listener = self.listener.intercepted(Arc::new(interceptor));
        self
    }
    /// 在原监听外增加一层异步处理。
    pub fn wrap_async<F, Fut>(mut self, interceptor: F) -> Self
    where
        F: Fn(crate::ListenerCall) -> Fut + Send + Sync + 'static,
        Fut: std::future::Future<Output = Result<crate::ListenerResult, CallbackError>>
            + Send
            + 'static,
    {
        self.listener = self.listener.intercepted_async(Arc::new(move |call| {
            Ok(crate::ListenerResult::Pending(Box::pin(interceptor(call))))
        }));
        self
    }
    pub(crate) fn take_disposer(&mut self) -> Option<crate::EffectHandle> {
        self.takeover.take()
    }
    pub(crate) fn into_parts(self) -> (Listener<E>, ListenerOptions) {
        (self.listener, self.options)
    }
}

/// 监听器注册检查未通过的原因。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ListenerRegistrationError {
    /// 检查器返回了其他注册请求。
    #[error("listener check returned a different registration request")]
    WrongRequest,
    /// 注册被策略明确拒绝。
    #[error("listener registration was rejected")]
    Rejected(#[source] CallbackError),
    /// 注册检查器发生 panic。
    #[error("listener registration check panicked")]
    Panicked,
    /// 同一注册检查递归进入。
    #[error("listener registration check recursively invoked itself")]
    Recursive,
}

// All checks use one callback representation; request types keep routing metadata
// and result validation distinct without repeating registration machinery.
type Check<R> = dyn Fn(R) -> Result<R, CallbackError> + Send + Sync;
pub(crate) struct Policy<R>(Arc<Check<R>>);
impl<R> Clone for Policy<R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}
impl<R> Policy<R> {
    pub(crate) fn new(
        check: impl Fn(R) -> Result<R, CallbackError> + Send + Sync + 'static,
    ) -> Self {
        Self(Arc::new(check))
    }
    pub(crate) fn run(&self, request: R) -> Result<R, CallbackError> {
        (self.0)(request)
    }
}
pub(crate) trait PolicyRequest: Send + Sync + 'static {
    type Event: Event;
    const KIND: ListenerKind;
}
impl<E: Event> PolicyRequest for ListenerRegistration<E> {
    type Event = E;
    const KIND: ListenerKind = ListenerKind::RegistrationPolicy;
}
impl<E: Event> PolicyRequest for DispatchRequest<E> {
    type Event = E;
    const KIND: ListenerKind = ListenerKind::DispatchPolicy;
}
impl PolicyRequest for AnyListenerRegistration {
    type Event = AnyListenerEvent;
    const KIND: ListenerKind = ListenerKind::AnyListenerPolicy;
}
impl PolicyRequest for AnyDispatchRequest {
    type Event = AnyDispatchEvent;
    const KIND: ListenerKind = ListenerKind::AnyDispatchPolicy;
}
pub(crate) type ListenerPolicy<E> = Policy<ListenerRegistration<E>>;
pub(crate) type DispatchPolicy<E> = Policy<DispatchRequest<E>>;
pub(crate) type AnyListenerPolicy = Policy<AnyListenerRegistration>;
pub(crate) type AnyDispatchPolicy = Policy<AnyDispatchRequest>;

/// 执行监听快照时使用的分发策略。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DispatchMode {
    /// 发送事件通知。
    Emit,
    /// 并发等待监听结果。
    Parallel,
    /// 按序等待，遇到中止值时返回。
    Serial,
    /// 检查可立即中止的监听结果。
    Bail,
    /// 逐个完成通知。
    NotifySerial,
    /// 逐次变换并传递事件参数。
    Waterfall,
}

/// A check can replace arguments, but cannot change caller identity or routing.
pub struct DispatchRequest<E: Event> {
    seal: Arc<()>,
    context: Context,
    routing: EventRouting,
    mode: DispatchMode,
    args: E::Args,
}
impl<E: Event> DispatchRequest<E> {
    pub(crate) fn new(
        context: Context,
        routing: EventRouting,
        mode: DispatchMode,
        args: E::Args,
    ) -> Self {
        Self {
            seal: Arc::new(()),
            context,
            routing,
            mode,
            args,
        }
    }
    /// 获取发起分发的视图。
    pub fn context(&self) -> &Context {
        &self.context
    }
    pub(crate) fn seal(&self) -> Arc<()> {
        self.seal.clone()
    }
    /// 读取监听器的选择范围。
    pub fn routing(&self) -> &EventRouting {
        &self.routing
    }
    /// 读取调用采用的分发策略。
    pub fn mode(&self) -> DispatchMode {
        self.mode
    }
    /// 读取待分发的事件参数。
    pub fn args(&self) -> &E::Args {
        &self.args
    }
    /// 替换参数并保留本次请求身份。
    pub fn with_args(mut self, args: E::Args) -> Self {
        self.args = args;
        self
    }
    pub(crate) fn into_args(self) -> E::Args {
        self.args
    }
}

/// 事件进入监听器之前可能遇到的检查错误。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DispatchCheckError {
    /// 返回的请求不属于本次分发。
    #[error("dispatch check returned a different request")]
    WrongRequest,
    /// 策略拒绝分发。
    #[error("event dispatch was rejected")]
    Rejected(#[source] CallbackError),
    /// 分发检查器发生 panic。
    #[error("event dispatch check panicked")]
    Panicked,
    /// 同一分发检查递归进入。
    #[error("event dispatch check recursively invoked itself")]
    Recursive,
}

pub(crate) struct DispatchChecks<E: Event> {
    pub(crate) context: Arc<Context>,
    routing: EventRouting,
    policies: Vec<Arc<super::store::RawListener>>,
    event: std::marker::PhantomData<fn() -> E>,
}
impl<E: Event> Clone for DispatchChecks<E> {
    fn clone(&self) -> Self {
        Self {
            context: self.context.clone(),
            routing: self.routing.clone(),
            policies: self.policies.clone(),
            event: std::marker::PhantomData,
        }
    }
}
impl<E: Event> DispatchChecks<E> {
    pub(crate) fn new(
        context: Context,
        routing: EventRouting,
        policies: Vec<Arc<super::store::RawListener>>,
    ) -> Self {
        Self {
            context: Arc::new(context),
            routing,
            policies,
            event: std::marker::PhantomData,
        }
    }
    pub(crate) fn run(
        &self,
        mode: DispatchMode,
        args: E::Args,
    ) -> Result<E::Args, super::DispatchError> {
        if self.policies.is_empty() {
            return Ok(args);
        }
        let mut request =
            DispatchRequest::<E>::new((*self.context).clone(), self.routing.clone(), mode, args);
        for policy in &self.policies {
            let checked = if policy.kind == ListenerKind::AnyDispatchPolicy {
                policy
                    .check_any_dispatch(AnyDispatchRequest::from_typed(request))
                    .and_then(AnyDispatchRequest::into_typed::<E>)
            } else {
                policy.check_dispatch(request)
            };
            request = checked.map_err(|reason| super::DispatchError::Check {
                registration: policy.sequence(),
                reason,
            })?;
        }
        Ok(request.into_args())
    }
    pub(crate) fn clear(&mut self) {
        self.policies.clear();
    }
}
