//! 可观测场景：多线程执行器上并发的工具调用期间重启提供方，再卸载。
//!
//! 一个场景里核对当前操作的传播与隔离、Fiber 迁移的顺序、插件运行脱离拉起方，
//! 以及 effect 执行与撤销的配对和卸载后持有数归零。钩子只做内存追加。

use cordis_rs::{self as core, sdk::FunctionPlugin};
use std::{
    collections::HashMap,
    convert::Infallible,
    sync::{Arc, Mutex},
};

struct Tool;
impl core::Service for Tool {
    const NAME: &'static str = "scenario.tool";
}

#[derive(Clone, Debug)]
enum Seen {
    Transition {
        fiber: core::FiberId,
        current: core::FiberState,
        revision: u64,
        trigger: Option<core::OperationContext>,
    },
    Removed(core::FiberId),
    Effect(core::EffectId, core::EffectPhase),
}

#[derive(Default)]
struct Recorder(Mutex<Vec<Seen>>);

impl core::LifecycleHooks for Recorder {
    fn fiber_transition(&self, transition: &core::FiberTransition<'_>) {
        self.0.lock().unwrap().push(Seen::Transition {
            fiber: transition.fiber_id,
            current: transition.current,
            revision: transition.revision,
            trigger: transition.trigger.cloned(),
        });
    }
    fn fiber_removed(&self, fiber_id: core::FiberId) {
        self.0.lock().unwrap().push(Seen::Removed(fiber_id));
    }
    fn effect(&self, event: &core::EffectEvent<'_>) {
        self.0
            .lock()
            .unwrap()
            .push(Seen::Effect(event.effect, event.phase));
    }
}

fn operation(trace: u8, id: u64) -> core::OperationContext {
    core::OperationContext::new(
        core::TraceId::from_bytes([trace; 16]).unwrap(),
        core::OperationId::new(id).unwrap(),
        core::TraceFlags::SAMPLED,
    )
}

const CALLS: u64 = 64;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_calls_restart_and_unload_keep_operations_and_hook_order() {
    let runtime = core::Runtime::new(tokio::runtime::Handle::current());
    let recorder = Arc::new(Recorder::default());
    runtime.install_lifecycle_hooks(recorder.clone()).unwrap();

    let records = Arc::new(Mutex::new(Vec::new()));
    let sink = records.clone();
    let _export = runtime
        .context()
        .logger_service()
        .exporter(Default::default(), move |record| {
            // 只收本场景工具调用写的日志，框架自身的日志不参与核对。
            if let Some(core::LogValue::Text(text)) = record.args.first()
                && text.starts_with("call ")
            {
                sink.lock()
                    .unwrap()
                    .push((text.clone(), record.operation.clone()));
            }
        });

    let runs = Arc::new(Mutex::new(Vec::new()));
    let seen_runs = runs.clone();
    let provider = FunctionPlugin::new("tool", move |ctx: core::PluginRunContext, _: Arc<()>| {
        let seen_runs = seen_runs.clone();
        async move {
            seen_runs
                .lock()
                .unwrap()
                .push(ctx.context().current_operation().cloned());
            ctx.effect_named("connection", |_| {
                Ok::<_, Infallible>(|| async { Ok::<_, Infallible>(()) })
            })
            .unwrap();
            ctx.effect_async_named("cache", |_| async {
                tokio::task::yield_now().await;
                Ok::<_, Infallible>(|| async { Ok::<_, Infallible>(()) })
            })
            .await
            .unwrap();
            ctx.provide(Arc::new(Tool)).unwrap();
            Ok::<_, Infallible>(())
        }
    });

    let spawner = operation(1, 1);
    let authority = runtime.operation_authority();
    let fiber = authority
        .enter(&runtime.context(), spawner.clone())
        .spawn(core::PreparedPlugin::prepare(provider, ()).unwrap())
        .await
        .unwrap();
    fiber.settle().await.unwrap();

    // 至少一个调用进入服务回调之后才重启，避免所有调用都落在提供方撤回的间隙里。
    let entered = Arc::new(tokio::sync::Notify::new());
    let calls: Vec<_> = (1..=CALLS)
        .map(|call| {
            let ctx = authority.enter(&runtime.context(), operation(2, call));
            let entered = entered.clone();
            tokio::spawn(async move {
                tokio::task::yield_now().await;
                let Ok(tool) = ctx.get::<Tool>() else {
                    return false;
                };
                let spawned = tool.call(|_, caller| {
                    caller.logger().info(format!("call {call}"));
                    entered.notify_one();
                    let caller = caller.clone();
                    tokio::spawn(async move {
                        caller.logger().info(format!("call {call} spawned"));
                    })
                });
                match spawned {
                    Ok(task) => task.await.is_ok(),
                    Err(_) => false,
                }
            })
        })
        .collect();
    entered.notified().await;
    fiber.restart().await.unwrap();
    let mut completed = 0;
    for call in calls {
        completed += usize::from(call.await.unwrap());
    }
    fiber.settle().await.unwrap();
    fiber.dispose().await.unwrap();
    let fiber_id = fiber.id();
    tokio::time::timeout(std::time::Duration::from_secs(3), async {
        while !recorder
            .0
            .lock()
            .unwrap()
            .iter()
            .any(|seen| matches!(seen, Seen::Removed(id) if *id == fiber_id))
        {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("removal reported");

    // 当前操作随 Context 传播：并发调用的日志各自带上自己的操作，spawn 之后也一样。
    assert!(completed > 0);
    let records = records.lock().unwrap();
    assert_eq!(records.len(), completed * 2);
    for (text, recorded) in records.iter() {
        let call: u64 = text
            .trim_start_matches("call ")
            .trim_end_matches(" spawned")
            .parse()
            .unwrap();
        assert_eq!(recorded.as_ref(), Some(&operation(2, call)), "{text}");
    }

    // 插件运行脱离拉起它的操作：每次运行都拿不到它，拉起方只作为迁移的触发方。
    let runs = runs.lock().unwrap();
    assert_eq!(runs.len(), 2);
    assert!(runs.iter().all(Option::is_none));

    let seen = recorder.0.lock().unwrap().clone();
    let mut revisions = Vec::new();
    let mut removed_after_disposed = false;
    for event in &seen {
        match event {
            Seen::Transition {
                fiber,
                current,
                revision,
                trigger,
            } if *fiber == fiber_id => {
                assert_eq!(trigger.as_ref(), Some(&spawner));
                revisions.push((*revision, *current));
            }
            Seen::Removed(id) if *id == fiber_id => {
                removed_after_disposed =
                    matches!(revisions.last(), Some((_, core::FiberState::Disposed)));
            }
            _ => {}
        }
    }
    // 钩子在状态变化处同步执行，同一 Fiber 的迁移按提交顺序到达，移除在 Disposed 之后。
    assert!(
        revisions.windows(2).all(|pair| pair[0].0 < pair[1].0),
        "{revisions:?}"
    );
    assert!(removed_after_disposed, "{revisions:?}");

    // 每个 effect：执行至多一次完成，撤销恰好一对，撤销完成是最后一个事件；卸载后持有数为 0。
    let mut effects: HashMap<core::EffectId, Vec<core::EffectPhase>> = HashMap::new();
    for event in &seen {
        if let Seen::Effect(id, phase) = event {
            effects.entry(*id).or_default().push(*phase);
        }
    }
    assert!(!effects.is_empty());
    for (id, phases) in &effects {
        let count =
            |wanted: fn(&core::EffectPhase) -> bool| phases.iter().filter(|p| wanted(p)).count();
        let setups = count(|p| matches!(p, core::EffectPhase::SetupStarted));
        assert!(setups <= 1, "{id:?} {phases:?}");
        assert_eq!(
            count(|p| matches!(p, core::EffectPhase::SetupFinished { .. })),
            setups,
            "{id:?} {phases:?}"
        );
        assert_eq!(
            count(|p| matches!(p, core::EffectPhase::CleanupStarted)),
            1,
            "{id:?} {phases:?}"
        );
        assert!(
            matches!(
                phases.last(),
                Some(core::EffectPhase::CleanupFinished(
                    core::CleanupOutcome::Completed
                ))
            ),
            "{id:?} {phases:?}"
        );
    }
}
