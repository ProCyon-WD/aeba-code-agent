//! 验证续推询问事件、运行结束事件的用量与来源字段、首条消息标识的契约行为。

use agent_runtime_contracts::execution_and_scheduling::{
    AgentContext, AgentIdentity, AgentInstanceId, AgentState, AgentStatus, InputOrigin, LoopLimits,
    LoopOutcome, LoopReport, LoopStatus, Prompt, RunId, RunReport, RuntimeId, SubmissionId,
    UsageSummary, VisibilityStatus,
};
use agent_runtime_contracts::services::execution_and_scheduling::events::{
    AgentCompleted, AgentCompletedEvent, RunContinuation, RunContinuationInput,
    RunContinuationWaterfall,
};
use cordis_rs::Event;
use core_contracts::SessionId;
use serde_json::json;
use std::sync::Arc;

#[test]
fn continuation_event_has_the_documented_name() {
    assert_eq!(
        <RunContinuationWaterfall as Event>::NAME,
        "agent-runtime/run.continuation"
    );
    assert_eq!(
        <AgentCompletedEvent as Event>::NAME,
        "agent-runtime/agent.completed"
    );
}

#[test]
fn agent_completed_without_new_fields_deserializes() {
    // 旧发布方写出的载荷没有 usage 和 input_origin；读取时分别按全零用量和用户来源处理。
    // 进程内契约的字段名保持 snake_case，与既有载荷的序列化形状一致。
    let value = json!({
        "identity": {"runtime_id":"r","session_id":"s","agent_instance_id":"i"},
        "run_id": "run-1", "outcome": "Completed", "stop_reason": null, "abort_requested": false,
        "errors": [], "instance_error": null,
        "agent_state": {"status":"Idle","loop_status":"Idle","agent_status":"Idle"}
    });
    let completed: AgentCompleted = serde_json::from_value(value).unwrap();
    assert_eq!(completed.usage, UsageSummary::default());
    assert_eq!(completed.input_origin, InputOrigin::User);
}

#[test]
fn agent_completed_round_trips_the_usage_and_the_origin() {
    let payload = AgentCompleted {
        identity: AgentIdentity::default(),
        run_id: RunId::new("run-1"),
        outcome: LoopOutcome::Completed,
        stop_reason: None,
        abort_requested: false,
        errors: Vec::new(),
        instance_error: None,
        agent_state: AgentState {
            status: VisibilityStatus::Idle,
            loop_status: LoopStatus::default(),
            agent_status: AgentStatus::Idle,
        },
        usage: UsageSummary {
            prompt_tokens: 10,
            completion_tokens: 5,
            ..UsageSummary::default()
        },
        input_origin: InputOrigin::System {
            plugin: "goal".to_owned(),
            kind: "continuation".to_owned(),
        },
    };
    let encoded = serde_json::to_value(&payload).unwrap();
    assert_eq!(encoded["usage"]["prompt_tokens"], json!(10));
    assert_eq!(encoded["input_origin"]["System"]["plugin"], json!("goal"));
    let decoded: AgentCompleted = serde_json::from_value(encoded).unwrap();
    assert_eq!(decoded, payload);
}

#[test]
fn the_continuation_input_is_usable_as_a_waterfall_argument() {
    // 事件契约要求 Args 可克隆且可跨线程传递；这里用字面量构造一次，字段与文档一致。
    let input = RunContinuationInput {
        session_id: SessionId::from("s"),
        run_id: RunId::new("run-1"),
        agent_context: Arc::new(AgentContext::default()),
        report: RunReport {
            run_id: RunId::new("run-1"),
            outcome: LoopOutcome::Completed,
            reply: None,
            stop_reason: None,
            turn_count: 1,
            usage: UsageSummary::default(),
            first_message_id: Some("msg-1".to_owned()),
            safe_exit: true,
            errors: Vec::new(),
        },
        abort_requested: false,
        queued_inputs: 0,
        first_message_id: Some("msg-1".to_owned()),
        input_origin: InputOrigin::User,
        cancellation: core_contracts::CancellationToken::new(),
    };
    fn assert_event_args<E: Event>() {}
    assert_event_args::<RunContinuationWaterfall>();
    let _clone = input.clone();
    assert_eq!(input.first_message_id.as_deref(), Some("msg-1"));
}

#[test]
fn a_continuation_decision_round_trips_equality() {
    let decision = RunContinuation::Continue {
        prompt: Prompt::text("continue"),
        meta: [("inputPlugin".to_owned(), json!("goal"))].into(),
        limits: LoopLimits::default(),
    };
    assert_eq!(decision.clone(), decision);
    assert_ne!(decision, RunContinuation::Stop);
}

#[test]
fn a_report_without_first_message_id_deserializes_as_none() {
    // LoopReport 是进程内契约，字段名保持 snake_case，与既有报告的序列化形状一致。
    let report: LoopReport = serde_json::from_str(
        r#"{"runtime_id":"r","session_id":"s","agent_instance_id":"a","submission_id":"sub","run_id":"run-1","outcome":"Completed","reply":null,"stop_reason":null,"turns":[],"usage":{"model_requests":0,"prompt_tokens":0,"completion_tokens":0,"tool_calls":0},"errors":[],"continuation_history":[],"cleanup":{"completed":true,"safe_to_release":true,"errors":[]}}"#,
    )
    .unwrap();
    assert_eq!(report.first_message_id, None);
}

#[test]
fn a_run_report_without_first_message_id_deserializes_as_none() {
    let report: RunReport = serde_json::from_str(
        r#"{"run_id":"run-1","outcome":"Completed","reply":null,"stop_reason":null,"turn_count":0,"usage":{"model_requests":0,"prompt_tokens":0,"completion_tokens":0,"tool_calls":0},"safe_exit":true,"errors":[]}"#,
    )
    .unwrap();
    assert_eq!(report.first_message_id, None);
}

#[test]
fn a_report_carries_its_first_message_id_through_json() {
    let mut report = LoopReport::completed(
        RuntimeId::from("rt"),
        SessionId::from("s"),
        AgentInstanceId::from("i"),
        SubmissionId::from("sub"),
        RunId::from("run-1"),
    );
    assert_eq!(report.first_message_id, None);
    report.first_message_id = Some("msg-1".to_owned());
    let decoded: LoopReport =
        serde_json::from_value(serde_json::to_value(&report).unwrap()).unwrap();
    assert_eq!(decoded.first_message_id.as_deref(), Some("msg-1"));
    assert_eq!(decoded, report);
}
