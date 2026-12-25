use super::*;
use crate::manage;
use agent_runtime_contracts::{
    execution_and_scheduling::{
        AgentState, AgentStatus, LoopOutcome, LoopStatus, VisibilityStatus,
    },
    services::execution_and_scheduling::events::{AgentCompleted, EventEnvelope},
};
use context_management_contracts::{
    CancellationToken, QuerySource,
    context::context_attachments::AttachmentCollectPayload,
    session::{AttachmentMessage, AttachmentMessageExt},
};
use cordis_plugin_sdk::{Context, Event, Runtime, sdk::FunctionPlugin};
use std::path::PathBuf;

fn request(session: &str, run: &str) -> RuleFallbackRequest {
    RuleFallbackRequest {
        subject_id: "agent_runtime".into(),
        workspace_id: None,
        session_id: session.into(),
        agent_id: "main".into(),
        run_id: Some(run.into()),
        turn_id: "turn".into(),
        call_id: "call".into(),
        mode_id: "auto".into(),
        tool_name: "Edit".into(),
        tool_source: "codeagent/tool/edit".into(),
        target_path: "/work/file.md".into(),
        working_directory: "/work".into(),
        is_read_only: false,
        overwrite: None,
        is_recheck: false,
    }
}

fn input(session: &str, run: &str, text: &str) -> LoopPromptArgs {
    LoopPromptArgs {
        session_id: session.into(),
        run_id: run.into(),
        submission_id: "submission".into(),
        origin: InputOrigin::User,
        prompt: Prompt::text(text),
    }
}

async fn dispatch(ctx: &Context, args: LoopPromptArgs, replacement: Option<LoopPromptOutput>) {
    let expected = replacement
        .clone()
        .unwrap_or_else(|| LoopPromptOutput::Continue {
            prompt: args.prompt.clone(),
        });
    let output = ctx
        .waterfall::<LoopPromptWaterfall, _, _>(args, move |args| {
            let replacement = replacement.clone();
            async move {
                Ok(replacement.unwrap_or(LoopPromptOutput::Continue {
                    prompt: args.prompt,
                }))
            }
        })
        .await
        .unwrap();
    assert_eq!(output, expected);
}

async fn subscribe(ctx: &Context, root: &Path) -> Queries {
    let queries = Queries::default();
    ctx.plugin(
        FunctionPlugin::new(
            "test-aeba-query",
            |run: PluginRunContext, config: Arc<(Queries, PathBuf)>| async move {
                config.0.subscribe(&run, &config.1)
            },
        ),
        (queries.clone(), root.join("aeba")),
    )
    .await
    .unwrap()
    .ready()
    .await
    .unwrap();
    queries
}

#[tokio::test]
async fn opt_in_and_exact_host_identity_required() {
    let temp = tempfile::tempdir().unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let queries = subscribe(&ctx, temp.path()).await;
    dispatch(&ctx, input("s", "missing", "private"), None).await;
    assert!(!temp.path().join("aeba").exists());
    manage(temp.path(), "on").unwrap();
    dispatch(&ctx, input("s", "default", "private"), None).await;
    manage(temp.path(), "learner llm").unwrap();
    assert!(queries.get(&request("s", "missing")).is_none());
    assert!(queries.get(&request("s", "default")).is_none());

    let mut first = input("s", "one", "第一条");
    first.prompt.parts.push(PromptPart::Text {
        text: first.prompt.text.clone(),
    });
    dispatch(&ctx, first.clone(), None).await;
    dispatch(&ctx, input("s", "two", "second"), None).await;
    dispatch(&ctx, input("other", "one", "other"), None).await;
    let mut req = request("s", "one");
    assert_eq!(
        queries.get(&req).as_ref().map(|q| q.text.as_str()),
        Some("第一条")
    );
    req.run_id = None;
    assert!(queries.get(&req).is_none());
    dispatch(&ctx, first, None).await;
    assert!(queries.get(&request("s", "one")).is_none());
    assert_eq!(
        queries
            .get(&request("s", "two"))
            .as_ref()
            .map(|q| q.text.as_str()),
        Some("second")
    );
    assert_eq!(
        queries
            .get(&request("other", "one"))
            .as_ref()
            .map(|q| q.text.as_str()),
        Some("other")
    );

    let payload = AttachmentCollectPayload {
        session_id: "s".into(),
        query_source: QuerySource("main".to_owned()),
        model: core_contracts::ModelRef {
            provider_id: None,
            model_id: "test".into(),
        },
        messages: vec![],
        cancellation: CancellationToken::new(),
        phase: AttachmentCollectPhase::TurnStart {
            turn_id: "turn".into(),
        },
        attachments: Vec::new(),
    };
    let output = ctx
        .waterfall::<AttachmentCollectEvent, _, _>(payload, |_| async move {
            Ok(vec![AttachmentMessage::text(
                attachment_subtype::STEER,
                "new input".to_owned(),
            )])
        })
        .await
        .unwrap();
    assert_eq!(output.len(), 1);
    assert!(queries.get(&request("s", "two")).is_none());
    assert_eq!(
        queries
            .get(&request("other", "one"))
            .as_ref()
            .map(|q| q.text.as_str()),
        Some("other")
    );
    let event = AgentCompleted {
        identity: core_contracts::AgentIdentity {
            session_id: "other".into(),
            ..Default::default()
        },
        run_id: "one".into(),
        outcome: LoopOutcome::Completed,
        abort_requested: false,
        stop_reason: None,
        errors: vec![],
        instance_error: None,
        agent_state: AgentState {
            status: VisibilityStatus::Idle,
            loop_status: LoopStatus::Idle,
            agent_status: AgentStatus::Idle,
        },
        usage: Default::default(),
        input_origin: InputOrigin::User,
    };
    ctx.emit::<AgentCompletedEvent>(EventEnvelope::now(AgentCompletedEvent::NAME, event))
        .unwrap();
    assert!(queries.get(&request("other", "one")).is_none());
}

#[tokio::test]
async fn never_capture_rewrites_aborts_or_non_user_inputs() {
    let temp = tempfile::tempdir().unwrap();
    manage(temp.path(), "on").unwrap();
    manage(temp.path(), "learner llm").unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let queries = subscribe(&ctx, temp.path()).await;
    let mut system = input("s", "sys", "private");
    system.origin = InputOrigin::System {
        plugin: "internal".into(),
        kind: "notice".into(),
    };
    dispatch(&ctx, system, None).await;
    dispatch(
        &ctx,
        input("s", "abort", "text"),
        Some(LoopPromptOutput::Abort { reason: None }),
    )
    .await;
    dispatch(
        &ctx,
        input("s", "rewrite", "text"),
        Some(LoopPromptOutput::Continue {
            prompt: Prompt::text("other"),
        }),
    )
    .await;
    for run in ["sys", "abort", "rewrite"] {
        assert!(queries.get(&request("s", run)).is_none());
    }
}

#[test]
fn only_plain_complete_text_within_byte_budget() {
    assert!(plain_text(&Prompt::text("x".repeat(4096))));
    assert!(!plain_text(&Prompt::text("字".repeat(1366))));
    assert!(!plain_text(&Prompt::text(" \n")));
    assert!(!plain_text(&Prompt::text("a\0b")));
    let mut prompt = Prompt::text("a");
    prompt.parts.push(PromptPart::Text { text: "b".into() });
    assert!(!plain_text(&prompt));
    prompt.parts.push(PromptPart::Text { text: "a".into() });
    assert!(!plain_text(&prompt));
    prompt.parts = vec![PromptPart::File {
        id: None,
        media_type: "text/plain".into(),
        filename: None,
        url: "file:///private".into(),
        source: None,
    }];
    assert!(!plain_text(&prompt));
}
