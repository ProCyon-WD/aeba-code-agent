//! Trusted host entry. The service and both subscriptions retire with this fiber.
mod collector;
mod factory;
pub use factory::{Activation, Factory};

use crate::{
    matcher,
    store::{Evidence, Store},
};
use collector::Pending;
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
    suspended: Arc<AtomicBool>,
}

// A missed rejection could leave a stale grant. Fall back to native approval
// for this plugin instance and report only the first failure, without user data.
fn suspend(flag: &AtomicBool, reason: &'static str) {
    if !flag.swap(true, Ordering::AcqRel) {
        tracing::warn!(target: "codeagent_approval", event = "aeba_suspended", reason, "aeba_suspended");
    }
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
        db.peek(&key).map_err(|_| RuleFallbackError)?
    } else {
        // Bind the request before offering a vote. The synchronous event
        // listeners must never wait on SQLite, including during a CLI revoke.
        let epoch = db.epoch(&key).map_err(|_| RuleFallbackError)?;
        let grant = db.lookup(&key).map_err(|_| RuleFallbackError)?;
        if !reply.is_closed() {
            pending
                .lock()
                .map_err(|_| RuleFallbackError)?
                .track(request, key, epoch);
        }
        grant
    };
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
        let suspended = Arc::new(AtomicBool::new(false));
        let on_capacity = suspended.clone();
        let asked = pending.clone();
        ctx.on(
            Listener::<PermissionRequestAsked>::observer_sync(move |_, event| {
                match asked.lock() {
                    Ok(mut state) => {
                        if state.asked(&event).is_err() {
                            suspend(&on_capacity, "pending_capacity");
                        }
                    }
                    Err(_) => suspend(&on_capacity, "pending_lock"),
                }
                Ok(())
            })
            .options(ListenerOptions::global()),
        )
        .map_err(io::Error::other)?;
        let resolved = pending.clone();
        let replies = tx.clone();
        let on_overload = suspended.clone();
        ctx.on(
            Listener::<PermissionRequestResolved>::observer_sync(move |_, event| {
                let Ok(mut state) = resolved.lock() else {
                    suspend(&on_overload, "pending_lock");
                    return Ok(());
                };
                if let Some(evidence) = state.resolved(&event) {
                    let rejection = !evidence.approved;
                    if replies.try_send(Job::Reply(evidence)).is_err() && rejection {
                        suspend(&on_overload, "rejection_queue");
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
                                .and_then(|mut db| db.record_reply(&evidence))
                                .is_ok();
                        recorded || evidence.approved
                    }
                })
                .await;
                if !matches!(processed, Ok(true)) {
                    suspend(&on_failure, "worker_failure");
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
