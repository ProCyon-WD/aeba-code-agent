//! Bind the original user input to the host's exact (session, run), never to
//! the last message. A missing binding only removes context from learning.
use crate::store::{CapturedQuery, Store};
use agent_runtime_contracts::{
    execution_and_scheduling::{InputOrigin, Prompt, PromptPart},
    services::execution_and_scheduling::events::{
        AgentCompletedEvent, LoopPromptArgs, LoopPromptOutput, LoopPromptWaterfall,
    },
};
use context_management_contracts::context::{
    context_attachments::{AttachmentCollectPhase, attachment_subtype},
    service::context_attachments::AttachmentCollectEvent,
};
use cordis_plugin_sdk::{Listener, ListenerOptions, PluginRunContext};
use core_runtime_services::recovery::is_notification;
use permission_contracts::RuleFallbackRequest;
use std::{
    collections::HashMap,
    io,
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

const MAX_RUNS: usize = 256;
type Run = (String, String);

enum Binding {
    Pending,
    Bound(CapturedQuery),
    Unavailable,
}

impl Binding {
    // Preflight, Asked and queued replies share this same revocable text.
    // Never wait for a committing SQLite writer on the async thread or while
    // holding the run map. Uncontended invalidations are synchronous.
    fn invalidate(&mut self) -> Option<tokio::task::JoinHandle<()>> {
        let Self::Bound(query) = std::mem::replace(self, Self::Unavailable) else {
            return None;
        };
        if let Ok(mut text) = query.text.try_lock() {
            *text = None;
            return None;
        }
        Some(tokio::task::spawn_blocking(move || {
            *query.text.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }))
    }
}

#[derive(Clone, Default)]
pub(super) struct Queries(Arc<Mutex<HashMap<Run, Binding>>>);

impl Queries {
    pub(super) fn subscribe(&self, ctx: &PluginRunContext, dir: &Path) -> io::Result<()> {
        let queries = self.clone();
        let dir = dir.to_owned();
        ctx.on(
            Listener::<LoopPromptWaterfall>::around(move |_, args: LoopPromptArgs, next| {
                let queries = queries.clone();
                let dir = dir.clone();
                Box::pin(async move {
                    let run = (args.session_id.to_string(), args.run_id.to_string());
                    // The runtime also wakes idle sessions with User-origin
                    // task notices. Identify these from the host submission,
                    // never from the prompt's wording.
                    if !queries.begin(&run).await
                        || !matches!(args.origin, InputOrigin::User)
                        || is_notification(args.submission_id.as_str())
                        || !plain_text(&args.prompt)
                    {
                        return next.run(args).await;
                    }
                    let enabled =
                        tokio::task::spawn_blocking(move || Store::capture_generation(&dir));
                    let Ok(Ok(Some(generation))) =
                        tokio::time::timeout(Duration::from_millis(75), enabled).await
                    else {
                        return next.run(args).await;
                    };
                    let original = args.prompt.clone();
                    let output = next.run(args).await;
                    if let Ok(LoopPromptOutput::Continue { prompt }) = &output
                        && *prompt == original
                    {
                        queries.bind(&run, CapturedQuery::new(generation, original.text));
                    }
                    output
                })
            })
            // Observe the input before the host's ordinary rewrite listeners.
            .options(ListenerOptions::global().prepend()),
        )
        .map_err(io::Error::other)?;

        // Steers enter an existing run as TurnStart attachments. They have
        // no run id, so invalidate this session's active bindings. Inspect
        // only the subtype of new attachments, never history or content.
        let steered = self.clone();
        ctx.on(
            Listener::<AttachmentCollectEvent>::around(move |_, payload, next| {
                let steered = steered.clone();
                Box::pin(async move {
                    if !matches!(payload.phase, AttachmentCollectPhase::TurnStart { .. }) {
                        return next.run(payload).await;
                    }
                    let session = payload.session_id.clone();
                    let output = next.run(payload).await;
                    if let Ok(items) = &output
                        && items
                            .iter()
                            .any(|item| item.subtype == attachment_subtype::STEER)
                    {
                        steered.invalidate_session(session.as_str()).await;
                    }
                    output
                })
            })
            .options(ListenerOptions::global().prepend()),
        )
        .map_err(io::Error::other)?;

        let completed = self.clone();
        ctx.on(
            Listener::<AgentCompletedEvent>::observer_sync(move |_, event| {
                let p = &event.properties;
                if let Ok(mut runs) = completed.0.lock() {
                    runs.remove(&(p.identity.session_id.to_string(), p.run_id.to_string()));
                }
                Ok(())
            })
            .options(ListenerOptions::global()),
        )
        .map_err(io::Error::other)?;
        Ok(())
    }

    async fn invalidate_session(&self, session: &str) {
        let mut writers = Vec::new();
        if let Ok(mut runs) = self.0.lock() {
            for ((id, _), slot) in runs.iter_mut() {
                if id == session
                    && let Some(writer) = slot.invalidate()
                {
                    writers.push(writer);
                }
            }
        }
        for writer in writers {
            let _ = writer.await;
        }
    }

    // Reserve before awaiting listeners. A second submission invalidates both
    // the existing association and any in-flight attempt to publish one.
    async fn begin(&self, run: &Run) -> bool {
        let writer = {
            let Ok(mut runs) = self.0.lock() else {
                return false;
            };
            if let Some(previous) = runs.get_mut(run) {
                previous.invalidate()
            } else {
                if runs.len() >= MAX_RUNS || run.0.trim().is_empty() || run.1.trim().is_empty() {
                    return false;
                }
                runs.insert(run.clone(), Binding::Pending);
                return true;
            }
        };
        if let Some(writer) = writer {
            let _ = writer.await;
        }
        false
    }

    fn bind(&self, run: &Run, text: CapturedQuery) {
        if let Ok(mut runs) = self.0.lock()
            && let Some(slot @ Binding::Pending) = runs.get_mut(run)
        {
            *slot = Binding::Bound(text);
        }
    }

    pub(super) fn get(&self, req: &RuleFallbackRequest) -> Option<CapturedQuery> {
        let run = (req.session_id.clone(), req.run_id.clone()?);
        match self.0.lock().ok()?.get(&run)? {
            Binding::Bound(text) => Some(text.clone()),
            _ => None,
        }
    }
}

// The HTTP entry point duplicates a single text part in Prompt.text. The SDK
// can send just Prompt.text. Never flatten mixed parts or truncate a condition.
fn plain_text(prompt: &Prompt) -> bool {
    crate::learning::valid_query(&prompt.text)
        && (prompt.parts.is_empty()
            || matches!(prompt.parts.as_slice(), [PromptPart::Text { text }] if *text == prompt.text))
}

#[cfg(test)]
#[path = "../../tests/unit/plugin/query.rs"]
mod tests;
