//! 扩展框架调用隔离单元里的插件（如 cordis-js 插件）时，插件调用、单元日志与单元回调都挂在
//! 调用方的 trace 上。
//!
//! 宿主安装操作 sink 与 trace context 编解码，在请求入口经 OperationAuthority 设好轮次操作。
//! 扩展框架的内核侧是普通插件，不持有 OperationAuthority：它以自己的身份、在调用方的当前操作下
//! 建插件调用操作，把 trace context 写进发往单元的消息（单元适配器据此给插件日志带上
//! traceId 与 spanId）；单元经 service/call 回调内核服务时，沿用这次插件调用的 Context。
use cordis_rs::{
    Context, InjectSpec, InvocableService, Logger, OperationContext, OperationId, OperationOutcome,
    OperationSink, OperationStart, PluginRunContext, PreparedPlugin, Runtime, Service,
    TraceContextCodec, TraceFlags, TraceHeaders, TraceId, sdk::FunctionPlugin,
};
use std::{
    convert::Infallible,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

const TRACE: [u8; 16] = [7; 16];

fn operation(id: u64) -> OperationContext {
    OperationContext::new(
        TraceId::from_bytes(TRACE).unwrap(),
        OperationId::new(id).unwrap(),
        TraceFlags::SAMPLED,
    )
}

/// 创建请求：操作类型、创建方 Fiber、发起方操作、是否脱离。
type Started = (String, Option<cordis_rs::FiberId>, Option<u64>, bool);

/// 宿主的操作 sink：记下创建请求与结束结果，新操作沿用发起方的 trace。
#[derive(Default)]
struct Sink {
    next: AtomicU64,
    started: Mutex<Vec<Started>>,
    ended: Mutex<Vec<(u64, OperationOutcome)>>,
}
impl OperationSink for Sink {
    fn start(&self, start: &OperationStart<'_>) -> Option<OperationContext> {
        self.started.lock().unwrap().push((
            start.kind.to_owned(),
            start.fiber_id,
            start.initiator.map(|parent| parent.operation_id().get()),
            start.detached,
        ));
        Some(operation(100 + self.next.fetch_add(1, Ordering::Relaxed)))
    }
    fn end(&self, operation: &OperationContext, outcome: OperationOutcome) {
        self.ended
            .lock()
            .unwrap()
            .push((operation.operation_id().get(), outcome));
    }
}

struct W3c;
impl TraceContextCodec for W3c {
    fn encode(&self, operation: &OperationContext) -> TraceHeaders {
        TraceHeaders {
            traceparent: format!(
                "00-{}-{}-{:02x}",
                operation.trace_id(),
                operation.operation_id(),
                operation.trace_flags().bits()
            ),
            tracestate: operation.trace_state().map(str::to_owned),
        }
    }
    fn decode(&self, _: &str, _: Option<&str>) -> Option<OperationContext> {
        None
    }
}

/// 内核服务，单元经 service/call 回调它。
struct Tools {
    logger: Logger,
}
impl Service for Tools {
    const NAME: &'static str = "unit.tools";
}
impl InvocableService for Tools {
    type Args = ();
    type Output = ();
    async fn invoke(&self, caller: Context, _: ()) {
        self.logger.with_operation_of(&caller).info("tool ran");
    }
}

/// 扩展框架的内核侧：把调用转给单元里的插件。
struct UnitDispatch {
    context: Context,
}
impl Service for UnitDispatch {
    const NAME: &'static str = "unit.dispatch";
}
impl InvocableService for UnitDispatch {
    type Args = ();
    type Output = Option<TraceHeaders>;
    async fn invoke(&self, caller: Context, _: ()) -> Option<TraceHeaders> {
        let call = self.context.start_operation_of(&caller, "plugin.call");
        // 发往单元的消息带上 trace 字段。
        let headers = call.context().trace_headers();
        call.context().logger().info("dispatched to unit");
        // 单元回调内核服务：沿用这次插件调用的 Context。
        call.context()
            .get::<Tools>()
            .unwrap()
            .invoke(())
            .await
            .unwrap();
        call.finish(OperationOutcome::Completed);
        headers
    }
}

#[tokio::test]
async fn a_unit_plugin_call_and_its_callbacks_join_the_callers_trace() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let sink = Arc::new(Sink::default());
    runtime.install_operation_sink(sink.clone()).unwrap();
    runtime.install_trace_codec(Arc::new(W3c)).unwrap();

    let tools = FunctionPlugin::new("tools", |ctx: PluginRunContext, _: Arc<()>| async move {
        ctx.provide(Arc::new(Tools {
            logger: ctx.logger(),
        }))
        .unwrap();
        Ok::<_, Infallible>(())
    });
    let tools = runtime
        .context()
        .spawn(PreparedPlugin::prepare(tools, ()).unwrap())
        .await
        .unwrap();
    let bridge = FunctionPlugin::new("bridge", |ctx: PluginRunContext, _: Arc<()>| async move {
        ctx.provide(Arc::new(UnitDispatch {
            context: ctx.context().clone(),
        }))
        .unwrap();
        Ok::<_, Infallible>(())
    })
    .inject(InjectSpec::none().require::<Tools>());
    let bridge = runtime
        .context()
        .spawn(PreparedPlugin::prepare(bridge, ()).unwrap())
        .await
        .unwrap();

    // 宿主在请求入口设好轮次操作。
    let root = runtime.context();
    let turn = runtime.operation_authority().enter(&root, operation(1));
    let headers = turn
        .get::<UnitDispatch>()
        .unwrap()
        .invoke(())
        .await
        .unwrap()
        .unwrap();

    assert_eq!(
        *sink.started.lock().unwrap(),
        [("plugin.call".to_owned(), Some(bridge.id()), Some(1), false)]
    );
    assert_eq!(
        *sink.ended.lock().unwrap(),
        [(100, OperationOutcome::Completed)]
    );
    assert_eq!(
        headers.traceparent,
        "00-07070707070707070707070707070707-0000000000000064-01"
    );
    let records = root.logger_service().buffer();
    let logs: Vec<_> = records
        .iter()
        .map(|record| {
            (
                record.name.to_string(),
                record.fiber_id,
                record.operation.as_ref().map(|op| op.operation_id().get()),
            )
        })
        .filter(|(name, ..)| name == "bridge" || name == "tools")
        .collect();
    assert_eq!(
        logs,
        [
            ("bridge".to_owned(), Some(bridge.id()), Some(100)),
            ("tools".to_owned(), Some(tools.id()), Some(100)),
        ]
    );
}

struct LegacyService(PluginRunContext);
impl Service for LegacyService {
    const NAME: &'static str = "test.legacy-service";
}
impl InvocableService for LegacyService {
    type Args = Arc<Mutex<Vec<&'static str>>>;
    type Output = ();
    async fn invoke(&self, caller: Context, released: Self::Args) {
        let trace: cordis_rs::TraceContext = self.0.callback_context(&caller);
        let execution = self.0.execution_context(&caller);
        assert_eq!(trace.caller().view().owner(), caller.view().owner());
        assert_eq!(trace.definition().view().owner(), self.0.view().owner());
        assert_eq!(execution.view().owner(), trace.definition().view().owner());
        assert_eq!(execution.current_operation(), caller.current_operation());
        for (label, group) in [
            ("caller", trace.new_resource_group("contribution").unwrap()),
            ("provider", execution.new_resource_group("handler").unwrap()),
        ] {
            let released = released.clone();
            group
                .defer("release", move || async move {
                    released.lock().unwrap().push(label);
                    Ok::<_, Infallible>(())
                })
                .unwrap();
        }
    }
}

#[tokio::test]
async fn legacy_callback_resources_are_cleaned_when_the_caller_exits() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let provider = root
        .plugin(
            FunctionPlugin::new("provider", |ctx: PluginRunContext, _: Arc<()>| async move {
                ctx.provide(Arc::new(LegacyService(ctx.clone()))).unwrap();
                Ok::<_, Infallible>(())
            }),
            (),
        )
        .await
        .unwrap();
    let released = Arc::new(Mutex::new(Vec::new()));
    let observed = released.clone();
    let authority = runtime.operation_authority();
    let client = root
        .plugin(
            FunctionPlugin::new("client", move |ctx: PluginRunContext, _: Arc<()>| {
                let request = authority.enter(ctx.context(), operation(42));
                let observed = observed.clone();
                async move {
                    request
                        .get::<LegacyService>()
                        .unwrap()
                        .invoke(observed)
                        .await
                        .unwrap();
                    Ok::<_, Infallible>(())
                }
            })
            .inject(InjectSpec::none().require::<LegacyService>()),
            (),
        )
        .await
        .unwrap();
    assert!(released.lock().unwrap().is_empty());
    client.dispose().await.unwrap();
    assert_eq!(*released.lock().unwrap(), ["caller"]);
    provider.dispose().await.unwrap();
    assert_eq!(*released.lock().unwrap(), ["caller", "provider"]);
}

struct Provider(cordis_rs::ProviderBinding<Self>);
impl Service for Provider {
    const NAME: &'static str = "test.provider";
}
impl cordis_rs::ProviderService for Provider {
    type Args = Arc<AtomicU64>;
    type Output = ();
    fn provider(&self) -> &cordis_rs::ProviderBinding<Self> {
        &self.0
    }
    async fn handle(&self, ctx: cordis_rs::CallbackContext, cleaned: Self::Args) {
        assert!(ctx.get::<Tools>().is_ok());
        assert!(matches!(
            ctx.caller().get::<Tools>(),
            Err(cordis_rs::ServiceLookupError::Undeclared { .. })
        ));
        assert_eq!(ctx.current_operation(), Some(&operation(42)));
        assert_eq!(ctx.caller().current_operation(), ctx.current_operation());
        assert_ne!(ctx.view().owner(), ctx.caller().view().owner());
        ctx.named_logger("service-handler").info("handled");
        ctx.new_resource_group("handler")
            .unwrap()
            .defer("release", move || async move {
                cleaned.fetch_add(1, Ordering::Relaxed);
                Ok::<_, Infallible>(())
            })
            .unwrap();
    }
}

async fn publish_provider(context: &Context) -> cordis_rs::FiberHandle {
    context
        .plugin(
            FunctionPlugin::new(
                "bound-provider",
                |ctx: PluginRunContext, _: Arc<()>| async move {
                    ctx.provide(Arc::new(Provider(cordis_rs::ProviderBinding::new(&ctx))))
                        .unwrap();
                    Ok::<_, Infallible>(())
                },
            ),
            (),
        )
        .await
        .unwrap()
}

fn provider_snapshot(context: &Context) -> Arc<Provider> {
    context
        .service_inventory(cordis_rs::ServiceVisibility::Published)
        .into_iter()
        .find(|info| info.name == Provider::NAME && info.same_position(context))
        .unwrap()
        .value::<Provider>()
        .unwrap()
}

#[tokio::test]
async fn a_replacement_from_another_realm_cannot_run_under_the_original_lease() {
    struct Overlay;
    impl cordis_rs::ServiceExtension<Provider> for Overlay {
        async fn invoke(&self, _: &Provider, caller: Context, calls: Arc<AtomicU64>) {
            assert_eq!(caller.view().owner(), None);
            calls.fetch_add(1, Ordering::Relaxed);
        }
    }
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let left = runtime.context();
    let right = left
        .with_realm::<Provider>(left.new_realm::<Provider>())
        .unwrap();
    let first = publish_provider(&left).await;
    let second = publish_provider(&right).await;
    let reference = left.get::<Provider>().unwrap();
    let calls = Arc::new(AtomicU64::new(0));
    reference
        .extend(Overlay)
        .invoke(calls.clone())
        .await
        .unwrap();
    let reference = reference.with_value(provider_snapshot(&right));
    assert!(matches!(
        reference.invoke(calls.clone()).await,
        Err(cordis_rs::ServiceLookupError::InactiveContext)
    ));
    assert!(matches!(
        reference.extend(Overlay).invoke(calls.clone()).await,
        Err(cordis_rs::ServiceLookupError::InactiveContext)
    ));
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    let previous = provider_snapshot(&left);
    first.restart().await.unwrap();
    let current = left.get::<Provider>().unwrap();
    assert_eq!(current.provider(), Some(first.id()));
    assert!(matches!(
        current.with_value(previous).invoke(calls).await,
        Err(cordis_rs::ServiceLookupError::InactiveContext)
    ));
    first.dispose().await.unwrap();
    second.dispose().await.unwrap();
}

#[tokio::test]
async fn a_directory_value_can_outlive_the_provider_and_the_host_sink() {
    let (value, sink) = {
        let runtime = Runtime::new(tokio::runtime::Handle::current());
        let sink = Arc::new(Sink::default());
        let weak_sink = Arc::downgrade(&sink);
        runtime.install_operation_sink(sink).unwrap();
        let root = runtime.context();
        // A host extension can itself own a runtime view.
        let owner = publish_provider(&root.extend(root.clone())).await;
        let value = provider_snapshot(&root);
        owner.dispose().await.unwrap();
        (value, weak_sink)
    };
    assert!(sink.upgrade().is_none());
    drop(value);
}

struct Ping;
impl cordis_rs::Event for Ping {
    const NAME: &'static str = "test.ping";
    type Args = ();
    type Output = ();
}

#[tokio::test]
async fn provider_and_listener_use_their_own_permissions_and_keep_the_operation() {
    for with_sink in [false, true] {
        for caller_first in [false, true] {
            check_views(with_sink, caller_first).await;
        }
    }
}

async fn check_views(with_sink: bool, caller_first: bool) {
    use cordis_rs::{Listener, ServiceLookupError};
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    if with_sink {
        runtime
            .install_operation_sink(Arc::new(Sink::default()))
            .unwrap();
    }
    let root = runtime.context();
    let tools = root
        .plugin(
            FunctionPlugin::new("tools", |ctx: PluginRunContext, _: Arc<()>| async move {
                ctx.provide(Arc::new(Tools {
                    logger: ctx.logger(),
                }))
                .unwrap();
                Ok::<_, Infallible>(())
            }),
            (),
        )
        .await
        .unwrap();
    let events = Arc::new(Mutex::new(Vec::new()));
    let recorded = events.clone();
    let provider = root
        .plugin(
            FunctionPlugin::new("provider", move |ctx: PluginRunContext, _: Arc<()>| {
                let recorded = recorded.clone();
                async move {
                    ctx.on::<Ping>(Listener::sync(move |event, ()| {
                        let views = event.callback_context().unwrap();
                        views.named_logger("event-handler").info("observed");
                        assert!(views.get::<Tools>().is_ok());
                        recorded.lock().unwrap().push((
                            views.view().owner(),
                            views.caller().view().owner(),
                            views.caller().current_operation().cloned(),
                        ));
                        Ok(())
                    }))
                    .unwrap();
                    ctx.provide(Arc::new(Provider(cordis_rs::ProviderBinding::new(&ctx))))
                        .unwrap();
                    Ok::<_, Infallible>(())
                }
            })
            .inject(InjectSpec::none().require::<Tools>()),
            (),
        )
        .await
        .unwrap();
    let saved = Arc::new(Mutex::new(None));
    let out = saved.clone();
    let client = root
        .plugin(
            FunctionPlugin::new("client", move |ctx: PluginRunContext, _: Arc<()>| {
                *out.lock().unwrap() = Some(ctx.context().clone());
                async { Ok::<_, Infallible>(()) }
            })
            .inject(InjectSpec::none().optional::<Provider>()),
            (),
        )
        .await
        .unwrap();
    let client_view = saved.lock().unwrap().take().unwrap();
    let request = runtime
        .operation_authority()
        .enter(&client_view, operation(42));
    let service = request.get::<Provider>().unwrap();
    let cleaned = Arc::new(AtomicU64::new(0));
    service.invoke(cleaned.clone()).await.unwrap();
    service
        .call(|_, caller| {
            assert_eq!(caller.view().owner(), Some(client.id()));
            assert_eq!(caller.current_operation(), Some(&operation(42)));
            assert!(matches!(
                caller.get::<Tools>(),
                Err(ServiceLookupError::Undeclared { .. })
            ));
        })
        .unwrap();
    request.emit::<Ping>(()).unwrap();
    let records = root.logger_service().buffer();
    for name in ["service-handler", "event-handler"] {
        let record = records.iter().find(|r| r.name.as_ref() == name).unwrap();
        assert_eq!(record.fiber_id, Some(provider.id()));
        assert_eq!(record.operation.as_ref(), Some(&operation(42)));
    }
    assert_eq!(
        *events.lock().unwrap(),
        [(Some(provider.id()), Some(client.id()), Some(operation(42)))]
    );
    if caller_first {
        client.dispose().await.unwrap();
        assert!(service.invoke(cleaned.clone()).await.is_err());
        assert_eq!(cleaned.load(Ordering::Relaxed), 0);
        provider.dispose().await.unwrap();
    } else {
        provider.dispose().await.unwrap();
        assert_eq!(cleaned.load(Ordering::Relaxed), 1);
        request.emit::<Ping>(()).unwrap();
        assert_eq!(events.lock().unwrap().len(), 1);
        client.dispose().await.unwrap();
    }
    assert!(service.call(|_, _| ()).is_err());
    assert_eq!(cleaned.load(Ordering::Relaxed), 1);
    tools.dispose().await.unwrap();
}
