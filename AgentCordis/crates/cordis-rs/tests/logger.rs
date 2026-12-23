use cordis_rs::sdk::PropertyContextExt as _;
use cordis_rs::{
    Clock, ClockInstalled, InvocableService, LogExporterOptions, LogValue, Logger, LoggerConfig,
    LoggerLevel, LoggerService, OperationContext, OperationId, PluginRunContext, PreparedPlugin,
    Runtime, Service, TraceFlags, TraceId, sdk::FunctionPlugin,
};
use std::{
    convert::Infallible,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
};

#[tokio::test]
async fn logger_uses_caller_name_intercepts_and_runtime_local_bounded_buffer() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let service = runtime.context().logger_service();
    service.set_buffer_size(2);
    let plugin = FunctionPlugin::new(
        "ModelProvider",
        |ctx: PluginRunContext, _: Arc<()>| async move {
            let logger = ctx.logger();
            assert_eq!(&*logger.name, "model-provider");
            assert_eq!(logger.fiber_id(), Some(ctx.fiber().unwrap().id()));
            logger.info("one");
            let parent = ctx.with_intercept::<LoggerService>(LoggerConfig {
                name: Some("session".into()),
                level: Some(LoggerLevel::Debug),
            });
            let child = parent.with_intercept::<LoggerService>(LoggerConfig {
                name: Some("turn".into()),
                level: None,
            });
            child.logger().debug("two");
            child.named_logger("tool").warn("three");
            assert_eq!(&*ctx.logger().name, "model-provider");
            Ok::<_, Infallible>(())
        },
    );
    let fiber = runtime
        .context()
        .spawn(PreparedPlugin::prepare(plugin, ()).unwrap())
        .await
        .unwrap();
    let buffer = service.buffer();
    assert_eq!(buffer.len(), 2);
    assert_eq!(&*buffer[0].name, "turn");
    assert_eq!(&*buffer[1].name, "tool");
    assert!(buffer[1].sequence > buffer[0].sequence);
    assert!(buffer[0].time_unix_nano > 0);
    assert!(
        Runtime::new(tokio::runtime::Handle::current())
            .context()
            .logger_service()
            .buffer()
            .is_empty()
    );
    service.set_buffer_size(0);
    assert!(service.buffer().is_empty());
    fiber.dispose().await.unwrap();
}

#[tokio::test]
async fn exporter_thresholds_follow_otel_severity_and_plugin_disposal_removes_exporter() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let seen = Arc::new(Mutex::new(Vec::new()));
    let export = seen.clone();
    let plugin = FunctionPlugin::new("logger", move |ctx: PluginRunContext, _: Arc<()>| {
        let export = export.clone();
        async move {
            let mut options = LogExporterOptions::default();
            options.levels.insert("default".into(), LoggerLevel::Warn);
            options.levels.insert("silent".into(), LoggerLevel::Error);
            ctx.log_exporter(options, move |record| {
                export.lock().unwrap().push(record.level)
            })
            .unwrap();
            Ok::<_, Infallible>(())
        }
    });
    let fiber = runtime
        .context()
        .spawn(PreparedPlugin::prepare(plugin, ()).unwrap())
        .await
        .unwrap();
    let logger = runtime.context().named_logger("normal");
    logger.error("error");
    logger.info("info");
    logger.warn("warn");
    logger.debug("debug");
    runtime.context().named_logger("silent").info("filtered");
    assert_eq!(
        *seen.lock().unwrap(),
        vec![LoggerLevel::Error, LoggerLevel::Warn]
    );
    for expected in 3..=5 {
        fiber.restart().await.unwrap();
        logger.error("after restart");
        assert_eq!(seen.lock().unwrap().len(), expected);
    }
    fiber.dispose().await.unwrap();
    logger.error("after disposal");
    assert_eq!(seen.lock().unwrap().len(), 5);

    // 默认阈值 Info 包含 Warn，不含 Debug。
    let defaults = Arc::new(Mutex::new(Vec::new()));
    let export = defaults.clone();
    let _subscription = runtime
        .context()
        .logger_service()
        .exporter(Default::default(), move |record| {
            export.lock().unwrap().push(record.level)
        });
    logger.error("error");
    logger.info("info");
    logger.warn("warn");
    logger.debug("debug");
    assert_eq!(
        *defaults.lock().unwrap(),
        vec![LoggerLevel::Error, LoggerLevel::Info, LoggerLevel::Warn]
    );
}

#[tokio::test]
async fn structured_log_formatting_handles_placeholders_errors_unicode_and_custom_formatters() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let service = runtime.context().logger_service();
    let logger = runtime.context().named_logger("format");
    logger.log(
        LoggerLevel::Info,
        "%% %s %d %f %o %x",
        [
            "hello".into(),
            2.9.into(),
            1.5.into(),
            LogValue::Json("{\"ok\":true}".into()),
            true.into(),
        ],
    );
    let record = service.buffer().pop().unwrap();
    assert_eq!(
        Logger::format(&LogExporterOptions::default(), &record),
        "% hello 2 1.5 {\"ok\":true} %x true"
    );
    logger.error(LogValue::Error("literal %s\n".into()));
    let record = service.buffer().pop().unwrap();
    assert_eq!(
        Logger::format(&LogExporterOptions::default(), &record),
        "literal %s\n"
    );
    logger.info("中文测试");
    let record = service.buffer().pop().unwrap();
    let mut options = LogExporterOptions {
        max_length: 2,
        ..Default::default()
    };
    assert_eq!(Logger::format(&options, &record), "中文...");
    options.max_length = 100;
    options
        .formatters
        .insert('s', Arc::new(|_, _| "custom".into()));
    logger.log(LoggerLevel::Info, "%s", [false.into()]);
    let record = service.buffer().pop().unwrap();
    assert_eq!(Logger::format(&options, &record), "custom");
    assert_eq!(Logger::code("format", 0), None);
    assert_eq!(Logger::color(0, 3, "plain", ""), "plain");
    assert_eq!(
        Logger::color(1, 3, "color", ";1"),
        "\u{1b}[33mcolor\u{1b}[0m"
    );
}

#[tokio::test]
async fn only_scoped_exporters_unregister_on_drop() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let service = root.logger_service();
    let calls = Arc::new(AtomicUsize::new(0));
    let legacy = calls.clone();
    drop(service.exporter(Default::default(), move |_| {
        legacy.fetch_add(1, Ordering::SeqCst);
    }));
    for expected in 1..=3 {
        let capture = Arc::new(AtomicUsize::new(0));
        let weak = Arc::downgrade(&capture);
        let guard = service.scoped_exporter(Default::default(), move |_| {
            capture.fetch_add(1, Ordering::SeqCst);
        });
        root.logger().info("both");
        assert_eq!(weak.upgrade().unwrap().load(Ordering::SeqCst), 1);
        assert_eq!(calls.load(Ordering::SeqCst), expected);
        drop(guard);
        assert!(weak.upgrade().is_none());
    }
    let scoped = calls.clone();
    let guard = service.scoped_exporter(Default::default(), move |_| {
        scoped.fetch_add(1, Ordering::SeqCst);
    });
    assert!(guard.unsubscribe());
    assert!(!guard.unsubscribe());
    drop(guard);
    root.logger().info("legacy only");
    assert_eq!(calls.load(Ordering::SeqCst), 4);
}

#[tokio::test]
async fn dropping_scoped_exporters_allows_in_flight_calls_but_revokes_snapshot_entries() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let service = root.logger_service();
    let (send, entered) = tokio::sync::oneshot::channel();
    let send = Mutex::new(Some(send));
    let (release, receive) = std::sync::mpsc::channel();
    let receive = Mutex::new(receive);
    let calls = Arc::new(AtomicUsize::new(0));
    let first = calls.clone();
    let running = service.scoped_exporter(Default::default(), move |_| {
        if let Some(send) = send.lock().unwrap().take() {
            send.send(()).unwrap();
            receive
                .lock()
                .unwrap()
                .recv_timeout(std::time::Duration::from_secs(3))
                .unwrap();
        }
        first.fetch_add(1, Ordering::SeqCst);
    });
    let second = calls.clone();
    let queued = service.scoped_exporter(Default::default(), move |_| {
        second.fetch_add(10, Ordering::SeqCst);
    });
    let logger = root.logger();
    let logging = tokio::task::spawn_blocking(move || logger.info("snapshot"));
    tokio::time::timeout(std::time::Duration::from_secs(2), entered)
        .await
        .unwrap()
        .unwrap();
    drop(running);
    drop(queued);
    release.send(()).unwrap();
    logging.await.unwrap();
    root.logger().info("after drop");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(service.failed_exports(), 0);
}

#[tokio::test]
async fn failing_and_reentrant_exporters_do_not_prevent_other_exports() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let service = runtime.context().logger_service();
    let _failure = service.exporter(Default::default(), |_| panic!("export failure"));
    let calls = Arc::new(AtomicUsize::new(0));
    let output = calls.clone();
    let subscription = service.exporter(Default::default(), move |_| {
        output.fetch_add(1, Ordering::SeqCst);
    });
    let logger = runtime.context().logger();
    let once = Arc::new(AtomicBool::new(false));
    let nested = logger.clone();
    let _reentrant = service.exporter(Default::default(), move |_| {
        if !once.swap(true, Ordering::SeqCst) {
            nested.info("nested");
        }
    });
    logger.info("outer");
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(service.failed_exports(), 1);
    assert!(subscription.unsubscribe());
    assert!(!subscription.unsubscribe());
}

#[tokio::test]
async fn logger_is_a_builtin_service_with_optional_inject_and_caller_bound_invocation() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    assert!(
        runtime
            .context()
            .reflect()
            .get::<LoggerService>(cordis_rs::ServiceVisibility::Published)
            .unwrap()
            .is_some()
    );
    for require in [false, true] {
        let plugin = FunctionPlugin::new(
            "LoggerOwner",
            |ctx: PluginRunContext, _: Arc<()>| async move {
                assert!(ctx.service_snapshot::<LoggerService>().is_ok());
                let logger = ctx
                    .get::<LoggerService>()
                    .unwrap()
                    .invoke(None)
                    .await
                    .unwrap();
                assert_eq!(&*logger.name, "logger-owner");
                assert_eq!(logger.fiber_id(), Some(ctx.fiber().unwrap().id()));
                logger.info("builtin");
                Ok::<_, Infallible>(())
            },
        )
        .inject(if require {
            cordis_rs::InjectSpec::none().require::<LoggerService>()
        } else {
            cordis_rs::InjectSpec::none()
        });
        let fiber = runtime
            .context()
            .spawn(PreparedPlugin::prepare(plugin, ()).unwrap())
            .await
            .unwrap();
        assert_eq!(fiber.state().state, cordis_rs::FiberState::Active);
        fiber.dispose().await.unwrap();
    }
    assert_eq!(runtime.context().logger_service().buffer().len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retiring_an_exporter_rejects_its_callback_even_from_an_earlier_logger_snapshot() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let (send, entered) = tokio::sync::oneshot::channel();
    let send = Mutex::new(Some(send));
    let (release, receive) = std::sync::mpsc::channel();
    let receive = Mutex::new(receive);
    let blocker = root
        .logger_service()
        .exporter(LogExporterOptions::default(), move |_| {
            if let Some(send) = send.lock().unwrap().take() {
                send.send(()).unwrap();
            }
            let _ = receive
                .lock()
                .unwrap()
                .recv_timeout(std::time::Duration::from_secs(3));
        });
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let owner = root
        .plugin(
            FunctionPlugin::new(
                "owned-exporter",
                move |ctx: PluginRunContext, _: Arc<()>| {
                    let count = count.clone();
                    ctx.log_exporter(LogExporterOptions::default(), move |_| {
                        count.fetch_add(1, Ordering::SeqCst);
                    })
                    .unwrap();
                    async { Ok::<_, Infallible>(()) }
                },
            ),
            (),
        )
        .await
        .unwrap();
    let logger = root.logger();
    let logging = tokio::task::spawn_blocking(move || logger.info("snapshot"));
    tokio::time::timeout(std::time::Duration::from_secs(2), entered)
        .await
        .unwrap()
        .unwrap();
    let disposed = tokio::time::timeout(std::time::Duration::from_secs(2), owner.dispose()).await;
    release.send(()).unwrap();
    disposed.unwrap().unwrap();
    logging.await.unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    blocker.unsubscribe();
}

#[tokio::test]
async fn log_records_carry_the_current_operation_of_the_context_that_made_the_logger() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let operation = OperationContext::new(
        TraceId::from_bytes([9; 16]).unwrap(),
        OperationId::new(4).unwrap(),
        TraceFlags::SAMPLED,
    );
    let root = runtime.context();
    let traced = runtime
        .operation_authority()
        .enter(&root, operation.clone());
    root.logger().info("plain");
    traced.named_logger("traced").info("inside");
    traced.logger_service().named("via-service").info("service");
    let operations: Vec<_> = root
        .logger_service()
        .buffer()
        .iter()
        .map(|record| (record.name.to_string(), record.operation.clone()))
        .collect();
    assert_eq!(
        operations,
        [
            ("root".to_string(), None),
            ("traced".to_string(), Some(operation.clone())),
            ("via-service".to_string(), Some(operation.clone())),
        ]
    );
    // 插件只能读取 Logger 上的当前操作，不能改写。
    assert_eq!(traced.logger().operation(), Some(&operation));
    assert_eq!(root.logger().operation(), None);
}

#[test]
fn levels_map_to_otel_severity() {
    let severities: Vec<_> = [
        LoggerLevel::Debug,
        LoggerLevel::Info,
        LoggerLevel::Warn,
        LoggerLevel::Error,
    ]
    .into_iter()
    .map(|level| (level.severity_number(), level.severity_text()))
    .collect();
    assert_eq!(
        severities,
        [(5, "DEBUG"), (9, "INFO"), (13, "WARN"), (17, "ERROR")]
    );
    // 阈值顺序与 severity 相反：越详细的级别越大。
    assert!(LoggerLevel::Error < LoggerLevel::Warn);
    assert!(LoggerLevel::Warn < LoggerLevel::Info);
    assert!(LoggerLevel::Info < LoggerLevel::Debug);
}

struct FixedClock(u64);
impl Clock for FixedClock {
    fn now_unix_nanos(&self) -> u64 {
        self.0
    }
}
struct PanickingClock;
impl Clock for PanickingClock {
    fn now_unix_nanos(&self) -> u64 {
        panic!("clock failure")
    }
}

#[tokio::test]
async fn log_time_comes_from_the_runtime_clock() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let service = runtime.context().logger_service();
    let logger = runtime.context().named_logger("clock");
    logger.info("default clock");
    runtime.install_clock(Arc::new(FixedClock(42))).unwrap();
    assert_eq!(
        runtime.install_clock(Arc::new(FixedClock(7))),
        Err(ClockInstalled)
    );
    logger.info("host clock");
    let times: Vec<_> = service
        .buffer()
        .iter()
        .map(|record| record.time_unix_nano)
        .collect();
    assert!(times[0] > 1_000_000_000_000_000_000);
    assert_eq!(times[1], 42);

    // 时钟 panic 时这一条取默认时钟，日志照常写出。
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    runtime.install_clock(Arc::new(PanickingClock)).unwrap();
    runtime.context().named_logger("clock").info("fallback");
    let record = &runtime.context().logger_service().buffer()[0];
    assert!(record.time_unix_nano > 1_000_000_000_000_000_000);
}

#[tokio::test]
async fn named_attributes_reach_exporters_in_order() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let service = runtime.context().logger_service();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let export = seen.clone();
    let _subscription = service.exporter(Default::default(), move |record| {
        export
            .lock()
            .unwrap()
            .push((record.args.to_vec(), record.attributes.to_vec()))
    });
    let logger = runtime.context().named_logger("attributes");
    logger.log_with_attributes(
        LoggerLevel::Info,
        "tool finished",
        [
            ("tool.name", LogValue::from("grep")),
            ("tool.exit_code", LogValue::from(0)),
        ],
    );
    logger.info("plain");
    assert_eq!(
        *seen.lock().unwrap(),
        [
            (
                vec![LogValue::from("tool finished")],
                vec![
                    (Arc::from("tool.name"), LogValue::from("grep")),
                    (Arc::from("tool.exit_code"), LogValue::from(0)),
                ],
            ),
            (vec![LogValue::from("plain")], vec![]),
        ]
    );
}

struct Echo {
    logger: Logger,
}
impl Service for Echo {
    const NAME: &'static str = "logger.echo";
}
impl InvocableService for Echo {
    type Args = ();
    type Output = ();
    async fn invoke(&self, caller: cordis_rs::Context, _: ()) {
        self.logger.with_operation_of(&caller).info("handled");
    }
}

#[tokio::test]
async fn a_provider_logs_as_itself_under_the_callers_operation() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let provider =
        FunctionPlugin::new("provider", |ctx: PluginRunContext, _: Arc<()>| async move {
            ctx.provide(Arc::new(Echo {
                logger: ctx.logger(),
            }))
            .unwrap();
            Ok::<_, Infallible>(())
        });
    let provider = runtime
        .context()
        .spawn(PreparedPlugin::prepare(provider, ()).unwrap())
        .await
        .unwrap();
    let operation = OperationContext::new(
        TraceId::from_bytes([7; 16]).unwrap(),
        OperationId::new(3).unwrap(),
        TraceFlags::SAMPLED,
    );
    let root = runtime.context();
    let traced = runtime
        .operation_authority()
        .enter(&root, operation.clone());
    traced.get::<Echo>().unwrap().invoke(()).await.unwrap();
    let records = root.logger_service().buffer();
    let record = records.last().unwrap();
    assert_eq!(
        (&*record.name, record.fiber_id, record.operation.clone()),
        ("provider", Some(provider.id()), Some(operation))
    );
}
