//! Trusted host entry. The service, tasks and subscriptions retire with this fiber.
mod collector;
mod factory;
mod model;
mod query;
mod worker;
pub use factory::{Activation, Factory};

use crate::{
    matcher,
    store::{Evidence, Store},
};
use collector::{Asked, CapacityExceeded, Pending, Terminal};
use cordis_plugin_sdk::{InjectSpec, Listener, ListenerOptions, Plugin, PluginRunContext};
use permission_contracts::{
    BoxFuture, PermissionRuleFallback, PermissionRuleFallbackService, RuleFallbackDecision,
    RuleFallbackError, RuleFallbackRequest,
    events::{PermissionRequestAsked, PermissionRequestResolved},
};
use query::Queries;
use std::{
    convert::Infallible,
    io,
    path::{Path, PathBuf},
    sync::{
        Arc,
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
    // None is an observation of a native Ask. It cannot cast a vote.
    Check(Box<RuleFallbackRequest>, Option<oneshot::Sender<Decision>>),
    Asked(Asked),
    Resolved(Terminal),
}

impl Backend {
    fn enqueue(&self, job: Job) -> Result<(), RuleFallbackError> {
        self.jobs.try_send(job).map_err(|_| {
            suspend(&self.suspended, "approval_queue");
            RuleFallbackError
        })
    }
}

impl PermissionRuleFallback for Backend {
    fn observe_rejection(&self, request: &RuleFallbackRequest) {
        if !request.is_recheck && matcher::eligible(request) {
            let _ = self.enqueue(Job::Check(Box::new(request.clone()), None));
        }
    }

    fn evaluate<'a>(&'a self, request: &'a RuleFallbackRequest) -> BoxFuture<'a, Decision> {
        Box::pin(async move {
            if self.suspended.load(Ordering::Acquire) || !matcher::eligible(request) {
                return Ok(RuleFallbackDecision::Abstain);
            }
            let (tx, rx) = oneshot::channel();
            self.enqueue(Job::Check(Box::new(request.clone()), Some(tx)))?;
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
    pending: &mut Pending,
    queries: &Queries,
    request: &RuleFallbackRequest,
    reply: Option<&oneshot::Sender<Decision>>,
) -> Decision {
    if !dir.join(crate::store::FILE).exists() {
        return Ok(RuleFallbackDecision::Abstain);
    }
    let mut db = Store::existing(dir).map_err(|_| RuleFallbackError)?;
    if !db.enabled().map_err(|_| RuleFallbackError)? {
        return Ok(RuleFallbackDecision::Abstain);
    }
    let Some(key) = matcher::key(request, dir) else {
        return Ok(RuleFallbackDecision::Abstain);
    };
    let grant = if request.is_recheck {
        db.peek(&key).map_err(|_| RuleFallbackError)?
    } else {
        // The original caller may have fallen back to native approval while
        // waiting for the queue. Keep the trusted binding for rejection only.
        let Some(reply) = reply.filter(|r| !r.is_closed()) else {
            pending.track(request, key, None, None);
            return Ok(RuleFallbackDecision::Abstain);
        };
        let epoch = db.epoch(&key).map_err(|_| RuleFallbackError)?;
        let grant = db.lookup(&key);
        let can_learn = grant.is_ok() && !reply.is_closed();
        // Bind context only to a possible new approval. Never look up a
        // prompt for an existing grant, a recheck or rejection-only tracking.
        let query = if can_learn && matches!(grant, Ok(None)) {
            queries.get(request)
        } else {
            None
        };
        pending.track(request, key, can_learn.then_some(epoch), query);
        grant.map_err(|_| RuleFallbackError)?
    };
    Ok(if grant.is_some() {
        RuleFallbackDecision::Allow
    } else {
        RuleFallbackDecision::Abstain
    })
}

fn record(dir: &Path, result: Result<Option<Evidence>, CapacityExceeded>, flag: &AtomicBool) {
    match result {
        Err(_) => suspend(flag, "pending_capacity"),
        Ok(Some(evidence)) => {
            if Store::existing(dir)
                .and_then(|mut db| db.record_reply(&evidence))
                .is_err()
                && !evidence.approved
            {
                suspend(flag, "rejection_storage");
            }
        }
        Ok(None) => {}
    }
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
        let queries = Queries::default();
        queries.subscribe(&ctx, dir)?;
        worker::start(&ctx, dir)?;

        let (jobs, mut rx) = mpsc::channel(256);
        let suspended = Arc::new(AtomicBool::new(false));
        let backend = Arc::new(Backend {
            jobs,
            suspended: suspended.clone(),
        });
        let asks = backend.clone();
        ctx.on(
            Listener::<PermissionRequestAsked>::observer_sync(move |_, event| {
                if let Some(ask) = Asked::from_event(&event) {
                    let _ = asks.enqueue(Job::Asked(ask));
                }
                Ok(())
            })
            .options(ListenerOptions::global()),
        )
        .map_err(io::Error::other)?;
        let replies = backend.clone();
        ctx.on(
            Listener::<PermissionRequestResolved>::observer_sync(move |_, event| {
                if let Some(reply) = Terminal::from_event(&event) {
                    let _ = replies.enqueue(Job::Resolved(reply));
                }
                Ok(())
            })
            .options(ListenerOptions::global()),
        )
        .map_err(io::Error::other)?;

        // Trusted checks, compact event metadata and writes share a FIFO. A
        // timeout drops only the vote receiver, never an in-flight association.
        let dir = dir.clone();
        let cancelled = ctx.cancellation();
        ctx.spawn_task(async move {
            let mut pending = Pending::default();
            loop {
                let job = tokio::select! {
                    _ = cancelled.cancelled() => break,
                    Some(job) = rx.recv() => job,
                    else => break,
                };
                let dir = dir.clone();
                let flag = suspended.clone();
                let queries = queries.clone();
                let processed = tokio::task::spawn_blocking(move || {
                    match job {
                        Job::Check(request, reply) => {
                            let decision =
                                check(&dir, &mut pending, &queries, &request, reply.as_ref());
                            if decision.is_err() {
                                suspend(&flag, "check_storage");
                            }
                            if let Some(reply) = reply {
                                let _ = reply.send(decision);
                            }
                        }
                        Job::Asked(ask) => record(&dir, pending.asked(ask), &flag),
                        Job::Resolved(reply) => record(&dir, pending.resolved(reply), &flag),
                    }
                    pending
                })
                .await;
                match processed {
                    Ok(state) => pending = state,
                    Err(_) => {
                        suspend(&suspended, "worker_failure");
                        break;
                    }
                }
            }
        })
        .map_err(io::Error::other)?;
        ctx.provide(Arc::new(PermissionRuleFallbackService::new(backend)))
            .map_err(io::Error::other)?;
        Ok(())
    }
}
