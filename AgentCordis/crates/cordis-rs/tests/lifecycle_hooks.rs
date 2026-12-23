use cordis_rs::{
    self as core,
    sdk::{FunctionPlugin, PluginRunContextExt},
};
use std::{
    convert::Infallible,
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Clone, Debug, PartialEq)]
enum Seen {
    Fiber {
        plugin: String,
        previous: Option<core::FiberState>,
        current: core::FiberState,
        trigger: Option<core::OperationContext>,
    },
    Removed(core::FiberId),
    Effect {
        effect: core::EffectId,
        fiber: Option<core::FiberId>,
        label: String,
        phase: core::EffectPhase,
    },
}

#[derive(Default)]
struct Recorder(Mutex<Vec<Seen>>);

impl core::LifecycleHooks for Recorder {
    fn fiber_transition(&self, transition: &core::FiberTransition<'_>) {
        self.0.lock().unwrap().push(Seen::Fiber {
            plugin: transition.plugin_name.into(),
            previous: transition.previous,
            current: transition.current,
            trigger: transition.trigger.cloned(),
        });
    }
    fn fiber_removed(&self, fiber_id: core::FiberId) {
        self.0.lock().unwrap().push(Seen::Removed(fiber_id));
    }
    fn effect(&self, event: &core::EffectEvent<'_>) {
        self.0.lock().unwrap().push(Seen::Effect {
            effect: event.effect,
            fiber: event.fiber_id,
            label: event.label.into(),
            phase: event.phase,
        });
    }
}

impl Recorder {
    fn seen(&self) -> Vec<Seen> {
        self.0.lock().unwrap().clone()
    }
}

fn operation(trace: u8, id: u64) -> core::OperationContext {
    core::OperationContext::new(
        core::TraceId::from_bytes([trace; 16]).unwrap(),
        core::OperationId::new(id).unwrap(),
        core::TraceFlags::SAMPLED,
    )
}

async fn eventually(check: impl Fn() -> bool) {
    tokio::time::timeout(Duration::from_secs(3), async {
        while !check() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("condition not reached");
}

#[tokio::test]
async fn hooks_report_fiber_transitions_with_the_spawning_operation_as_trigger() {
    let runtime = core::Runtime::new(tokio::runtime::Handle::current());
    let recorder = Arc::new(Recorder::default());
    runtime.install_lifecycle_hooks(recorder.clone()).unwrap();
    assert_eq!(
        runtime.install_lifecycle_hooks(Arc::new(Recorder::default())),
        Err(core::HooksInstalled)
    );

    let inside = Arc::new(Mutex::new(None));
    let captured = inside.clone();
    let plugin = FunctionPlugin::new("traced", move |ctx: core::PluginRunContext, _: Arc<()>| {
        let captured = captured.clone();
        async move {
            *captured.lock().unwrap() = Some(ctx.context().current_operation().cloned());
            Ok::<_, Infallible>(())
        }
    });
    let trigger = operation(7, 11);
    let fiber = runtime
        .operation_authority()
        .enter(&runtime.context(), trigger.clone())
        .spawn(core::PreparedPlugin::prepare(plugin, ()).unwrap())
        .await
        .unwrap();
    fiber.settle().await.unwrap();
    // 插件回调不以拉起它的操作为父。
    assert_eq!(*inside.lock().unwrap(), Some(None));

    fiber.dispose().await.unwrap();
    let id = fiber.id();
    eventually(|| recorder.seen().contains(&Seen::Removed(id))).await;

    let fibers: Vec<_> = recorder
        .seen()
        .into_iter()
        .filter_map(|seen| match seen {
            Seen::Fiber {
                plugin,
                previous,
                current,
                trigger,
            } => {
                assert_eq!(plugin, "traced");
                Some((previous, current, trigger))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        fibers.first(),
        Some(&(None, core::FiberState::Loading, Some(trigger.clone())))
    );
    assert!(
        fibers
            .iter()
            .all(|(_, _, seen)| seen.as_ref() == Some(&trigger))
    );
    let states: Vec<_> = fibers.iter().map(|(_, current, _)| *current).collect();
    for expected in [
        core::FiberState::Active,
        core::FiberState::Unloading,
        core::FiberState::Disposed,
    ] {
        assert!(states.contains(&expected), "{states:?}");
    }
    assert_eq!(states.last(), Some(&core::FiberState::Disposed));
}

#[tokio::test]
async fn hooks_pair_effect_setup_and_cleanup_under_one_identity() {
    let runtime = core::Runtime::new(tokio::runtime::Handle::current());
    let recorder = Arc::new(Recorder::default());
    runtime.install_lifecycle_hooks(recorder.clone()).unwrap();
    let plugin = FunctionPlugin::new(
        "effects",
        |ctx: core::PluginRunContext, _: Arc<()>| async move {
            let dispose = || || async { Ok::<_, Infallible>(()) };
            ctx.effect_named("watcher", move |_| Ok::<_, std::io::Error>(dispose()))
                .unwrap();
            let failed = ctx.effect_named("broken", move |_| {
                Err::<_, std::io::Error>(std::io::Error::other("no")).map(|()| dispose())
            });
            assert!(failed.is_err());
            let acquired = ctx.acquire("acquired", || {
                Err::<fn() -> std::future::Ready<Result<(), Infallible>>, _>(std::io::Error::other(
                    "no",
                ))
            });
            assert!(acquired.is_err());
            Ok::<_, Infallible>(())
        },
    );
    let fiber = runtime
        .context()
        .spawn(core::PreparedPlugin::prepare(plugin, ()).unwrap())
        .await
        .unwrap();
    fiber.settle().await.unwrap();
    fiber.dispose().await.unwrap();
    let fiber_id = fiber.id();
    eventually(|| recorder.seen().contains(&Seen::Removed(fiber_id))).await;

    let phases = |label: &str| -> Vec<(core::EffectId, core::EffectPhase)> {
        recorder
            .seen()
            .into_iter()
            .filter_map(|seen| match seen {
                Seen::Effect {
                    effect,
                    fiber,
                    label: seen,
                    phase,
                } if seen == label => {
                    assert_eq!(fiber, Some(fiber_id));
                    Some((effect, phase))
                }
                _ => None,
            })
            .collect()
    };
    let watcher = phases("watcher");
    let ids: Vec<_> = watcher.iter().map(|(id, _)| *id).collect();
    assert!(ids.windows(2).all(|pair| pair[0] == pair[1]), "{watcher:?}");
    assert_eq!(
        watcher.iter().map(|(_, phase)| *phase).collect::<Vec<_>>(),
        [
            core::EffectPhase::SetupStarted,
            core::EffectPhase::SetupFinished { succeeded: true },
            core::EffectPhase::CleanupStarted,
            core::EffectPhase::CleanupFinished(core::CleanupOutcome::Completed),
        ]
    );
    // 带执行体的 effect 按执行体的结果报告：执行体失败，执行完成即为失败。
    for label in ["broken", "acquired"] {
        let failed: Vec<_> = phases(label).into_iter().map(|(_, phase)| phase).collect();
        assert_eq!(
            failed[..2],
            [
                core::EffectPhase::SetupStarted,
                core::EffectPhase::SetupFinished { succeeded: false },
            ],
            "{label}"
        );
    }
}

#[tokio::test]
async fn current_operation_travels_with_derived_contexts_and_service_calls() {
    struct Echo;
    impl core::Service for Echo {
        const NAME: &'static str = "operation-echo";
    }
    let runtime = core::Runtime::new(tokio::runtime::Handle::current());
    let provider = FunctionPlugin::new(
        "provider",
        |ctx: core::PluginRunContext, _: Arc<()>| async move {
            ctx.provide(Arc::new(Echo)).unwrap();
            Ok::<_, Infallible>(())
        },
    );
    let fiber = runtime
        .context()
        .spawn(core::PreparedPlugin::prepare(provider, ()).unwrap())
        .await
        .unwrap();
    fiber.settle().await.unwrap();

    let current = operation(3, 5);
    let host = runtime
        .operation_authority()
        .enter(&runtime.context(), current.clone());
    assert_eq!(runtime.context().current_operation(), None);
    assert_eq!(
        host.with_base_url("base").current_operation(),
        Some(&current)
    );
    assert_eq!(host.root().current_operation(), Some(&current));

    let spawned = host.clone();
    let moved = tokio::spawn(async move { spawned.current_operation().cloned() })
        .await
        .unwrap();
    assert_eq!(moved, Some(current.clone()));

    let echo = host.get::<Echo>().unwrap();
    let seen = echo
        .call(|_, caller| caller.current_operation().cloned())
        .unwrap();
    assert_eq!(seen, Some(current));
}

fn effect_phases(recorder: &Recorder, label: &str) -> Vec<core::EffectPhase> {
    recorder
        .seen()
        .into_iter()
        .filter_map(|seen| match seen {
            Seen::Effect {
                label: seen, phase, ..
            } if seen == label => Some(phase),
            _ => None,
        })
        .collect()
}

#[test]
fn cleanup_dropped_by_executor_shutdown_reports_cancelled() {
    let executor = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let recorder = Arc::new(Recorder::default());
    let hooks = recorder.clone();
    executor.block_on(async move {
        let runtime = core::Runtime::new(tokio::runtime::Handle::current());
        runtime.install_lifecycle_hooks(hooks.clone()).unwrap();
        let plugin = FunctionPlugin::new(
            "stuck",
            |ctx: core::PluginRunContext, _: Arc<()>| async move {
                ctx.effect_named("stuck", |_| {
                    Ok::<_, std::io::Error>(std::future::pending::<Result<(), Infallible>>)
                })
                .unwrap();
                Ok::<_, Infallible>(())
            },
        );
        let fiber = runtime
            .context()
            .spawn(core::PreparedPlugin::prepare(plugin, ()).unwrap())
            .await
            .unwrap();
        fiber.settle().await.unwrap();
        tokio::spawn(async move { fiber.dispose().await });
        eventually(|| effect_phases(&hooks, "stuck").contains(&core::EffectPhase::CleanupStarted))
            .await;
    });
    drop(executor);
    assert_eq!(
        effect_phases(&recorder, "stuck"),
        [
            core::EffectPhase::SetupStarted,
            core::EffectPhase::SetupFinished { succeeded: true },
            core::EffectPhase::CleanupStarted,
            core::EffectPhase::CleanupFinished(core::CleanupOutcome::Cancelled),
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn effect_cleanup_may_start_before_its_setup_finishes() {
    let runtime = core::Runtime::new(tokio::runtime::Handle::current());
    let recorder = Arc::new(Recorder::default());
    runtime.install_lifecycle_hooks(recorder.clone()).unwrap();
    let saved = Arc::new(Mutex::new(None));
    let out = saved.clone();
    let plugin = FunctionPlugin::new("owner", move |ctx: core::PluginRunContext, _: Arc<()>| {
        *out.lock().unwrap() = Some(ctx);
        async { Ok::<_, Infallible>(()) }
    });
    let fiber = runtime
        .context()
        .spawn(core::PreparedPlugin::prepare(plugin, ()).unwrap())
        .await
        .unwrap();
    fiber.settle().await.unwrap();
    let ctx = saved.lock().unwrap().take().unwrap();
    let gate = Arc::new(tokio::sync::Notify::new());
    let wait = gate.clone();
    let _setup = ctx.effect_async_named("slow", move |_| async move {
        wait.notified().await;
        Ok::<_, Infallible>(|| async { Ok::<_, Infallible>(()) })
    });
    drop(ctx);
    let disposing = tokio::spawn(async move { fiber.dispose().await });
    eventually(|| effect_phases(&recorder, "slow").contains(&core::EffectPhase::CleanupStarted))
        .await;
    gate.notify_one();
    disposing.await.unwrap().unwrap();
    eventually(|| effect_phases(&recorder, "slow").len() == 4).await;
    let phases = effect_phases(&recorder, "slow");
    assert!(
        matches!(
            phases[..],
            [
                core::EffectPhase::SetupStarted,
                core::EffectPhase::CleanupStarted,
                core::EffectPhase::SetupFinished { .. },
                core::EffectPhase::CleanupFinished(_),
            ]
        ),
        "{phases:?}"
    );
}

async fn run_scope(
    context: core::Context,
    name: &str,
) -> (core::FiberHandle, core::PluginRunContext) {
    let (sent, received) = tokio::sync::oneshot::channel();
    let sent = Mutex::new(Some(sent));
    let plugin = FunctionPlugin::new(name, move |scope: core::PluginRunContext, _: Arc<()>| {
        let sent = sent.lock().unwrap().take().unwrap();
        async move {
            sent.send(scope).ok().unwrap();
            Ok::<_, Infallible>(())
        }
    });
    let fiber = context
        .spawn(core::PreparedPlugin::prepare(plugin, ()).unwrap())
        .await
        .unwrap();
    (fiber, received.await.unwrap())
}

#[tokio::test]
async fn adopted_cleanup_is_reported_under_the_receiving_fiber() {
    let runtime = core::Runtime::new(tokio::runtime::Handle::current());
    let recorder = Arc::new(Recorder::default());
    runtime.install_lifecycle_hooks(recorder.clone()).unwrap();
    let (old, old_scope) = run_scope(runtime.context(), "old").await;
    let (new, new_scope) = run_scope(runtime.context(), "new").await;
    let owned = old_scope
        .owned_cleanup("moved", || async { Ok::<_, Infallible>(()) })
        .unwrap();
    let adopted = new_scope.adopt_cleanup(owned.detach().unwrap()).unwrap();
    old.dispose().await.unwrap();
    new.dispose().await.unwrap();
    adopted.dispose().await.unwrap();

    // 执行归登记它的 Fiber，撤销归实际执行它的接收方，两段仍是同一个 effect。
    let moved: Vec<_> = recorder
        .seen()
        .into_iter()
        .filter_map(|seen| match seen {
            Seen::Effect {
                effect,
                fiber,
                label,
                phase,
            } if label == "moved" => Some((effect, fiber, phase)),
            _ => None,
        })
        .collect();
    let effect = moved[0].0;
    assert_eq!(
        moved,
        [
            (effect, Some(old.id()), core::EffectPhase::SetupStarted),
            (
                effect,
                Some(old.id()),
                core::EffectPhase::SetupFinished { succeeded: true }
            ),
            (effect, Some(new.id()), core::EffectPhase::CleanupStarted),
            (
                effect,
                Some(new.id()),
                core::EffectPhase::CleanupFinished(core::CleanupOutcome::Completed)
            ),
        ]
    );
}

#[tokio::test]
async fn a_replacement_instance_does_not_reuse_the_first_spawning_operation() {
    let runtime = core::Runtime::new(tokio::runtime::Handle::current());
    let recorder = Arc::new(Recorder::default());
    runtime.install_lifecycle_hooks(recorder.clone()).unwrap();
    let empty = |name: &'static str| {
        let plugin = FunctionPlugin::new(name, |_: core::PluginRunContext, _: Arc<()>| async {
            Ok::<_, Infallible>(())
        });
        core::PreparedPlugin::prepare(plugin, ()).unwrap()
    };
    let spawner = operation(7, 11);
    let first = runtime
        .operation_authority()
        .enter(&runtime.context(), spawner.clone())
        .spawn(empty("first"))
        .await
        .unwrap();
    first.settle().await.unwrap();
    let second = first.replace_instance(empty("second")).await.unwrap();
    second.settle().await.unwrap();

    let triggers = |name: &str| -> Vec<_> {
        recorder
            .seen()
            .into_iter()
            .filter_map(|seen| match seen {
                Seen::Fiber {
                    plugin, trigger, ..
                } if plugin == name => Some(trigger),
                _ => None,
            })
            .collect()
    };
    assert!(
        triggers("first")
            .iter()
            .all(|seen| seen.as_ref() == Some(&spawner))
    );
    // 替换不在任何操作里发起，新实例没有拉起方。
    let second = triggers("second");
    assert!(!second.is_empty());
    assert!(second.iter().all(Option::is_none), "{second:?}");
}

#[tokio::test]
async fn an_unfinished_async_setup_is_reported_failed_before_its_cleanup_finishes() {
    let runtime = core::Runtime::new(tokio::runtime::Handle::current());
    let recorder = Arc::new(Recorder::default());
    runtime.install_lifecycle_hooks(recorder.clone()).unwrap();
    let (fiber, scope) = run_scope(runtime.context(), "slow-owner").await;
    let mut acquiring = Box::pin(scope.acquire_async("slow", |_| {
        std::future::pending::<Result<(), std::io::Error>>()
    }));
    // 只轮询一次，让执行开始；之后调用方不再轮询，撤销独自走完。
    tokio::select! { biased;
        _ = &mut acquiring => unreachable!("setup never finishes"),
        () = std::future::ready(()) => {}
    }
    fiber.dispose().await.unwrap();
    let id = fiber.id();
    eventually(|| recorder.seen().contains(&Seen::Removed(id))).await;
    drop(acquiring);

    assert_eq!(
        effect_phases(&recorder, "slow"),
        [
            core::EffectPhase::SetupStarted,
            core::EffectPhase::CleanupStarted,
            core::EffectPhase::SetupFinished { succeeded: false },
            core::EffectPhase::CleanupFinished(core::CleanupOutcome::Completed),
        ]
    );
}
