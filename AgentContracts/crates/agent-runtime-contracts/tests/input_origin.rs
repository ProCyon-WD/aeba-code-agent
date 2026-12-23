//! 验证输入来源与按 Run 的限额在调度契约上的序列化行为。

use agent_runtime_contracts::execution_and_scheduling::{
    AgentContext, AgentId, AgentInstanceId, AgentOptions, InputOrigin, LoopInput, LoopLimits,
    Prompt, RunAgentRequest, RunId, RuntimeId, SubmissionId,
};
use core_contracts::SessionId;

#[test]
fn system_origin_round_trips_through_json() {
    let origin = InputOrigin::System {
        plugin: "goal".to_owned(),
        kind: "continuation".to_owned(),
    };
    let text = serde_json::to_string(&origin).unwrap();
    assert_eq!(serde_json::from_str::<InputOrigin>(&text).unwrap(), origin);
    assert_eq!(
        serde_json::to_string(&InputOrigin::User).unwrap(),
        "\"User\""
    );
}

#[test]
fn run_agent_request_without_limits_deserializes_with_default_limits() {
    // RunAgentRequest 是进程内契约，字段名保持 snake_case，与既有请求的序列化形状一致。
    let request: RunAgentRequest = serde_json::from_str(
        r#"{"session_id":"s","prompt":{"text":"hi"},"agent_options":{"agent_id":"s","agent_name":"main","parent_agent_id":null,"agent_type":"","system_prompt":"","extras":{},"tool_policy":null,"model":null,"source":""}}"#,
    )
    .unwrap();
    assert_eq!(request.limits, LoopLimits::default());

    // 限额随请求一起序列化，读回后仍是默认值。
    let decoded: RunAgentRequest =
        serde_json::from_str(&serde_json::to_string(&request).unwrap()).unwrap();
    assert_eq!(decoded.limits, LoopLimits::default());
}

#[test]
fn a_declared_limit_survives_the_round_trip() {
    let mut request = RunAgentRequest::new(
        SessionId::from("session-1"),
        Prompt::text("hello"),
        AgentOptions::new(AgentId::from("agent-1"), "assistant"),
    );
    assert_eq!(request.limits, LoopLimits::default());
    request.limits.max_turns = Some(3);
    let decoded: RunAgentRequest =
        serde_json::from_str(&serde_json::to_string(&request).unwrap()).unwrap();
    assert_eq!(decoded.limits.max_turns, Some(3));
}

#[test]
fn loop_input_carries_an_origin_and_limits() {
    let input = LoopInput {
        runtime_id: RuntimeId::from("rt"),
        session_id: SessionId::from("session-1"),
        agent_instance_id: AgentInstanceId::from("instance-1"),
        submission_id: SubmissionId::from("submission-1"),
        run_id: RunId::from("run-1"),
        prompt: Prompt::text("hello"),
        is_mute: None,
        agent_context: std::sync::Arc::new(AgentContext::default()),
        cancellation: core_contracts::CancellationToken::new(),
        origin: InputOrigin::System {
            plugin: "goal".to_owned(),
            kind: "continuation".to_owned(),
        },
        limits: LoopLimits {
            max_turns: Some(1),
            ..LoopLimits::default()
        },
    };
    assert_eq!(
        input.origin,
        InputOrigin::System {
            plugin: "goal".to_owned(),
            kind: "continuation".to_owned()
        }
    );
    assert_eq!(input.limits.max_turns, Some(1));
}

#[test]
fn the_default_origin_is_the_user() {
    assert_eq!(InputOrigin::default(), InputOrigin::User);
}
