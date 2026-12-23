use super::Counter;
use cordis_rs::{
    CleanupFailureKind, FiberActiveError, FiberHandle, FiberId, FiberState, FiberTransition,
    GenerationClosed, InjectSpec, LifecycleHooks, LogExporterOptions, LogValue, LoggerLevel,
    Plugin, PluginRunContext, PreparedPlugin, Runtime,
};
use std::{
    convert::Infallible,
    fmt,
    future::ready,
    io,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{runtime::Handle, sync::Notify, time::timeout};

#[derive(Debug)]
struct UnformattableCleanupError;

impl fmt::Display for UnformattableCleanupError {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        panic!("运行时日志不能触发插件错误的 Display")
    }
}

impl std::error::Error for UnformattableCleanupError {}

struct FailedCleanup;

impl Plugin for FailedCleanup {
    type Config = ();
    type Input = ();
    type PrepareError = Infallible;
    type ApplyError = GenerationClosed;

    fn name(&self) -> &str {
        "unformattable-cleanup-error"
    }

    fn prepare(&self, (): ()) -> Result<(), Infallible> {
        Ok(())
    }

    fn inject(&self, (): &()) -> InjectSpec {
        InjectSpec::none()
    }

    async fn apply(&self, ctx: PluginRunContext, (): &()) -> Result<(), GenerationClosed> {
        ctx.defer("effect", || ready(Err(UnformattableCleanupError)))?;
        Ok(())
    }
}

#[tokio::test]
async fn cleanup_error_formatting_does_not_change_disposal_result() {
    let runtime = Runtime::new(Handle::current());
    let logged = Arc::new(Notify::new());
    let mut options = LogExporterOptions::default();
    options.levels.insert("default".into(), LoggerLevel::Debug);
    let _subscription = runtime.context().logger_service().exporter(options, {
        let logged = logged.clone();
        move |record| {
            if record.level == LoggerLevel::Warn
                && &*record.name == "cordis.lifecycle"
                && matches!(record.args.first(), Some(LogValue::Text(message))
                    if message.contains("cleanup of effect failed: cleanup action returned an error"))
            {
                logged.notify_one();
            }
        }
    });
    let fiber = runtime
        .context()
        .spawn(PreparedPlugin::prepare(FailedCleanup, ()).unwrap())
        .await
        .unwrap();

    let report = timeout(Duration::from_secs(1), fiber.dispose())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(report.final_snapshot.state, FiberState::Disposed);
    assert!(matches!(
        report.cleanup_failures.as_ref(),
        [failure] if matches!(failure.kind(), CleanupFailureKind::Action(source)
            if source.is::<UnformattableCleanupError>())
    ));
    timeout(Duration::from_secs(1), logged.notified())
        .await
        .unwrap();
}

struct BlockingCleanup {
    entered: Arc<Notify>,
    release: Arc<Notify>,
}

impl Plugin for BlockingCleanup {
    type Config = ();
    type Input = ();
    type PrepareError = Infallible;
    type ApplyError = io::Error;

    fn name(&self) -> &str {
        "blocking-cleanup"
    }

    fn prepare(&self, (): ()) -> Result<(), Infallible> {
        Ok(())
    }

    fn inject(&self, (): &()) -> InjectSpec {
        InjectSpec::default()
    }

    async fn apply(&self, ctx: PluginRunContext, (): &()) -> Result<(), io::Error> {
        let entered = self.entered.clone();
        let release = self.release.clone();
        ctx.defer("effect", move || async move {
            entered.notify_one();
            release.notified().await;
            Ok::<(), io::Error>(())
        })
        .map_err(io::Error::other)?;
        Ok(())
    }
}

#[tokio::test(start_paused = true)]
async fn replace_instance_admits_successor_only_after_old_cleanup_and_unlink() {
    let runtime = Runtime::new(Handle::current());
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let first = runtime
        .context()
        .spawn(
            PreparedPlugin::prepare(
                BlockingCleanup {
                    entered: entered.clone(),
                    release: release.clone(),
                },
                (),
            )
            .unwrap(),
        )
        .await
        .unwrap();
    let applications = Arc::new(AtomicUsize::new(0));
    let candidate = PreparedPlugin::prepare(Counter(applications.clone()), ()).unwrap();
    let replacing = tokio::spawn({
        let first = first.clone();
        async move { first.replace_instance(candidate).await }
    });
    timeout(Duration::from_secs(1), entered.notified())
        .await
        .unwrap();

    // 让已就绪的替换任务推进到等待屏障，再观察真实 Registry 和 apply 次数。
    tokio::time::sleep(Duration::from_millis(1)).await;
    let residents = runtime.snapshot().fibers;
    assert_eq!(residents.len(), 1);
    assert_eq!(residents[0].fiber_id, first.id());
    assert_eq!(residents[0].state, FiberState::Unloading);
    let activation = timeout(Duration::from_secs(1), first.wait_active())
        .await
        .expect("卸载快照应在清理屏障释放前返回");
    assert!(matches!(
        activation,
        Err(FiberActiveError::NotActive(s)) if s.state == FiberState::Unloading
            && s.revision == residents[0].revision
    ));
    assert_eq!(applications.load(Ordering::SeqCst), 0);
    assert!(!replacing.is_finished());

    release.notify_one();
    let successor = timeout(Duration::from_secs(1), replacing)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_ne!(successor.id(), first.id());
    assert_eq!(first.state().state, FiberState::Disposed);
    assert_eq!(successor.state().state, FiberState::Active);
    assert_eq!(applications.load(Ordering::SeqCst), 1);
    let residents = runtime.snapshot().fibers;
    assert_eq!(residents.len(), 1);
    assert_eq!(residents[0].fiber_id, successor.id());
    successor.dispose().await.unwrap();
}

#[derive(Default)]
struct TerminationHooks {
    unloading: Notify,
    removed: Notify,
    /// 测试里临时持有，回调时取走，钩子不长期持有 Runtime。
    watched: std::sync::Mutex<Option<(Runtime, FiberHandle)>>,
    /// 移除回调触发那一刻：实例是否仍在注册表里、它的状态。
    at_removal: std::sync::Mutex<Option<(bool, FiberState)>>,
}

impl LifecycleHooks for TerminationHooks {
    fn fiber_transition(&self, transition: &FiberTransition<'_>) {
        if transition.current == FiberState::Unloading {
            self.unloading.notify_one();
        }
    }
    fn fiber_removed(&self, fiber_id: FiberId) {
        let watched = self.watched.lock().unwrap().take();
        if let Some((runtime, handle)) = watched {
            let resident = runtime
                .snapshot()
                .fibers
                .iter()
                .any(|entry| entry.fiber_id == fiber_id);
            *self.at_removal.lock().unwrap() = Some((resident, handle.state().state));
        }
        self.removed.notify_one();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lifecycle_hooks_report_unloading_during_cleanup_and_removal_after_unlink() {
    let runtime = Runtime::new(Handle::current());
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let hooks = Arc::new(TerminationHooks::default());
    runtime.install_lifecycle_hooks(hooks.clone()).unwrap();
    let fiber = runtime
        .context()
        .spawn(
            PreparedPlugin::prepare(
                BlockingCleanup {
                    entered: entered.clone(),
                    release: release.clone(),
                },
                (),
            )
            .unwrap(),
        )
        .await
        .unwrap();
    let fiber_id = fiber.id();
    *hooks.watched.lock().unwrap() = Some((runtime.clone(), fiber.clone()));

    let handle = fiber.clone();
    let disposing = tokio::spawn(async move { fiber.dispose().await.unwrap() });
    timeout(Duration::from_secs(2), entered.notified())
        .await
        .unwrap();
    timeout(Duration::from_secs(2), hooks.unloading.notified())
        .await
        .unwrap();
    // 清理还在进行：实例仍驻留，状态为 Unloading。
    assert!(!disposing.is_finished());
    assert_eq!(handle.state().state, FiberState::Unloading);
    assert!(
        runtime
            .snapshot()
            .fibers
            .iter()
            .any(|entry| entry.fiber_id == fiber_id)
    );
    release.notify_one();
    assert_eq!(
        timeout(Duration::from_secs(2), disposing)
            .await
            .unwrap()
            .unwrap()
            .final_snapshot
            .state,
        FiberState::Disposed
    );
    timeout(Duration::from_secs(2), hooks.removed.notified())
        .await
        .unwrap();
    // 移除回调触发时实例已离开注册表，状态已是 Disposed。
    assert_eq!(
        *hooks.at_removal.lock().unwrap(),
        Some((false, FiberState::Disposed))
    );
}
