//! Single, tool-free learning request via the host's configured small model.
use agent_runtime_contracts::TurnAdmissionScope;
use cordis_plugin_sdk::Context;
use core_contracts::{CallContext, CancellationToken, ErrorCategory, ModelRole, ModelUsage};
use model_access_contracts::{
    LlmRuntimeService, ModelSelectionBackend,
    inference::{
        AdapterCall, AdapterMessage, CallBudget, CallControls, CallPurpose, ContentBlock,
        MessageContent, ModelReply, ModelTargetOptions, PrepareCallOptions, Role, StopReason,
        SystemBlock,
    },
};
use model_selection_contracts::services::ModelSelector;
use std::{
    num::NonZeroU32,
    time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(45);
const MAX_OUTPUT_TOKENS: u32 = 4096;
const MAX_TEXT_BYTES: usize = 32 * 1024;

type Completion = Result<(String, ModelUsage), (&'static str, Option<ModelUsage>)>;

// Propagate timeout and plugin shutdown to the backend, including on future drop.
struct CancelOnDrop(CancellationToken);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

pub(super) async fn complete(context: &Context, system: &str, user: &str) -> Completion {
    tokio::time::timeout(TIMEOUT, request(context, system, user))
        .await
        .unwrap_or(Err(("model_timeout", None)))
}

async fn request(context: &Context, system: &str, user: &str) -> Completion {
    let deadline = Instant::now() + TIMEOUT;
    // Look up both services afresh for each batch. Reconfiguration must not
    // restart the approval collector or keep a retired model service alive.
    let model = context
        .lease_visible::<ModelSelector>()
        .map_err(|_| ("model_selector", None))?
        .call_async(|selector| async move {
            selector.resolve_role(ModelRole::Small, None, Some(TurnAdmissionScope::Launcher))
        })
        .await
        .map_err(|_| ("model_role", None))?;
    let runtime = context
        .lease_visible::<LlmRuntimeService>()
        .map_err(|_| ("model_runtime", None))?;
    let call = CallContext::new(
        "aeba.learn".into(),
        "aeba.learn".into(),
        deadline,
        "aeba".into(),
    );
    let _cancel = CancelOnDrop(call.cancellation_token.clone());
    let signal = call.cancellation_token.clone();
    runtime
        .call_async(move |runtime| async move {
            let api = runtime.bind(call, None).map_err(|_| ("model_bind", None))?;
            let mut controls = CallControls::default();
            controls.max_output_tokens_override = Some(MAX_OUTPUT_TOKENS);
            let prepared = api
                .prepare_call(
                    Some(PrepareCallOptions {
                        target: Some(ModelTargetOptions {
                            route: model.provider_id,
                            model_id: Some(model.model_id),
                        }),
                        controls: Some(controls),
                    }),
                    Some(signal.clone()),
                )
                .await
                .map_err(|_| ("model_prepare", None))?;
            let reply = prepared
                .complete(AdapterCall {
                    messages: vec![AdapterMessage {
                        role: Role::User,
                        content: MessageContent::Text(user.to_owned()),
                    }],
                    system: vec![SystemBlock {
                        text: system.to_owned(),
                        cache_control: None,
                    }],
                    tools: Vec::new(),
                    metadata: Default::default(),
                    purpose: CallPurpose::Auxiliary,
                    budget: Some(CallBudget {
                        max_attempts: NonZeroU32::MIN,
                        deadline,
                    }),
                    task_budget: None,
                    signal,
                })
                .await
                .map_err(|failure| {
                    let reason = if failure.category == ErrorCategory::Timeout {
                        "model_timeout"
                    } else {
                        "model_call"
                    };
                    (reason, failure.usage)
                })?;
            text(reply)
        })
        .await
}

// Never parse partial JSON or surface provider errors, reasoning or tool calls.
// Even an unusable completion may already have been billed.
fn text(reply: ModelReply) -> Completion {
    let invalid = ("model_output", Some(reply.usage));
    if reply.finish != StopReason::EndTurn
        || reply.usage.output_tokens > u64::from(MAX_OUTPUT_TOKENS)
    {
        return Err(invalid);
    }
    let mut output = String::new();
    for block in reply.content {
        match block {
            ContentBlock::Text { text, .. } if text.len() <= MAX_TEXT_BYTES - output.len() => {
                output.push_str(&text);
            }
            ContentBlock::Thinking { .. } | ContentBlock::RedactedThinking { .. } => {}
            _ => return Err(invalid),
        }
    }
    if output.trim().is_empty() {
        return Err(invalid);
    }
    Ok((output, reply.usage))
}

#[cfg(test)]
#[path = "../../tests/unit/plugin/model.rs"]
mod tests;
