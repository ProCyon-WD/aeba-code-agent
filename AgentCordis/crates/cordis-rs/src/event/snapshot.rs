//! Bound callbacks: selection and owner retention happen before publication.
use super::SyncInvocation;
use super::dispatch::{
    Invocation, contain_panic, filter_entries, filter_response, is_sync, report,
};
use super::{
    CallbackError, CallbackFailure, DispatchError, DispatchMode, Event, EventDispatch, EventNext,
    ListenerInfo, ListenerKind,
};
use crate::{BailResult, BailValue};
use futures_util::future::join_all;
use std::{
    collections::VecDeque,
    future::Future,
    sync::{Arc, Mutex},
};

/// A checked, bound callback snapshot, the typed counterpart of events.dispatch.
/// Dropping it abandons uncalled callbacks without consuming once. Keep snapshots
/// short-lived: waiting for a captured owner's retirement would wait on yourself.
pub struct Dispatch<E: Event> {
    entries: Vec<Invocation<E>>,
    args: E::Args,
    mode: DispatchMode,
    context: crate::Context,
}

/// One bound callback. Calling consumes the handle; dropping an uncalled handle
/// releases its provider without consuming a once registration.
pub struct DispatchCallback<E: Event> {
    bound: Invocation<E>,
    args: Arc<E::Args>,
    mode: DispatchMode,
    queue: crate::microtask::Microtasks,
}

impl<E: Event> DispatchCallback<E> {
    /// 获取该回调在分发快照中的注册信息。
    pub fn info(&self) -> ListenerInfo {
        self.bound.entry.raw.info()
    }

    /// Start this callback now. Dropping the returned wait does not cancel it.
    /// None denotes an observer or a responder that supplied no value.
    /// Mapper and middleware roles require waterfall; rejection leaves once intact.
    pub fn call(
        self,
    ) -> impl Future<Output = Result<Option<E::Output>, CallbackFailure>> + Send + 'static {
        let registration = self.info().registration();
        let queue = self.queue.clone();
        let call = crate::execution::start(&queue, async move {
            let result = self.bound.call(&self.args, self.mode).await;
            crate::microtask::checkpoint().await;
            result
        });
        async move {
            call.await.map_err(|error| CallbackFailure {
                registration,
                error: CallbackError::new(format!("event callback stopped: {error}")),
            })?
        }
    }
}

impl<E: Event> IntoIterator for Dispatch<E> {
    type Item = DispatchCallback<E>;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.into_callbacks().into_iter()
    }
}

impl<E: Event> Dispatch<E> {
    /// Return callbacks in dispatch order. Each callback retains its exact
    /// registration, caller and checked arguments until called or dropped.
    pub fn into_callbacks(self) -> Vec<DispatchCallback<E>> {
        let args = Arc::new(self.args);
        let queue = self.context.inner().microtasks.clone();
        self.entries
            .into_iter()
            .map(|bound| DispatchCallback {
                bound,
                args: args.clone(),
                mode: self.mode,
                queue: queue.clone(),
            })
            .collect()
    }

    pub(crate) fn into_sync_callbacks(self) -> Vec<SyncInvocation<E>> {
        self.entries
            .into_iter()
            .map(|bound| {
                Box::new(move |args| {
                    bound
                        .sync_call(&args, DispatchMode::Bail)
                        .map_err(|failure| DispatchError::Callbacks(vec![failure]))
                }) as SyncInvocation<E>
            })
            .collect()
    }
    pub(crate) fn bind(
        selection: EventDispatch<E>,
        args: E::Args,
        mode: DispatchMode,
        context: crate::Context,
    ) -> Self {
        let entries = selection
            .0
            .iter()
            .filter_map(|entry| entry.retain(selection.caller()))
            .collect();
        Self {
            entries,
            args,
            mode,
            context,
        }
    }

    /// 查看本次快照选中的监听器。
    pub fn listeners(&self) -> impl ExactSizeIterator<Item = ListenerInfo> + '_ {
        self.entries.iter().map(|bound| bound.entry.raw.info())
    }
    /// 读取快照内的监听数量。
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    /// 判断是否没有选中监听器。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    /// Arguments after dispatch checks, before any captured callback executes.
    pub fn args(&self) -> &E::Args {
        &self.args
    }

    /// Filter captured registrations outside framework locks. Rejected callbacks
    /// release their retention immediately and do not consume once.
    pub fn filter(
        mut self,
        mut predicate: impl FnMut(&ListenerInfo) -> bool,
    ) -> Result<Self, super::SelectionError> {
        self.entries = filter_entries(
            self.entries,
            |bound| bound.entry.raw.info(),
            &mut predicate,
            std::convert::identity,
        )?;
        Ok(self)
    }

    fn check_mode(&self, expected: DispatchMode) -> Result<(), DispatchError> {
        if self.mode == expected {
            Ok(())
        } else {
            Err(DispatchError::WrongMode {
                prepared: self.mode,
                requested: expected,
            })
        }
    }

    /// Synchronous callbacks run before return; async prefixes are polled now
    /// and suspended tails continue on the originating runtime.
    pub fn emit(self) -> Result<(), DispatchError> {
        // 只在监听失败时取日志对象，正常派发不经过服务目录。
        let context = self.context.clone();
        self.emit_inner(false, move |failure| {
            context.named_logger("cordis.events").warn(format!(
                "event {} listener {} failed: {}",
                E::NAME,
                failure.registration,
                failure.error
            ));
        })
    }

    /// Notification helper for domains that isolate each listener's failure.
    /// Ordinary emit retains synchronous fail-fast behavior.
    pub fn emit_contained(
        self,
        failed: impl Fn(CallbackFailure) + Send + Sync + 'static,
    ) -> Result<(), DispatchError> {
        self.emit_inner(true, failed)
    }

    fn emit_inner(
        self,
        contained: bool,
        failed: impl Fn(CallbackFailure) + Send + Sync + 'static,
    ) -> Result<(), DispatchError> {
        let _turn = self.context.inner().microtasks.enter();
        self.check_mode(DispatchMode::Emit)?;
        let failed: Arc<dyn Fn(CallbackFailure) + Send + Sync> = Arc::new(move |failure| {
            let _ = contain_panic(|| failed(failure));
        });
        let args = Arc::new(self.args);
        for bound in self.entries {
            let registration = bound.entry.raw.sequence();
            if is_sync(bound.entry.raw.kind) {
                let result = bound
                    .sync_call(&args, DispatchMode::Emit)
                    .and_then(|value| discard(value, registration));
                if let Err(failure) = result {
                    if !contained {
                        return Err(DispatchError::Callbacks(vec![failure]));
                    }
                    failed(failure);
                }
            } else if matches!(
                bound.entry.raw.kind,
                ListenerKind::Callback | ListenerKind::Observer | ListenerKind::Responder
            ) {
                let args = args.clone();
                let failed = failed.clone();
                let future = crate::execution::detached(async move {
                    let result = bound
                        .call(&args, DispatchMode::Emit)
                        .await
                        .and_then(|value| discard(value, registration));
                    crate::microtask::checkpoint().await;
                    if let Err(failure) = result {
                        failed(failure);
                    }
                });
                let _call = crate::execution::start(&self.context.inner().microtasks, future);
            } else {
                return Err(bound.unsupported(DispatchMode::Emit));
            }
        }
        Ok(())
    }

    /// 并发调用快照中的监听器并等待完成。
    pub fn parallel(self) -> impl Future<Output = Result<(), DispatchError>> + Send + 'static {
        let executor = self.context.inner().microtasks.clone();
        started(crate::execution::start(&executor, self.parallel_inner()))
    }

    async fn parallel_inner(self) -> Result<(), DispatchError> {
        self.check_mode(DispatchMode::Parallel)?;
        let results = join_all(self.entries.into_iter().map(|bound| {
            let registration = bound.entry.raw.sequence();
            let args = &self.args;
            async move {
                let result = bound.call(args, DispatchMode::Parallel).await;
                crate::microtask::checkpoint().await;
                result.and_then(|value| discard(value, registration))
            }
        }))
        .await;
        crate::microtask::checkpoint().await;
        report(results.into_iter().filter_map(Result::err).collect())
    }

    /// Concurrently collect supplied values in dispatch order, without cloning
    /// them. Emit and Parallel captures support this notification fan-out.
    /// All callbacks settle before errors are returned; observers supply no row.
    pub fn collect(
        self,
    ) -> impl Future<Output = Result<Vec<E::Output>, DispatchError>> + Send + 'static {
        let queue = self.context.inner().microtasks.clone();
        started(crate::execution::start(&queue, self.collect_inner()))
    }

    async fn collect_inner(self) -> Result<Vec<E::Output>, DispatchError> {
        if !matches!(self.mode, DispatchMode::Emit | DispatchMode::Parallel) {
            return Err(DispatchError::WrongMode {
                prepared: self.mode,
                requested: DispatchMode::Parallel,
            });
        }
        let mode = self.mode;
        let results = join_all(self.entries.into_iter().map(|bound| {
            let registration = bound.entry.raw.sequence();
            let args = &self.args;
            async move {
                let result = bound.call(args, mode).await;
                crate::microtask::checkpoint().await;
                (registration, result)
            }
        }))
        .await;
        crate::microtask::checkpoint().await;
        if results.iter().any(|(_, result)| result.is_err()) {
            let failures = results
                .into_iter()
                .filter_map(|(registration, result)| match result {
                    Err(failure) => Some(failure),
                    Ok(value) => discard(value, registration).err(),
                })
                .collect();
            return Err(DispatchError::Callbacks(failures));
        }
        Ok(results
            .into_iter()
            .filter_map(|(_, result)| result.ok().flatten())
            .collect())
    }

    /// 逐个调用监听器，遇到中止值时返回。
    pub fn serial(
        self,
    ) -> impl Future<Output = Result<Option<E::Output>, DispatchError>> + Send + 'static
    where
        E::Output: BailValue,
    {
        let executor = self.context.inner().microtasks.clone();
        started(crate::execution::start(&executor, self.serial_inner()))
    }

    async fn serial_inner(self) -> Result<Option<E::Output>, DispatchError>
    where
        E::Output: BailValue,
    {
        self.check_mode(DispatchMode::Serial)?;
        let token = Arc::new(());
        let node = crate::wait_graph::WaitNode::Task(Arc::as_ptr(&token) as usize);
        let mut entries = self.entries;
        for bound in &mut entries {
            bound.retain_until(node);
        }
        let parent =
            crate::wait_graph::WaitEdge::mandatory(crate::wait_graph::WaitNode::current(), node);
        crate::execution::in_node(node, async move {
            let (_token, _parent) = (token, parent);
            for bound in entries {
                let value = bound
                    .call(&self.args, DispatchMode::Serial)
                    .await
                    .map_err(|failure| DispatchError::Callbacks(vec![failure]))?;
                crate::microtask::checkpoint().await;
                if let Some(value) = value
                    && let Some(value) = filter_response(value, &BailValue::is_bailed)
                        .map_err(DispatchError::Terminal)?
                {
                    return Ok(Some(value));
                }
            }
            Ok(None)
        })
        .await
    }

    /// Return the first synchronous value or Promise, without awaiting it.
    pub fn bail(self) -> Result<BailResult<E::Output>, DispatchError>
    where
        E::Output: BailValue,
    {
        let _turn = self.context.inner().microtasks.enter();
        self.check_mode(DispatchMode::Bail)?;
        for bound in self.entries {
            if matches!(
                bound.entry.raw.kind,
                ListenerKind::Callback | ListenerKind::Observer | ListenerKind::Responder
            ) {
                let args = self.args.clone();
                let future = async move {
                    bound
                        .call(&args, DispatchMode::Bail)
                        .await
                        .map_err(|failure| DispatchError::Callbacks(vec![failure]))
                };
                return Ok(BailResult::Promise(Box::pin(started(
                    crate::execution::start(&self.context.inner().microtasks, future),
                ))));
            }
            if !matches!(
                bound.entry.raw.kind,
                ListenerKind::SyncCallback
                    | ListenerKind::SyncObserver
                    | ListenerKind::SyncResponder
            ) {
                return Err(bound.unsupported(DispatchMode::Bail));
            }
            let value = bound
                .sync_call(&self.args, DispatchMode::Bail)
                .map_err(|failure| DispatchError::Callbacks(vec![failure]))?;
            if let Some(value) = value
                && let Some(value) = filter_response(value, &BailValue::is_bailed)
                    .map_err(DispatchError::Terminal)?
            {
                return Ok(BailResult::Value(Some(value)));
            }
        }
        Ok(BailResult::Value(None))
    }

    /// 沿中间件链传递参数并执行末端处理。
    pub fn waterfall<F, Fut>(
        self,
        terminal: F,
    ) -> impl Future<Output = Result<E::Output, DispatchError>> + Send + 'static
    where
        F: Fn(E::Args) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<E::Output, CallbackError>> + Send + 'static,
    {
        let executor = self.context.inner().microtasks.clone();
        started(crate::execution::start(
            &executor,
            self.waterfall_inner(terminal),
        ))
    }

    async fn waterfall_inner<F, Fut>(self, terminal: F) -> Result<E::Output, DispatchError>
    where
        F: Fn(E::Args) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<E::Output, CallbackError>> + Send + 'static,
    {
        self.check_mode(DispatchMode::Waterfall)?;
        let node = crate::wait_graph::WaitNode::dispatch();
        let mut entries = self.entries;
        for bound in &mut entries {
            bound.retain_until(node);
        }
        let parent =
            crate::wait_graph::WaitEdge::mandatory(crate::wait_graph::WaitNode::current(), node);
        let chain = Arc::new(Chain {
            entries: Mutex::new(entries.into()),
            terminal: Box::new(move |args| Box::pin(terminal(args))),
            executor: self.context.inner().microtasks.clone(),
            _parent: parent,
        });
        crate::execution::in_node(node, waterfall(chain, self.args))
            .await
            .map_err(DispatchError::Terminal)
    }
}

fn discard<T>(value: Option<T>, registration: u64) -> Result<(), CallbackFailure> {
    contain_panic(|| drop(value)).map_err(|error| CallbackFailure {
        registration,
        error,
    })
}

type Terminal<E> =
    Box<dyn Fn(<E as Event>::Args) -> super::EventFuture<<E as Event>::Output> + Send + Sync>;
struct Chain<E: Event> {
    entries: Mutex<VecDeque<Invocation<E>>>,
    terminal: Terminal<E>,
    executor: crate::microtask::Microtasks,
    _parent: crate::wait_graph::WaitEdge,
}
fn waterfall<E: Event>(chain: Arc<Chain<E>>, mut args: E::Args) -> super::EventFuture<E::Output> {
    Box::pin(async move {
        loop {
            let bound = chain.entries.lock().unwrap().pop_front();
            let Some(mut bound) = bound else {
                break;
            };
            match bound.entry.raw.kind {
                ListenerKind::Around => {
                    let downstream = chain.clone();
                    let next = EventNext::new(chain.executor.clone(), move |args| {
                        waterfall(downstream.clone(), args)
                    });
                    return bound.around(args, next).await;
                }
                ListenerKind::Mapper => {
                    args = bound.map_args(args).await?;
                }
                _ => {
                    return bound
                        .call(&args, DispatchMode::Waterfall)
                        .await
                        .map_err(|failure| failure.error)?
                        .ok_or_else(|| {
                            CallbackError::new("waterfall listener returned no typed value; use Listener::new/sync with an Option output")
                        });
                }
            }
        }
        super::dispatch::in_callback(None, || (chain.terminal)(args)).await
    })
}

async fn started<T>(
    call: impl Future<Output = Result<Result<T, DispatchError>, crate::microtask::Stopped>>,
) -> Result<T, DispatchError> {
    call.await.map_err(|error| {
        DispatchError::Terminal(CallbackError::new(format!(
            "event operation stopped: {error}"
        )))
    })?
}
