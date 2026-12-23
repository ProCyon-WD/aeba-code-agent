use cordis_rs::sdk::PropertyContextExt as _;
use cordis_rs::{
    FiberActiveError, FiberState, InjectSpec, LifecycleError, Plugin, PluginRunContext,
    PreparedPlugin, Runtime, Service, sdk::FunctionPlugin,
};
use std::{
    convert::Infallible,
    io,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{runtime::Handle, sync::Notify, time::timeout};

struct Model(&'static str);

impl Service for Model {
    const NAME: &'static str = "test.model";
}

struct Provider;

impl Plugin for Provider {
    type Config = &'static str;
    type Input = &'static str;
    type PrepareError = Infallible;
    type ApplyError = io::Error;

    fn name(&self) -> &str {
        "provider"
    }

    fn prepare(&self, value: Self::Config) -> Result<Self::Input, Infallible> {
        Ok(value)
    }

    fn inject(&self, _: &Self::Input) -> InjectSpec {
        InjectSpec::default()
    }

    async fn apply(&self, ctx: PluginRunContext, input: &Self::Input) -> Result<(), io::Error> {
        ctx.provide(Arc::new(Model(input)))
            .map_err(io::Error::other)?;
        Ok(())
    }
}

struct Consumer(Arc<AtomicUsize>);

impl Plugin for Consumer {
    type Config = ();
    type Input = ();
    type PrepareError = Infallible;
    type ApplyError = Infallible;

    fn name(&self) -> &str {
        "consumer"
    }

    fn prepare(&self, (): ()) -> Result<(), Infallible> {
        Ok(())
    }

    fn inject(&self, (): &()) -> InjectSpec {
        InjectSpec::default().require::<Model>()
    }

    async fn apply(&self, _ctx: PluginRunContext, (): &()) -> Result<(), Infallible> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[tokio::test(start_paused = true)]
async fn active_checks_preserve_pending_diagnostics_and_cancel_only_the_wait() {
    let runtime = Runtime::new(Handle::current());
    let root = runtime.context();
    let calls = Arc::new(AtomicUsize::new(0));
    let fiber = root
        .spawn(PreparedPlugin::prepare(Consumer(calls.clone()), ()).unwrap())
        .await
        .unwrap();
    assert_eq!(fiber.ready().await.unwrap().state, FiberState::Pending);
    let Err(FiberActiveError::NotActive(snapshot)) = fiber.ready_active().await else {
        panic!("expected a pending snapshot");
    };
    assert_eq!(snapshot.state, FiberState::Pending);
    assert_eq!(snapshot.missing_dependencies, [Model::NAME]);
    assert!(
        timeout(Duration::from_secs(1), fiber.wait_active())
            .await
            .is_err()
    );
    assert_eq!(fiber.state().state, FiberState::Pending);

    let mut wait = std::pin::pin!(fiber.wait_active());
    assert!(timeout(Duration::from_secs(1), &mut wait).await.is_err());
    let provider = root
        .spawn(PreparedPlugin::prepare(Provider, "model").unwrap())
        .await
        .unwrap();
    let active = timeout(Duration::from_secs(1), wait)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(active.state, FiberState::Active);
    assert_eq!(active.fiber_id, fiber.id());
    assert_eq!(
        fiber.ready_active().await.unwrap().generation_id,
        active.generation_id
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    fiber.dispose().await.unwrap();
    provider.dispose().await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn disposal_ends_a_pending_wait_without_changing_ready() {
    let runtime = Runtime::new(Handle::current());
    let fiber = runtime
        .context()
        .spawn(PreparedPlugin::prepare(Consumer(Arc::default()), ()).unwrap())
        .await
        .unwrap();
    let mut wait = std::pin::pin!(fiber.wait_active());
    assert!(timeout(Duration::from_secs(1), &mut wait).await.is_err());
    fiber.dispose().await.unwrap();
    let result = timeout(Duration::from_secs(1), wait).await.unwrap();
    assert_eq!(fiber.ready().await.unwrap().state, FiberState::Disposed);
    for check in [result, fiber.ready_active().await] {
        assert!(matches!(
            check,
            Err(FiberActiveError::NotActive(s)) if s.state == FiberState::Disposed
        ));
    }
}

#[tokio::test(start_paused = true)]
async fn active_checks_preserve_failure_after_a_missing_dependency_arrives() {
    let runtime = Runtime::new(Handle::current());
    let root = runtime.context();
    let plugin = FunctionPlugin::new("fails", |ctx: PluginRunContext, _: Arc<()>| async move {
        let this = ctx.fiber().unwrap();
        assert!(matches!(
            this.wait_active().await,
            Err(FiberActiveError::Lifecycle(LifecycleError::RecursiveWait))
        ));
        Err::<(), _>(io::Error::other("apply failed"))
    })
    .inject(InjectSpec::none().require::<Model>());
    let fiber = root
        .spawn(PreparedPlugin::prepare(plugin, ()).unwrap())
        .await
        .unwrap();
    let mut wait = std::pin::pin!(fiber.wait_active());
    assert!(timeout(Duration::from_secs(1), &mut wait).await.is_err());
    let provider = root
        .spawn(PreparedPlugin::prepare(Provider, "model").unwrap())
        .await
        .unwrap();
    let result = timeout(Duration::from_secs(1), wait).await.unwrap();
    let failed = fiber.settle().await.unwrap();
    assert_eq!(failed.state, FiberState::Failed);
    let failure = failed.failure.unwrap();
    assert_eq!(failure.cause.to_string(), "apply failed");
    assert!(matches!(
        fiber.ready().await,
        Err(LifecycleError::ActivationFailed(e)) if Arc::ptr_eq(&e, &failure)
    ));
    for check in [
        result,
        fiber.ready_active().await,
        fiber.wait_active().await,
    ] {
        assert!(matches!(
            check,
            Err(FiberActiveError::Lifecycle(LifecycleError::ActivationFailed(e)))
                if Arc::ptr_eq(&e, &failure)
        ));
    }
    fiber.dispose().await.unwrap();
    provider.dispose().await.unwrap();
}

#[tokio::test]
async fn service_realm_occurrence_reconciles_only_the_matching_consumer() {
    let runtime = Runtime::new(Handle::current());
    let context = runtime.context();
    let realm = context.new_realm::<Model>();
    let isolated = context.with_realm::<Model>(realm).unwrap();
    let applications = Arc::new(AtomicUsize::new(0));
    let consumer = isolated
        .spawn(PreparedPlugin::prepare(Consumer(applications.clone()), ()).unwrap())
        .await
        .unwrap();
    assert_eq!(consumer.state().state, FiberState::Pending);

    let unrelated = context
        .spawn(PreparedPlugin::prepare(Provider, "unrelated").unwrap())
        .await
        .unwrap();
    assert_eq!(consumer.settle().await.unwrap().state, FiberState::Pending);
    assert_eq!(applications.load(Ordering::SeqCst), 0);

    let matched = isolated
        .spawn(PreparedPlugin::prepare(Provider, "first").unwrap())
        .await
        .unwrap();
    let active = consumer.settle().await.unwrap();
    assert_eq!(active.state, FiberState::Active);
    assert_eq!(applications.load(Ordering::SeqCst), 1);
    assert_eq!(
        isolated
            .reflect()
            .get::<Model>(cordis_rs::ServiceVisibility::Published)
            .unwrap()
            .unwrap()
            .0,
        "first"
    );

    matched.dispose().await.unwrap();
    assert_eq!(consumer.settle().await.unwrap().state, FiberState::Pending);

    let next = isolated
        .spawn(PreparedPlugin::prepare(Provider, "next").unwrap())
        .await
        .unwrap();
    let new_active = consumer.settle().await.unwrap();
    assert_eq!(new_active.state, FiberState::Active);
    assert_ne!(new_active.generation_id, active.generation_id);
    assert_eq!(applications.load(Ordering::SeqCst), 2);
    next.dispose().await.unwrap();
    unrelated.dispose().await.unwrap();
    consumer.dispose().await.unwrap();
}

struct BlockedCandidate {
    entered: Arc<Notify>,
    cleaned: Arc<Notify>,
}

impl Plugin for BlockedCandidate {
    type Config = ();
    type Input = ();
    type PrepareError = Infallible;
    type ApplyError = io::Error;

    fn name(&self) -> &str {
        "blocked"
    }

    fn prepare(&self, (): ()) -> Result<(), Infallible> {
        Ok(())
    }

    fn inject(&self, (): &()) -> InjectSpec {
        InjectSpec::default()
    }

    async fn apply(&self, ctx: PluginRunContext, (): &()) -> Result<(), io::Error> {
        ctx.provide(Arc::new(Model("candidate")))
            .map_err(io::Error::other)?;
        let cleaned = self.cleaned.clone();
        ctx.defer("effect", move || async move {
            cleaned.notify_one();
            Ok::<(), io::Error>(())
        })
        .map_err(io::Error::other)?;
        self.entered.notify_one();
        std::future::pending::<()>().await;
        Ok(())
    }
}

#[tokio::test]
async fn cancelled_spawn_reclaims_hidden_published_candidates() {
    let runtime = Runtime::new(Handle::current());
    let context = runtime.context();
    let entered = Arc::new(Notify::new());
    let cleaned = Arc::new(Notify::new());
    let plugin = BlockedCandidate {
        entered: entered.clone(),
        cleaned: cleaned.clone(),
    };
    let prepared = PreparedPlugin::prepare(plugin, ()).unwrap();
    let startup = tokio::spawn(async move { context.spawn(prepared).await });
    timeout(Duration::from_secs(2), entered.notified())
        .await
        .unwrap();
    assert!(
        runtime
            .context()
            .reflect()
            .get::<Model>(cordis_rs::ServiceVisibility::Published)
            .unwrap()
            .is_none()
    );
    startup.abort();
    assert!(startup.await.unwrap_err().is_cancelled());
    timeout(Duration::from_secs(2), cleaned.notified())
        .await
        .unwrap();
}

#[tokio::test]
async fn cancelled_replace_instance_reclaims_unadopted_successor_even_while_apply_is_blocked() {
    let runtime = Runtime::new(Handle::current());
    let old = runtime
        .context()
        .spawn(PreparedPlugin::prepare(Provider, "old").unwrap())
        .await
        .unwrap();
    let entered = Arc::new(Notify::new());
    let cleaned = Arc::new(Notify::new());
    let plugin = BlockedCandidate {
        entered: entered.clone(),
        cleaned: cleaned.clone(),
    };
    let replacement = PreparedPlugin::prepare(plugin, ()).unwrap();
    let operation = old.clone();
    let swap = tokio::spawn(async move { operation.replace_instance(replacement).await });
    timeout(Duration::from_secs(2), entered.notified())
        .await
        .unwrap();
    assert_eq!(old.state().state, FiberState::Disposed);
    assert!(
        runtime
            .context()
            .reflect()
            .get::<Model>(cordis_rs::ServiceVisibility::Published)
            .unwrap()
            .is_none()
    );
    swap.abort();
    assert!(swap.await.unwrap_err().is_cancelled());
    timeout(Duration::from_secs(2), cleaned.notified())
        .await
        .unwrap();
}

#[tokio::test]
async fn an_executor_that_stops_reports_lifecycle_failure_without_stranding_waiters() {
    let (discovery, wait) = tokio::sync::oneshot::channel();
    let (stop, terminate) = std::sync::mpsc::channel();
    let host = std::thread::spawn(move || {
        let executor = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let cordis = Runtime::new(executor.handle().clone());
        let application = executor
            .block_on(
                cordis
                    .context()
                    .spawn(PreparedPlugin::prepare(Provider, "model").unwrap()),
            )
            .unwrap();
        discovery.send((cordis, application)).ok().unwrap();
        terminate.recv().unwrap();
        drop(executor);
    });

    let (runtime, application) = wait.await.unwrap();
    stop.send(()).unwrap();
    host.join().unwrap();

    let activation = timeout(Duration::from_secs(2), application.wait_active())
        .await
        .unwrap();
    assert!(matches!(
        activation,
        Err(FiberActiveError::Lifecycle(LifecycleError::DriverStopped))
    ));
    let result = timeout(Duration::from_secs(2), application.dispose())
        .await
        .unwrap();
    assert!(matches!(
        result,
        Err(cordis_rs::LifecycleError::DriverStopped)
    ));
    assert!(runtime.snapshot().fibers.is_empty());
    assert!(
        runtime
            .context()
            .reflect()
            .get::<Model>(cordis_rs::ServiceVisibility::Published)
            .unwrap()
            .is_none()
    );
}

struct OptionalModel {
    started_without_model: Arc<Notify>,
    cleaned_without_model: Arc<Notify>,
    applications: Arc<AtomicUsize>,
}

impl Plugin for OptionalModel {
    type Config = ();
    type Input = ();
    type PrepareError = Infallible;
    type ApplyError = io::Error;

    fn name(&self) -> &str {
        "optional-model"
    }

    fn prepare(&self, (): ()) -> Result<(), Infallible> {
        Ok(())
    }

    fn inject(&self, (): &()) -> InjectSpec {
        InjectSpec::default().optional::<Model>()
    }

    async fn apply(&self, ctx: PluginRunContext, (): &()) -> Result<(), io::Error> {
        let attempt = self.applications.fetch_add(1, Ordering::SeqCst);
        if attempt == 0 && ctx.service_snapshot::<Model>().is_err() {
            let cleaned = self.cleaned_without_model.clone();
            ctx.defer("effect", move || async move {
                cleaned.notify_one();
                Ok::<(), io::Error>(())
            })
            .map_err(io::Error::other)?;
            self.started_without_model.notify_one();
            std::future::pending::<()>().await;
        }
        Ok(())
    }
}

#[tokio::test]
async fn optional_service_drift_replaces_an_incomplete_generation() {
    let runtime = Runtime::new(Handle::current());
    let context = runtime.context();
    let started = Arc::new(Notify::new());
    let cleaned = Arc::new(Notify::new());
    let applications = Arc::new(AtomicUsize::new(0));
    let consumer = PreparedPlugin::prepare(
        OptionalModel {
            started_without_model: started.clone(),
            cleaned_without_model: cleaned.clone(),
            applications: applications.clone(),
        },
        (),
    )
    .unwrap();
    let waiting = tokio::spawn({
        let context = context.clone();
        async move { context.spawn(consumer).await.unwrap() }
    });
    timeout(Duration::from_secs(2), started.notified())
        .await
        .unwrap();

    let provider = context
        .spawn(PreparedPlugin::prepare(Provider, "available").unwrap())
        .await
        .unwrap();
    timeout(Duration::from_secs(2), cleaned.notified())
        .await
        .unwrap();
    let consumer = timeout(Duration::from_secs(2), waiting)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(consumer.state().state, FiberState::Active);
    assert_eq!(applications.load(Ordering::SeqCst), 2);

    provider.dispose().await.unwrap();
    assert_eq!(consumer.settle().await.unwrap().state, FiberState::Active);
    assert_eq!(applications.load(Ordering::SeqCst), 3);
    consumer.dispose().await.unwrap();
}

struct RequiresFreshReview(Arc<Notify>);

impl Plugin for RequiresFreshReview {
    type Config = ();
    type Input = ();
    type PrepareError = Infallible;
    type ApplyError = io::Error;

    fn name(&self) -> &str {
        "fresh-review"
    }
    fn prepare(&self, (): ()) -> Result<(), Infallible> {
        Ok(())
    }
    fn inject(&self, (): &()) -> InjectSpec {
        InjectSpec::default().optional::<Model>()
    }

    async fn apply(&self, ctx: PluginRunContext, (): &()) -> Result<(), io::Error> {
        let has_model = ctx.service_snapshot::<Model>().is_ok();
        let reviewing = self.0.clone();
        ctx.on_update(move |_| {
            let reviewing = reviewing.clone();
            async move {
                if has_model {
                    return Err(io::Error::other("新代次拒绝配置"));
                }
                reviewing.notify_one();
                std::future::pending::<Result<(), io::Error>>().await
            }
        })
        .map_err(io::Error::other)?;
        Ok(())
    }
}

#[tokio::test]
async fn dependency_drift_restarts_precommit_review_in_the_new_generation() {
    let runtime = Runtime::new(Handle::current());
    let context = runtime.context();
    let reviewing = Arc::new(Notify::new());
    let consumer = context
        .spawn(PreparedPlugin::prepare(RequiresFreshReview(reviewing.clone()), ()).unwrap())
        .await
        .unwrap();
    let old = consumer.state();
    let approval = consumer.prepare_update::<RequiresFreshReview>(()).unwrap();
    let pending = tokio::spawn({
        let consumer = consumer.clone();
        async move { consumer.update_prepared(approval).await }
    });
    timeout(Duration::from_secs(2), reviewing.notified())
        .await
        .unwrap();

    let provider = context
        .spawn(PreparedPlugin::prepare(Provider, "available").unwrap())
        .await
        .unwrap();
    let resolved = timeout(Duration::from_secs(2), pending)
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(resolved, Ok(cordis_rs::UpdateOutcome::Vetoed(_))));
    let current = consumer.settle().await.unwrap();
    assert_eq!(current.config_revision, old.config_revision);
    assert_ne!(current.generation_id, old.generation_id);
    consumer.dispose().await.unwrap();
    provider.dispose().await.unwrap();
}
