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
                    if !queries.begin(&run) || !matches!(args.origin, InputOrigin::User) {
                        return next.run(args).await;
                    }
                    if !plain_text(&args.prompt) {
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
                        queries.bind(
                            &run,
                            CapturedQuery {
                                generation,
                                text: original.text,
                            },
                        );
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
                        && let Ok(mut runs) = steered.0.lock()
                    {
                        for ((id, _), slot) in runs.iter_mut() {
                            if id == session.as_str() {
                                *slot = Binding::Unavailable;
                            }
                        }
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

    // Reserve before awaiting listeners. A second submission invalidates both
    // the existing association and any in-flight attempt to publish one.
    fn begin(&self, run: &Run) -> bool {
        let Ok(mut runs) = self.0.lock() else {
            return false;
        };
        if let Some(previous) = runs.get_mut(run) {
            *previous = Binding::Unavailable;
            return false;
        }
        if runs.len() >= MAX_RUNS || run.0.trim().is_empty() || run.1.trim().is_empty() {
            return false;
        }
        runs.insert(run.clone(), Binding::Pending);
        true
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
