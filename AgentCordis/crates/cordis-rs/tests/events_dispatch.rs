use cordis_rs::{
    CallbackError, Context, DispatchError, DispatchMode, Event, EventRouting, FiberHandle,
    Listener, ListenerOptions, PluginRunContext, Runtime, sdk::FunctionPlugin,
};
use futures_util::future::join_all;
use std::{
    convert::Infallible,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::sync::Notify;

struct Ask;
impl Event for Ask {
    const NAME: &'static str = "events-dispatch.ask";
    type Args = u32;
    type Output = Reply;
}

#[derive(Debug, PartialEq)]
struct Reply(u32);

async fn owner(root: &Context) -> (FiberHandle, PluginRunContext) {
    let saved = Arc::new(Mutex::new(None));
    let export = saved.clone();
    let fiber = root
        .plugin(
            FunctionPlugin::new("reply provider", move |ctx, _: Arc<()>| {
                *export.lock().unwrap() = Some(ctx);
                async { Ok::<_, Infallible>(()) }
            }),
            (),
        )
        .await
        .unwrap();
    let context = saved.lock().unwrap().take().unwrap();
    (fiber, context)
}

#[tokio::test]
async fn collect_runs_concurrently_and_returns_non_clone_values_in_dispatch_order() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let (fiber, ctx) = owner(&root).await;
    let release = Arc::new(Notify::new());
    let first = release.clone();
    ctx.on::<Ask>(Listener::new(move |_, input| {
        let first = first.clone();
        async move {
            first.notified().await;
            Ok(Reply(input + 1))
        }
    }))
    .unwrap();
    ctx.on::<Ask>(Listener::new(move |_, input| {
        release.notify_one();
        async move { Ok(Reply(input + 2)) }
    }))
    .unwrap();
    let dispatch = root
        .events()
        .dispatch::<Ask>(DispatchMode::Parallel, 10)
        .unwrap();
    let replies = tokio::time::timeout(Duration::from_secs(2), dispatch.collect())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(replies, [Reply(11), Reply(12)]);
    fiber.dispose().await.unwrap();
}

#[tokio::test]
async fn callback_iteration_preserves_values_absence_errors_and_registration_identity() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let (fiber, ctx) = owner(&root).await;
    ctx.on::<Ask>(Listener::sync(|_, input| Ok(Reply(input))))
        .unwrap();
    ctx.on::<Ask>(Listener::new(|_, _| async {
        Err(CallbackError::new("provider failed"))
    }))
    .unwrap();
    ctx.on::<Ask>(Listener::observer_sync(|_, _| Ok(())))
        .unwrap();
    let callbacks = root
        .events()
        .dispatch::<Ask>(DispatchMode::Emit, 7)
        .unwrap()
        .into_callbacks();
    assert_eq!(callbacks.len(), 3);
    assert!(
        callbacks
            .iter()
            .all(|callback| callback.info().owner() == Some(fiber.id()))
    );
    let failed_registration = callbacks[1].info().registration();
    let mut results = join_all(callbacks.into_iter().map(|callback| callback.call())).await;
    assert_eq!(results.remove(0).unwrap(), Some(Reply(7)));
    let failure = results.remove(0).unwrap_err();
    assert_eq!(failure.registration, failed_registration);
    assert_eq!(failure.error.to_string(), "provider failed");
    assert_eq!(results.remove(0).unwrap(), None);
    fiber.dispose().await.unwrap();
}

#[tokio::test]
async fn collect_skips_missing_values_without_treating_zero_as_a_bail_value() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    assert!(
        root.events()
            .dispatch::<Ask>(DispatchMode::Parallel, 0)
            .unwrap()
            .collect()
            .await
            .unwrap()
            .is_empty()
    );
    let (fiber, ctx) = owner(&root).await;
    ctx.on::<Ask>(Listener::observer(|_, _| async { Ok(()) }))
        .unwrap();
    ctx.on::<Ask>(Listener::responder_sync(|_, _| Ok(None)))
        .unwrap();
    ctx.on::<Ask>(Listener::sync(|_, input| Ok(Reply(input))))
        .unwrap();
    let replies = root
        .events()
        .dispatch::<Ask>(DispatchMode::Emit, 0)
        .unwrap()
        .collect()
        .await
        .unwrap();
    assert_eq!(replies, [Reply(0)]);
    fiber.dispose().await.unwrap();
}

#[tokio::test]
async fn collect_settles_all_callbacks_and_aggregates_errors_in_dispatch_order() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let (fiber, ctx) = owner(&root).await;
    let called = Arc::new(AtomicUsize::new(0));
    let first = called.clone();
    ctx.on::<Ask>(Listener::sync(move |_, _| {
        first.fetch_add(1, Ordering::SeqCst);
        Err(CallbackError::new("first failure"))
    }))
    .unwrap();
    let second = called.clone();
    ctx.on::<Ask>(Listener::new(move |_, _| {
        let second = second.clone();
        async move {
            cordis_rs::sdk::yield_now().await;
            second.fetch_add(1, Ordering::SeqCst);
            Err(CallbackError::new("second failure"))
        }
    }))
    .unwrap();
    let third = called.clone();
    ctx.on::<Ask>(Listener::sync(move |_, input| {
        third.fetch_add(1, Ordering::SeqCst);
        Ok(Reply(input))
    }))
    .unwrap();
    let dispatch = root
        .events()
        .dispatch::<Ask>(DispatchMode::Parallel, 9)
        .unwrap();
    let ids: Vec<_> = dispatch
        .listeners()
        .map(|info| info.registration())
        .collect();
    let DispatchError::Callbacks(failures) = dispatch.collect().await.unwrap_err() else {
        panic!("expected aggregated callback errors");
    };
    assert_eq!(called.load(Ordering::SeqCst), 3);
    assert_eq!(
        failures
            .iter()
            .map(|failure| failure.registration)
            .collect::<Vec<_>>(),
        ids[..2]
    );
    fiber.dispose().await.unwrap();
}

#[tokio::test]
async fn dropping_uncalled_callbacks_releases_retention_without_consuming_once() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let (fiber, ctx) = owner(&root).await;
    let called = Arc::new(AtomicUsize::new(0));
    let count = called.clone();
    ctx.once::<Ask>(Listener::sync(move |_, input| {
        count.fetch_add(1, Ordering::SeqCst);
        Ok(Reply(input))
    }))
    .unwrap();
    let callbacks = root
        .events()
        .dispatch::<Ask>(DispatchMode::Emit, 1)
        .unwrap()
        .into_callbacks();
    assert_eq!(callbacks.len(), 1);
    drop(callbacks);
    assert_eq!(called.load(Ordering::SeqCst), 0);
    root.parallel::<Ask>(2).await.unwrap();
    root.parallel::<Ask>(3).await.unwrap();
    assert_eq!(called.load(Ordering::SeqCst), 1);
    fiber.dispose().await.unwrap();
}

#[tokio::test]
async fn unsupported_callback_roles_preserve_once_until_waterfall_executes_them() {
    for around in [false, true] {
        let runtime = Runtime::new(tokio::runtime::Handle::current());
        let root = runtime.context();
        let (fiber, ctx) = owner(&root).await;
        let called = Arc::new(AtomicUsize::new(0));
        let count = called.clone();
        let listener = if around {
            Listener::around(move |_, input, next| {
                let count = count.clone();
                Box::pin(async move {
                    count.fetch_add(1, Ordering::SeqCst);
                    next.run(input + 1).await
                })
            })
        } else {
            Listener::mapper(move |_, input| {
                let count = count.clone();
                async move {
                    count.fetch_add(1, Ordering::SeqCst);
                    Ok(input + 1)
                }
            })
        };
        ctx.once::<Ask>(listener).unwrap();
        let callback = root
            .events()
            .dispatch::<Ask>(DispatchMode::Waterfall, 3)
            .unwrap()
            .into_iter()
            .next()
            .unwrap();
        let registration = callback.info().registration();
        let failure = callback.call().await.unwrap_err();
        assert_eq!(failure.registration, registration);
        assert_eq!(called.load(Ordering::SeqCst), 0);
        for expected in [Reply(4), Reply(3)] {
            let reply = root
                .events()
                .dispatch::<Ask>(DispatchMode::Waterfall, 3)
                .unwrap()
                .waterfall(|value| async move { Ok(Reply(value)) })
                .await
                .unwrap();
            assert_eq!(reply, expected, "around={around}");
        }
        assert_eq!(called.load(Ordering::SeqCst), 1);
        fiber.dispose().await.unwrap();
    }
}

#[tokio::test]
async fn callback_calls_start_immediately_and_survive_a_dropped_wait() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let (fiber, ctx) = owner(&root).await;
    let entered = Arc::new(AtomicUsize::new(0));
    let release = Arc::new(Notify::new());
    let finished = Arc::new(Notify::new());
    let (count, gate, done) = (entered.clone(), release.clone(), finished.clone());
    ctx.on::<Ask>(Listener::new(move |_, input| {
        let (count, gate, done) = (count.clone(), gate.clone(), done.clone());
        async move {
            count.fetch_add(1, Ordering::SeqCst);
            gate.notified().await;
            done.notify_one();
            Ok(Reply(input))
        }
    }))
    .unwrap();
    let callback = root
        .events()
        .dispatch::<Ask>(DispatchMode::Emit, 8)
        .unwrap()
        .into_iter()
        .next()
        .unwrap();
    let waiting = callback.call();
    assert_eq!(entered.load(Ordering::SeqCst), 1);
    drop(waiting);
    release.notify_one();
    tokio::time::timeout(Duration::from_secs(2), finished.notified())
        .await
        .unwrap();
    fiber.dispose().await.unwrap();
}

#[tokio::test]
async fn facade_preserves_the_selected_context_routing() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let (fiber, ctx) = owner(&root).await;
    ctx.on::<Ask>(Listener::sync(|_, _| Ok(Reply(1))).options(ListenerOptions::scoped()))
        .unwrap();
    ctx.on::<Ask>(Listener::sync(|_, _| Ok(Reply(2))).options(ListenerOptions::global()))
        .unwrap();
    let replies = root
        .with_event_routing(EventRouting::GlobalOnly)
        .events()
        .dispatch::<Ask>(DispatchMode::Parallel, 0)
        .unwrap()
        .collect()
        .await
        .unwrap();
    assert_eq!(replies, [Reply(2)]);
    fiber.dispose().await.unwrap();
}

#[tokio::test]
async fn collecting_a_query_capture_rejects_the_mode_without_consuming_once() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let (fiber, ctx) = owner(&root).await;
    ctx.once::<Ask>(Listener::sync(|_, input| Ok(Reply(input))))
        .unwrap();
    let error = root
        .events()
        .dispatch::<Ask>(DispatchMode::Serial, 4)
        .unwrap()
        .collect()
        .await
        .unwrap_err();
    assert!(matches!(error, DispatchError::WrongMode { .. }));
    assert_eq!(
        root.events()
            .dispatch::<Ask>(DispatchMode::Parallel, 5)
            .unwrap()
            .collect()
            .await
            .unwrap(),
        [Reply(5)]
    );
    fiber.dispose().await.unwrap();
}

#[tokio::test]
async fn captured_callback_keeps_a_retiring_provider_until_called_or_dropped() {
    for invoke in [false, true] {
        let runtime = Runtime::new(tokio::runtime::Handle::current());
        let root = runtime.context();
        let (fiber, ctx) = owner(&root).await;
        ctx.on::<Ask>(Listener::sync(|_, input| Ok(Reply(input))))
            .unwrap();
        let callback = root
            .events()
            .dispatch::<Ask>(DispatchMode::Emit, 7)
            .unwrap()
            .into_iter()
            .next()
            .unwrap();
        fiber.request_retire();
        assert!(
            root.events()
                .dispatch::<Ask>(DispatchMode::Emit, 0)
                .unwrap()
                .is_empty()
        );
        let mut retirement = Box::pin(fiber.retire());
        assert!(
            tokio::time::timeout(Duration::from_millis(30), &mut retirement)
                .await
                .is_err()
        );
        if invoke {
            assert_eq!(callback.call().await.unwrap(), Some(Reply(7)));
        } else {
            drop(callback);
        }
        let report = tokio::time::timeout(Duration::from_secs(2), retirement)
            .await
            .unwrap()
            .unwrap();
        assert!(report.cleanup_failures.is_empty());
    }
}

#[tokio::test]
async fn dropped_collect_wait_still_settles_all_callbacks_and_releases_the_provider() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let (fiber, ctx) = owner(&root).await;
    let entered = Arc::new(AtomicUsize::new(0));
    let finished = Arc::new(AtomicUsize::new(0));
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    for _ in 0..2 {
        let (entered, finished, gate) = (entered.clone(), finished.clone(), gate.clone());
        ctx.on::<Ask>(Listener::new(move |_, input| {
            let (entered, finished, gate) = (entered.clone(), finished.clone(), gate.clone());
            async move {
                entered.fetch_add(1, Ordering::SeqCst);
                gate.acquire().await.unwrap().forget();
                finished.fetch_add(1, Ordering::SeqCst);
                Ok(Reply(input))
            }
        }))
        .unwrap();
    }
    let waiting = root
        .events()
        .dispatch::<Ask>(DispatchMode::Parallel, 3)
        .unwrap()
        .collect();
    assert_eq!(entered.load(Ordering::SeqCst), 2);
    drop(waiting);
    fiber.request_retire();
    gate.add_permits(2);
    tokio::time::timeout(Duration::from_secs(2), fiber.retire())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(finished.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn callbacks_bind_checked_arguments_and_exclude_later_registrations() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let (fiber, ctx) = owner(&root).await;
    let checks = Arc::new(AtomicUsize::new(0));
    let count = checks.clone();
    ctx.on_dispatch::<Ask, _>(ListenerOptions::global(), move |request| {
        count.fetch_add(1, Ordering::SeqCst);
        assert_eq!(request.mode(), DispatchMode::Emit);
        let input = *request.args();
        Ok(request.with_args(input + 10))
    })
    .unwrap();
    ctx.on::<Ask>(Listener::sync(|_, input| Ok(Reply(input))))
        .unwrap();
    let captured = root
        .events()
        .dispatch::<Ask>(DispatchMode::Emit, 2)
        .unwrap();
    assert_eq!(*captured.args(), 12);
    ctx.on::<Ask>(Listener::sync(|_, _| panic!("registered after capture")))
        .unwrap();
    let results = join_all(captured.into_iter().map(|callback| callback.call())).await;
    assert_eq!(results.len(), 1);
    assert_eq!(
        results.into_iter().next().unwrap().unwrap(),
        Some(Reply(12))
    );
    assert_eq!(checks.load(Ordering::SeqCst), 1);
    fiber.dispose().await.unwrap();
}

#[tokio::test]
async fn a_panicking_callback_does_not_skip_later_results() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    let (fiber, ctx) = owner(&root).await;
    ctx.on::<Ask>(Listener::sync(|_, _| panic!("callback panic")))
        .unwrap();
    ctx.on::<Ask>(Listener::sync(|_, input| Ok(Reply(input))))
        .unwrap();
    let callbacks = root
        .events()
        .dispatch::<Ask>(DispatchMode::Parallel, 6)
        .unwrap();
    let results = join_all(callbacks.into_iter().map(|callback| callback.call())).await;
    assert!(results[0].is_err());
    assert_eq!(results.into_iter().nth(1).unwrap().unwrap(), Some(Reply(6)));
    fiber.dispose().await.unwrap();
}
