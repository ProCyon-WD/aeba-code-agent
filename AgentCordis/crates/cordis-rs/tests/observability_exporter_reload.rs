//! 可观测说明书用例设计 2（UC-02）在 Cordis-RS 上的切面：部署方修改 collector 地址，导出器热重载。
//!
//! 导出器插件持有两项资源：导出连接，以及导出器登记。下发新地址后导出器 Fiber 卸载：按登记的
//! 相反顺序发起撤销，导出器登记正常结束，导出连接取消在途请求、到截止时间出错；随后导出器 Fiber
//! 重新加载，两项资源再次执行。可观测子系统只凭生命周期钩子就能得到卸载与加载的区间、撤销结果和 effect 持有数，
//! 持有数在重载前后相等，卸载后归零（AR-05）。

use cordis_rs as core;
use std::{
    convert::Infallible,
    io,
    sync::{Arc, Mutex},
    time::Duration,
};

/// 导出连接撤销时等待在途请求的截止时间。
const IN_FLIGHT_DEADLINE: Duration = Duration::from_secs(3);

struct Exporter;

impl core::Plugin for Exporter {
    /// collector 地址。
    type Config = Arc<str>;
    type Input = Arc<str>;
    type PrepareError = Infallible;
    type ApplyError = Infallible;
    fn name(&self) -> &str {
        "exporter"
    }
    fn prepare(&self, endpoint: Arc<str>) -> Result<Arc<str>, Infallible> {
        Ok(endpoint)
    }
    async fn apply(
        &self,
        ctx: core::PluginRunContext,
        endpoint: &Arc<str>,
    ) -> Result<(), Infallible> {
        let endpoint = endpoint.clone();
        // 导出连接：连上 collector；撤销时取消在途请求，到截止时间仍未结束则报错。
        ctx.effect_async_named("export connection", move |_| async move {
            Ok::<_, Infallible>(move || async move {
                tokio::time::timeout(IN_FLIGHT_DEADLINE, std::future::pending::<()>())
                    .await
                    .map_err(|_| {
                        io::Error::other(format!("in-flight export to {endpoint} cancelled"))
                    })
            })
        })
        .await
        .unwrap();
        // 导出器登记。
        ctx.log_exporter(Default::default(), |_| {}).unwrap();
        Ok(())
    }
}

#[derive(Clone, Debug)]
enum Seen {
    Transition(core::FiberId, core::FiberState),
    Removed(core::FiberId),
    Effect {
        fiber: Option<core::FiberId>,
        label: String,
        phase: core::EffectPhase,
    },
}

#[derive(Default)]
struct Recorder(Mutex<Vec<Seen>>);

impl core::LifecycleHooks for Recorder {
    fn fiber_transition(&self, transition: &core::FiberTransition<'_>) {
        self.0
            .lock()
            .unwrap()
            .push(Seen::Transition(transition.fiber_id, transition.current));
    }
    fn fiber_removed(&self, fiber_id: core::FiberId) {
        self.0.lock().unwrap().push(Seen::Removed(fiber_id));
    }
    fn effect(&self, event: &core::EffectEvent<'_>) {
        self.0.lock().unwrap().push(Seen::Effect {
            fiber: event.fiber_id,
            label: event.label.into(),
            phase: event.phase,
        });
    }
}

impl Recorder {
    fn len(&self) -> usize {
        self.0.lock().unwrap().len()
    }
    fn events(&self) -> Vec<Seen> {
        self.0.lock().unwrap().clone()
    }
    /// 只凭钩子算出的持有数：执行成功的 effect 数减去撤销完成的 effect 数。
    fn held(&self, fiber_id: core::FiberId) -> i64 {
        self.events()
            .iter()
            .map(|seen| match seen {
                Seen::Effect {
                    fiber: Some(fiber),
                    phase,
                    ..
                } if *fiber == fiber_id => match phase {
                    core::EffectPhase::SetupFinished { succeeded: true } => 1,
                    core::EffectPhase::CleanupFinished(_) => -1,
                    _ => 0,
                },
                _ => 0,
            })
            .sum()
    }
}

#[tokio::test(start_paused = true)]
async fn exporter_reload_on_new_collector_address_is_observable_from_hooks() {
    let runtime = core::Runtime::new(tokio::runtime::Handle::current());
    let recorder = Arc::new(Recorder::default());
    runtime.install_lifecycle_hooks(recorder.clone()).unwrap();

    let fiber = runtime
        .context()
        .spawn(core::PreparedPlugin::prepare(Exporter, "http://collector-a".into()).unwrap())
        .await
        .unwrap();
    fiber.settle().await.unwrap();
    let fiber_id = fiber.id();
    let held_before = recorder.held(fiber_id);

    // 部署方下发新的 collector 地址。
    let reload_from = recorder.len();
    fiber
        .update::<Exporter>("http://collector-b".into())
        .await
        .unwrap();
    fiber.settle().await.unwrap();
    let reload = recorder.events()[reload_from..].to_vec();

    // 卸载：按登记的相反顺序发起撤销，后登记的导出器登记先发起、正常结束；导出连接到截止时间出错。
    // 两项撤销是否重叠不在此核对。
    let cleanup = |label: &str| {
        reload
            .iter()
            .enumerate()
            .filter_map(|(index, seen)| match seen {
                Seen::Effect {
                    label: seen_label,
                    phase,
                    ..
                } if seen_label == label => Some((index, *phase)),
                _ => None,
            })
            .filter(|(_, phase)| {
                matches!(
                    phase,
                    core::EffectPhase::CleanupStarted | core::EffectPhase::CleanupFinished(_)
                )
            })
            .collect::<Vec<_>>()
    };
    let connection = cleanup("export connection");
    let registration = cleanup("logger exporter");
    assert_eq!(connection.len(), 2, "{reload:#?}");
    assert_eq!(registration.len(), 2, "{reload:#?}");
    assert!(registration[0].0 < connection[0].0, "{reload:#?}");
    assert!(matches!(
        connection[1].1,
        core::EffectPhase::CleanupFinished(core::CleanupOutcome::Failed)
    ));
    assert!(matches!(
        registration[1].1,
        core::EffectPhase::CleanupFinished(core::CleanupOutcome::Completed)
    ));

    // 重新加载：Fiber 回到 Active，两项资源再次执行。持有数与重载前相等。
    assert!(reload.iter().any(|seen| matches!(
        seen,
        Seen::Transition(id, core::FiberState::Active) if *id == fiber_id
    )));
    for label in ["export connection", "logger exporter"] {
        assert!(
            reload.iter().any(|seen| matches!(
                seen,
                Seen::Effect {
                    label: seen_label,
                    phase: core::EffectPhase::SetupFinished { succeeded: true },
                    ..
                } if seen_label == label
            )),
            "{label} not reported as executed on reload: {reload:#?}"
        );
    }
    assert_eq!(recorder.held(fiber_id), held_before);

    // 卸载后持有数归零。
    fiber.dispose().await.unwrap();
    tokio::time::timeout(Duration::from_secs(10), async {
        while !recorder
            .events()
            .iter()
            .any(|seen| matches!(seen, Seen::Removed(id) if *id == fiber_id))
        {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("removal reported");
    assert_eq!(recorder.held(fiber_id), 0);
}
