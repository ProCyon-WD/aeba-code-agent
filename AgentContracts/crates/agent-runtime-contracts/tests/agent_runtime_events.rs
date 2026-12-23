//! 新事件契约：事件名、类别和载荷字段。

use agent_runtime_contracts::execution_and_scheduling::*;
use agent_runtime_contracts::services::execution_and_scheduling::events::*;
use cordis_rs::Event;
use core_contracts::{SessionId, TurnId};
use core_domain_events::{EventEnvelope, EventVisibility};
use serde_json::json;

const NOTIFICATIONS: [(&str, &str); 23] = [
    (AgentCreatedEvent::NAME, "agent-runtime/agent.created"),
    (AgentStartedEvent::NAME, "agent-runtime/agent.started"),
    (AgentAskedEvent::NAME, "agent-runtime/agent.asked"),
    (AgentRepliedEvent::NAME, "agent-runtime/agent.replied"),
    (AgentAbortingEvent::NAME, "agent-runtime/agent.aborting"),
    (AgentCompletedEvent::NAME, "agent-runtime/agent.completed"),
    (AgentDisposingEvent::NAME, "agent-runtime/agent.disposing"),
    (AgentDisposedEvent::NAME, "agent-runtime/agent.disposed"),
    (
        AgentStatusChangedEvent::NAME,
        "agent-runtime/agent.status_changed",
    ),
    (LoopStartedEvent::NAME, "agent-runtime/loop.started"),
    (LoopAbortingEvent::NAME, "agent-runtime/loop.aborting"),
    (LoopStageEvent::NAME, "agent-runtime/loop.stage"),
    (
        ContextAssemblyStartedEvent::NAME,
        "agent-runtime/loop.context_assembly_started",
    ),
    (
        ContextAssemblyCompletedEvent::NAME,
        "agent-runtime/loop.context_assembly_completed",
    ),
    (
        LlmReplyStartedEvent::NAME,
        "agent-runtime/loop.llm_reply_started",
    ),
    (
        LlmReplyCompletedEvent::NAME,
        "agent-runtime/loop.llm_reply_completed",
    ),
    (
        LlmBlockReceivedEvent::NAME,
        "agent-runtime/loop.llm_block_received",
    ),
    (
        LlmChunkReceivedEvent::NAME,
        "agent-runtime/loop.llm_chunk_received",
    ),
    (
        ToolCallStartedEvent::NAME,
        "agent-runtime/loop.tool_call_started",
    ),
    (
        ToolCallCompletedEvent::NAME,
        "agent-runtime/loop.tool_call_completed",
    ),
    (
        ToolCallProgressEvent::NAME,
        "agent-runtime/loop.tool_call_progress",
    ),
    (
        ToolCallFileEditedEvent::NAME,
        "agent-runtime/loop.tool_file_edited",
    ),
    (
        ToolCallFileWatcherUpdatedEvent::NAME,
        "agent-runtime/loop.tool_file_watcher_updated",
    ),
];

#[test]
fn notification_names_carry_the_agent_runtime_prefix() {
    for (actual, expected) in NOTIFICATIONS {
        assert_eq!(actual, expected);
        assert_eq!(expected.split('/').next(), Some("agent-runtime"));
    }
}

/// 业务订阅方读取实例上下文的通知：名称按业务侧约定，类别仍是内部通知。
#[test]
fn loop_start_is_a_business_notification_with_its_own_name() {
    assert_eq!(AgentLoopStartEvent::NAME, "agent-runtime/agent.loop_start");
    assert_eq!(AgentLoopStartEvent::VISIBILITY, EventVisibility::Internal);

    let payload = AgentLoopStart {
        session_id: SessionId::from("s"),
        submission_id: SubmissionId::new("sub-1"),
        agent_context: AgentContext {
            presenter: AgentPresenter {
                max_turns: Some(5),
                effort: Some(AgentPresenterEffort::Name("high".into())),
                ..AgentPresenter::default()
            },
            ..AgentContext::default()
        },
    };
    let text = serde_json::to_string(&payload).expect("the payload serializes");
    let decoded: AgentLoopStart = serde_json::from_str(&text).expect("the payload round-trips");
    assert_eq!(decoded, payload);

    let value = serde_json::to_value(&decoded).unwrap();
    assert_eq!(value["session_id"], "s");
    assert_eq!(value["submission_id"], "sub-1");
    // 呈现快照按 frontmatter 的 camelCase 名称出现在上下文里，未声明的字段为 null。
    assert_eq!(value["agent_context"]["presenter"]["maxTurns"], 5);
    assert_eq!(value["agent_context"]["presenter"]["effort"], "high");
    assert_eq!(
        value["agent_context"]["presenter"]["skills"],
        serde_json::Value::Null
    );
}

/// 旧快照没有呈现快照也能反序列化：字段缺失按未声明处理。
#[test]
fn an_absent_presenter_deserializes_as_the_empty_default() {
    let mut options = serde_json::to_value(AgentOptions::new("a".into(), "assistant"))
        .expect("the options serialize");
    options
        .as_object_mut()
        .expect("the options are an object")
        .remove("presenter");
    let decoded: AgentOptions = serde_json::from_value(options).expect("an old shape still loads");
    assert_eq!(decoded.presenter, AgentPresenter::default());

    let mut context =
        serde_json::to_value(AgentContext::default()).expect("the context serializes");
    context
        .as_object_mut()
        .expect("the context is an object")
        .remove("presenter");
    let decoded: AgentContext = serde_json::from_value(context).expect("an old shape still loads");
    assert_eq!(decoded.presenter, AgentPresenter::default());
}

#[test]
fn waterfall_names_carry_the_agent_runtime_prefix() {
    assert_eq!(LoopLifecycleWaterfall::NAME, "agent-runtime/loop.lifecycle");
    assert_eq!(LoopPhaseWaterfall::NAME, "agent-runtime/loop.phase");
    assert_eq!(
        LoopContinuationWaterfall::NAME,
        "agent-runtime/loop.continuation"
    );
    assert_eq!(
        LoopLlmRequestPreWaterfall::NAME,
        "agent-runtime/loop.llm_request_pre_waterfall"
    );
    assert_eq!(LoopPromptWaterfall::NAME, "agent-runtime/loop.prompt");
}

#[test]
fn agent_completed_payload_round_trips() {
    let payload = AgentCompleted {
        identity: AgentIdentity::default(),
        run_id: RunId::new("run-1"),
        outcome: LoopOutcome::Failed,
        stop_reason: None,
        abort_requested: false,
        errors: Vec::new(),
        instance_error: Some(AgentError::InstanceFaulted),
        agent_state: AgentState {
            status: VisibilityStatus::Idle,
            loop_status: LoopStatus::default(),
            agent_status: AgentStatus::Idle,
        },
        usage: UsageSummary::default(),
        input_origin: InputOrigin::User,
    };
    let text = serde_json::to_string(&payload).unwrap();
    let decoded: AgentCompleted = serde_json::from_str(&text).unwrap();
    assert_eq!(decoded, payload);
}

#[test]
fn llm_and_tool_payloads_carry_call_and_block_identity() {
    let block = LlmBlock {
        message_id: "msg-1".into(),
        part_id: "prt_0".into(),
        started_at_ms: 10,
        ended_at_ms: Some(20),
        content: LlmBlockContent::Tool {
            call_id: "call-1".into(),
            tool: "read".into(),
            input: json!({ "path": "a" }),
        },
    };
    let completed = ToolCallCompleted {
        session_id: SessionId::from("s"),
        run_id: RunId::new("run-1"),
        turn_id: TurnId::from("t"),
        call_id: "call-1".into(),
        tool: "read".into(),
        input: json!({ "path": "a" }),
        block: BlockLocation {
            message_id: "msg-1".into(),
            part_id: "prt_0".into(),
            started_at_ms: 10,
        },
        result: ToolResult::Completed("ok".into()),
        ended_at_ms: 20,
    };
    assert_eq!(completed.block.part_id, block.part_id);
    assert_eq!(completed.call_id, "call-1");
}

#[test]
fn notification_payloads_are_wrapped_in_the_shared_envelope_with_the_plugin_source() {
    let event = ContextAssemblyStartedEvent::NAME;
    let envelope = EventEnvelope::new(
        "0192f0a1-7c3b-7cc8-9d2e-5a4f1b0c8e21",
        event,
        "2026-12-08T02:08:00.407Z",
        ContextAssemblyStarted {
            session_id: SessionId::from("s"),
            run_id: RunId::new("run-1"),
            turn_id: TurnId::from("turn-1"),
        },
    )
    .with_source(SOURCE)
    .with_session_id("s");
    assert_eq!(envelope.r#type, event);
    assert_eq!(envelope.source.as_deref(), Some("agent-runtime"));
    assert_eq!(envelope.session_id.as_deref(), Some("s"));
    assert!(envelope.workspace.is_none());
    assert_eq!(envelope.version, "v1");
    assert_eq!(envelope.properties.run_id, RunId::new("run-1"));

    let value = serde_json::to_value(&envelope).unwrap();
    assert_eq!(value["source"], "agent-runtime");
    assert_eq!(value["session_id"], "s");
    assert_eq!(value["type"], event);
    assert_eq!(value["properties"]["run_id"], "run-1");
}

#[test]
fn notification_visibility_matches_the_outward_mapping() {
    let public = [
        "agent-runtime/agent.completed",
        "agent-runtime/agent.status_changed",
        "agent-runtime/loop.llm_block_received",
        "agent-runtime/loop.llm_chunk_received",
        "agent-runtime/loop.llm_reply_completed",
        "agent-runtime/loop.llm_reply_started",
        "agent-runtime/loop.tool_call_completed",
        "agent-runtime/loop.tool_call_progress",
        "agent-runtime/loop.tool_file_edited",
        "agent-runtime/loop.tool_file_watcher_updated",
    ];
    for (event, name) in NOTIFICATIONS {
        let expected = if public.contains(&name) {
            EventVisibility::Public
        } else {
            EventVisibility::Internal
        };
        let visibility = match event {
            AgentCreatedEvent::NAME => AgentCreatedEvent::VISIBILITY,
            AgentStartedEvent::NAME => AgentStartedEvent::VISIBILITY,
            AgentAskedEvent::NAME => AgentAskedEvent::VISIBILITY,
            AgentRepliedEvent::NAME => AgentRepliedEvent::VISIBILITY,
            AgentAbortingEvent::NAME => AgentAbortingEvent::VISIBILITY,
            AgentCompletedEvent::NAME => AgentCompletedEvent::VISIBILITY,
            AgentDisposingEvent::NAME => AgentDisposingEvent::VISIBILITY,
            AgentDisposedEvent::NAME => AgentDisposedEvent::VISIBILITY,
            AgentStatusChangedEvent::NAME => AgentStatusChangedEvent::VISIBILITY,
            LoopStartedEvent::NAME => LoopStartedEvent::VISIBILITY,
            LoopAbortingEvent::NAME => LoopAbortingEvent::VISIBILITY,
            LoopStageEvent::NAME => LoopStageEvent::VISIBILITY,
            ContextAssemblyStartedEvent::NAME => ContextAssemblyStartedEvent::VISIBILITY,
            ContextAssemblyCompletedEvent::NAME => ContextAssemblyCompletedEvent::VISIBILITY,
            LlmReplyStartedEvent::NAME => LlmReplyStartedEvent::VISIBILITY,
            LlmReplyCompletedEvent::NAME => LlmReplyCompletedEvent::VISIBILITY,
            LlmBlockReceivedEvent::NAME => LlmBlockReceivedEvent::VISIBILITY,
            LlmChunkReceivedEvent::NAME => LlmChunkReceivedEvent::VISIBILITY,
            ToolCallStartedEvent::NAME => ToolCallStartedEvent::VISIBILITY,
            ToolCallCompletedEvent::NAME => ToolCallCompletedEvent::VISIBILITY,
            ToolCallProgressEvent::NAME => ToolCallProgressEvent::VISIBILITY,
            ToolCallFileEditedEvent::NAME => ToolCallFileEditedEvent::VISIBILITY,
            ToolCallFileWatcherUpdatedEvent::NAME => ToolCallFileWatcherUpdatedEvent::VISIBILITY,
            other => unreachable!("unlisted notification {other}"),
        };
        assert_eq!(visibility, expected, "{name}");
    }
}

#[test]
fn envelope_takes_the_visibility_from_the_event_definition() {
    let envelope = EventEnvelope::new(
        "0192f0a1-7c3b-7cc8-9d2e-5a4f1b0c8e21",
        AgentCompletedEvent::NAME,
        "2026-12-08T02:08:00.410Z",
        (),
    )
    .with_source(SOURCE)
    .with_visibility(AgentCompletedEvent::VISIBILITY);
    assert_eq!(envelope.visibility, EventVisibility::Public);
    assert_eq!(
        serde_json::to_value(&envelope).unwrap()["visibility"],
        "public"
    );

    let envelope = EventEnvelope::new(
        "0192f0a1-7c3b-7cc8-9d2e-5a4f1b0c8e22",
        ToolCallStartedEvent::NAME,
        "2026-12-08T02:08:00.406Z",
        (),
    )
    .with_source(SOURCE)
    .with_visibility(ToolCallStartedEvent::VISIBILITY);
    assert_eq!(envelope.visibility, EventVisibility::Internal);
    assert_eq!(
        serde_json::to_value(&envelope).unwrap()["visibility"],
        "internal"
    );
}

#[test]
fn tool_call_progress_payload_round_trips() {
    let payload = ToolCallProgress {
        session_id: SessionId::from("s"),
        message_id: "msg-1".into(),
        call_id: "call-1".into(),
        output: "line\n".into(),
        full_output: "line\n".into(),
        elapsed_time: 3.0,
        line_count: 1,
        byte_count: 5,
    };
    let text = serde_json::to_string(&payload).unwrap();
    let decoded: ToolCallProgress = serde_json::from_str(&text).unwrap();
    assert_eq!(decoded, payload);
}

#[test]
fn tool_call_file_edit_payload_round_trips() {
    let payload = ToolCallFileEdit {
        session_id: SessionId::from("s"),
        call_id: "call-1".into(),
        tool_name: "write_file".into(),
        path: "/tmp/a.txt".into(),
        operation: FileEditOperation::Add,
    };
    let text = serde_json::to_string(&payload).unwrap();
    let decoded: ToolCallFileEdit = serde_json::from_str(&text).unwrap();
    assert_eq!(decoded, payload);
}
