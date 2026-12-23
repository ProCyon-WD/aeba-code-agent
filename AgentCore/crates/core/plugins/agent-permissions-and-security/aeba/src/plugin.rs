//! Trusted host entry. The service and both subscriptions retire with this fiber.
mod collector;
mod factory;
pub use factory::{Activation, Factory};

use crate::{matcher, store::Store};
use collector::{Evidence, Pending};
use cordis_plugin_sdk::{InjectSpec, Listener, ListenerOptions, Plugin, PluginRunContext};
use permission_contracts::{
    BoxFuture, PermissionRuleFallback, PermissionRuleFallbackService, RuleFallbackDecision,
    RuleFallbackError, RuleFallbackRequest,
    events::{PermissionRequestAsked, PermissionRequestResolved},
};
use std::{
    convert::Infallible,
    io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use tokio::sync::{mpsc, oneshot};

pub struct AebaPlugin;
struct Backend {
    jobs: mpsc::Sender<Job>,
    // If a rejection could not be recorded, do not keep using stale grants.
    // Only the current plugin generation is disabled. Original approval stays live.
    suspended: Arc<AtomicBool>,
}
type Decision = Result<RuleFallbackDecision, RuleFallbackError>;

enum Job {
    Check(Box<RuleFallbackRequest>, oneshot::Sender<Decision>),
    Reply(Evidence),
}

impl PermissionRuleFallback for Backend {
    fn evaluate<'a>(&'a self, request: &'a RuleFallbackRequest) -> BoxFuture<'a, Decision> {
        Box::pin(async move {
            if self.suspended.load(Ordering::Acquire) || !matcher::eligible(request) {
                return Ok(RuleFallbackDecision::Abstain);
            }
            let (tx, rx) = oneshot::channel();
            self.jobs
                .try_send(Job::Check(Box::new(request.clone()), tx))
                .map_err(|_| RuleFallbackError)?;
            let decision = rx.await.map_err(|_| RuleFallbackError)??;
            if self.suspended.load(Ordering::Acquire) {
                return Ok(RuleFallbackDecision::Abstain);
            }
            Ok(decision)
        })
    }
}

fn check(
    dir: &Path,
    pending: &Mutex<Pending>,
    request: &RuleFallbackRequest,
    reply: &oneshot::Sender<Decision>,
) -> Decision {
    // No deployment side effects before the local operator initializes AEBA.
    if reply.is_closed() || !dir.exists() {
        return Ok(RuleFallbackDecision::Abstain);
    }
    let mut db = Store::open(dir).map_err(|_| RuleFallbackError)?;
    if !db.enabled().map_err(|_| RuleFallbackError)? {
        return Ok(RuleFallbackDecision::Abstain);
    }
    let Some(key) = matcher::key(request, dir) else {
        return Ok(RuleFallbackDecision::Abstain);
    };
    if reply.is_closed() {
        return Err(RuleFallbackError);
    }
    let grant = if request.is_recheck {
        db.peek(&key)
    } else {
        db.lookup(&key)
    }
    .map_err(|_| RuleFallbackError)?;
    if !request.is_recheck && !reply.is_closed() {
        pending
            .lock()
            .map_err(|_| RuleFallbackError)?
            .track(request, key);
    }
    Ok(if grant.is_some() {
        RuleFallbackDecision::Allow
    } else {
        RuleFallbackDecision::Abstain
    })
}

impl Plugin for AebaPlugin {
    type Config = PathBuf;
    type Input = Self::Config;
    type PrepareError = Infallible;
    type ApplyError = io::Error;

    fn name(&self) -> &str {
        "codeagent.aeba"
    }
    fn prepare(&self, config: Self::Config) -> Result<Self::Input, Self::PrepareError> {
        Ok(config)
    }
    fn inject(&self, _: &Self::Input) -> InjectSpec {
        InjectSpec::none()
    }

    async fn apply(&self, ctx: PluginRunContext, dir: &PathBuf) -> io::Result<()> {
        let pending = Arc::new(Mutex::new(Pending::default()));
        let (tx, mut rx) = mpsc::channel(256);
        let asked = pending.clone();
        ctx.on(
            Listener::<PermissionRequestAsked>::observer_sync(move |_, event| {
                if let Ok(mut state) = asked.lock() {
                    state.asked(&event);
                }
                Ok(())
            })
            .options(ListenerOptions::global()),
        )
        .map_err(io::Error::other)?;
        let resolved = pending.clone();
        let replies = tx.clone();
        let suspended = Arc::new(AtomicBool::new(false));
        let on_overload = suspended.clone();
        ctx.on(
            Listener::<PermissionRequestResolved>::observer_sync(move |_, event| {
                if let Ok(mut state) = resolved.lock()
                    && let Some(evidence) = state.resolved(&event)
                {
                    let rejection = !evidence.approved;
                    if replies.try_send(Job::Reply(evidence)).is_err() && rejection {
                        on_overload.store(true, Ordering::Release);
                    }
                }
                Ok(())
            })
            .options(ListenerOptions::global()),
        )
        .map_err(io::Error::other)?;

        // Serialize replies and lookups, including approval rechecks, without
        // blocking the Cordis dispatcher on SQLite or filesystem operations.
        let dir = dir.clone();
        let cancelled = ctx.cancellation();
        let on_failure = suspended.clone();
        ctx.spawn_task(async move {
            loop {
                let job = tokio::select! {
                    _ = cancelled.cancelled() => break,
                    Some(job) = rx.recv() => job,
                    else => break,
                };
                let (dir, pending) = (dir.clone(), pending.clone());
                let processed = tokio::task::spawn_blocking(move || match job {
                    Job::Check(request, reply) => {
                        let result = check(&dir, &pending, &request, &reply);
                        let _ = reply.send(result);
                        true
                    }
                    Job::Reply(evidence) => {
                        let recorded = dir.exists()
                            && Store::open(&dir)
                                .and_then(|mut db| {
                                    db.record(
                                        &evidence.key,
                                        &evidence.session,
                                        &evidence.id,
                                        evidence.approved,
                                    )
                                })
                                .is_ok();
                        recorded || evidence.approved
                    }
                })
                .await;
                if !matches!(processed, Ok(true)) {
                    on_failure.store(true, Ordering::Release);
                }
            }
        })
        .map_err(io::Error::other)?;
        ctx.provide(Arc::new(PermissionRuleFallbackService::new(Arc::new(
            Backend {
                jobs: tx,
                suspended,
            },
        ))))
        .map_err(io::Error::other)?;
        Ok(())
    }
}
