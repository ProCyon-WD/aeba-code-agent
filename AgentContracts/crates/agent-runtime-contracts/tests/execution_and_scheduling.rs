//! 验证调度请求的序列化兼容性与成功报告的资源释放语义。

use agent_runtime_contracts::execution_and_scheduling::*;
use core_contracts::SessionId;

#[test]
fn run_agent_request_is_mute_round_trips_and_defaults_to_none() {
    let mut request = RunAgentRequest::new(
        SessionId::from("session-1"),
        Prompt::text("hello"),
        AgentOptions::new(AgentId::from("agent-1"), "assistant"),
    );
    assert_eq!(request.is_mute, None);

    request.is_mute = Some(true);
    let encoded = serde_json::to_string(&request).unwrap();
    assert!(encoded.contains(r#""is_mute":true"#));
    let decoded: RunAgentRequest = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded.is_mute, Some(true));

    let legacy = r#"{"session_id":"session-1","prompt":{"text":"hello"},"agent_options":{"agent_id":"agent-1","agent_name":"assistant","agent_type":"assistant","system_prompt":""}}"#;
    let decoded: RunAgentRequest = serde_json::from_str(legacy).unwrap();
    assert_eq!(decoded.is_mute, None);
}

#[test]
fn run_agent_request_round_trips_through_json() {
    let request = RunAgentRequest::new(
        SessionId::from("session-1"),
        Prompt::text("hello"),
        AgentOptions::new(AgentId::from("agent-1"), "assistant"),
    );
    let encoded = serde_json::to_string(&request).unwrap();
    let decoded: RunAgentRequest = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded, request);
}

#[test]
fn agent_options_source_round_trips_and_defaults_to_empty() {
    let mut options = AgentOptions::new(AgentId::from("agent-1"), "assistant");
    options.source = "compact".into();
    let request =
        RunAgentRequest::new(SessionId::from("session-1"), Prompt::text("hello"), options);
    let encoded = serde_json::to_string(&request).unwrap();
    assert!(encoded.contains(r#""source":"compact""#));
    let decoded: RunAgentRequest = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded.agent_options.source, "compact");

    let legacy = r#"{"session_id":"session-1","prompt":{"text":"hello"},"agent_options":{"agent_id":"agent-1","agent_name":"assistant","agent_type":"assistant","system_prompt":""}}"#;
    let decoded: RunAgentRequest = serde_json::from_str(legacy).unwrap();
    assert_eq!(decoded.agent_options.source, "");
}

#[test]
fn tool_policy_allow_background_round_trips_and_defaults_to_none() {
    // 未声明表示允许：主代理与旧载荷都落在这个分支，运行时按 `unwrap_or(true)` 处理。
    assert_eq!(ToolPolicy::default().allow_background, None);

    let options = AgentOptions {
        presenter: AgentPresenter {
            tool_policy: Some(ToolPolicy {
                allow: None,
                deny: Vec::new(),
                allow_background: Some(false),
            }),
            ..AgentPresenter::default()
        },
        ..AgentOptions::new(AgentId::from("agent-1"), "assistant")
    };
    let request =
        RunAgentRequest::new(SessionId::from("session-1"), Prompt::text("hello"), options);
    let encoded = serde_json::to_string(&request).unwrap();
    assert!(encoded.contains(r#""allow_background":false"#));
    let decoded: RunAgentRequest = serde_json::from_str(&encoded).unwrap();
    assert_eq!(
        decoded
            .agent_options
            .presenter
            .tool_policy
            .and_then(|policy| policy.allow_background),
        Some(false)
    );

    // 旧载荷没有这个字段：策略照常反序列化，能力位读成未声明。
    let legacy = r#"{"tool_policy":{"allow":null,"deny":[]}}"#;
    let policy: ToolPolicy = serde_json::from_str(legacy).unwrap();
    assert_eq!(policy.allow_background, None);
}

#[test]
fn agent_options_agent_kind_round_trips_and_defaults_to_none() {
    let mut options = AgentOptions::new(AgentId::from("agent-1"), "assistant");
    options.agent_kind = Some(AgentKind::Background);
    let request =
        RunAgentRequest::new(SessionId::from("session-1"), Prompt::text("hello"), options);
    let encoded = serde_json::to_string(&request).unwrap();
    assert!(encoded.contains(r#""agent_kind":"background""#));
    let decoded: RunAgentRequest = serde_json::from_str(&encoded).unwrap();
    assert_eq!(
        decoded.agent_options.agent_kind,
        Some(AgentKind::Background)
    );

    // 主代理不声明形态；旧载荷没有这个字段时同样读成 None，不回填任何默认形态。
    let legacy = r#"{"session_id":"session-1","prompt":{"text":"hello"},"agent_options":{"agent_id":"agent-1","agent_name":"assistant","agent_type":"assistant","system_prompt":""}}"#;
    let decoded: RunAgentRequest = serde_json::from_str(legacy).unwrap();
    assert_eq!(decoded.agent_options.agent_kind, None);
    assert_eq!(AgentOptions::default().agent_kind, None);
    assert_eq!(AgentContext::default().agent_kind, None);
}

#[test]
fn agent_context_optional_fields_round_trip_and_default_to_none() {
    let input = ContextAssemblyInput {
        context: AgentContext {
            agent_name: "compact".into(),
            extras: Some([("module.key".to_owned(), serde_json::json!(1))].into()),
            source: Some("compact".into()),
            presenter: AgentPresenter {
                tool_policy: Some(ToolPolicy {
                    allow: Some(vec!["read".into()]),
                    deny: vec!["write".into()],
                    ..ToolPolicy::default()
                }),
                model: Some(ModelRef::new("provider", "model")),
                ..AgentPresenter::default()
            },
            ..AgentContext::default()
        },
        ..ContextAssemblyInput::default()
    };
    let encoded = serde_json::to_string(&input).unwrap();
    let decoded: ContextAssemblyInput = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded.context, input.context);

    // 旧快照没有这些字段，反序列化应保持未声明而不是失败。
    let mut legacy: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    let context = legacy["context"].as_object_mut().unwrap();
    for field in ["extras", "source", "presenter"] {
        context.remove(field);
    }
    let encoded = serde_json::to_string(&legacy).unwrap();
    let decoded: ContextAssemblyInput = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded.context.extras, None);
    assert_eq!(decoded.context.source, None);
    assert_eq!(decoded.context.presenter, AgentPresenter::default());
}

#[test]
fn run_request_carries_no_interactive_declaration() {
    // 交互式语义属于进程的启动方式，由宿主的启动上下文给出，运行请求不再携带。
    let request = RunAgentRequest::new(
        SessionId::from("session-1"),
        Prompt::text("hello"),
        AgentOptions::new(AgentId::from("agent-1"), "assistant"),
    );
    let encoded = serde_json::to_value(&request).unwrap();
    assert!(encoded.get("interactive").is_none());
    let decoded: RunAgentRequest = serde_json::from_value(encoded).unwrap();
    assert_eq!(decoded, request);

    // 删除前发出的请求仍带该字段；反序列化忽略它，不因未知字段失败。
    let mut legacy = serde_json::to_value(&request).unwrap();
    legacy["interactive"] = serde_json::json!(false);
    let decoded: RunAgentRequest = serde_json::from_value(legacy).unwrap();
    assert_eq!(decoded, request);
}
#[test]
fn context_and_snapshot_keep_the_interactive_decision_for_legacy_payloads() {
    // 旧快照没有该字段时按交互式解析，空快照同样取缺省值。
    let mut encoded = serde_json::to_value(AgentContext {
        interactive: false,
        ..AgentContext::default()
    })
    .unwrap();
    encoded.as_object_mut().unwrap().remove("interactive");
    let decoded: AgentContext = serde_json::from_value(encoded).unwrap();
    assert!(decoded.interactive);
    assert!(AgentContext::default().interactive);

    let snapshot = AgentSnapshot {
        identity: AgentIdentity::default(),
        agent_state: AgentState {
            status: VisibilityStatus::Idle,
            loop_status: LoopStatus::Idle,
            agent_status: AgentStatus::Idle,
        },
        interactive: false,
    };
    let encoded = serde_json::to_value(&snapshot).unwrap();
    assert_eq!(encoded["interactive"], serde_json::json!(false));
    let decoded: AgentSnapshot = serde_json::from_value(encoded).unwrap();
    assert_eq!(decoded, snapshot);
    let mut legacy = serde_json::to_value(&snapshot).unwrap();
    legacy.as_object_mut().unwrap().remove("interactive");
    let decoded: AgentSnapshot = serde_json::from_value(legacy).unwrap();
    assert!(decoded.interactive);
}

#[test]
fn prompt_parts_round_trip_and_default_empty() {
    let plain = Prompt::text("hello");
    assert!(plain.parts.is_empty());

    let prompt = Prompt {
        text: "hello".into(),
        parts: vec![
            PromptPart::Text {
                text: "hello".into(),
            },
            PromptPart::File {
                id: Some("file-1".into()),
                media_type: "text/plain".into(),
                filename: Some("note.txt".into()),
                url: "file:///note.txt".into(),
                source: None,
            },
            PromptPart::Agent {
                name: "helper".into(),
                prompt: Some("do it".into()),
                extras: Default::default(),
            },
            PromptPart::Subtask {
                description: Some("subtask".into()),
                extras: Default::default(),
            },
        ],
    };
    let encoded = serde_json::to_string(&prompt).unwrap();
    let decoded: Prompt = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded, prompt);
    assert!(
        serde_json::from_str::<Prompt>(r#"{"text":"hello"}"#)
            .unwrap()
            .parts
            .is_empty()
    );
}

#[test]
fn completed_report_is_safe_to_release() {
    let report = LoopReport::completed(
        RuntimeId::from("rt"),
        SessionId::from("s"),
        AgentInstanceId::from("i"),
        SubmissionId::from("sub"),
        RunId::from("run"),
    );
    assert!(report.cleanup.safe_to_release);
    assert_eq!(report.outcome, LoopOutcome::Completed);
}

/// `Continuation` 可以附带一段追加输入；旧数据没有这个字段时能正常读取。
#[test]
fn continuation_input_is_optional_for_older_data() {
    let older: Continuation =
        serde_json::from_str(r#"{"is_continue":true,"source":"hook","reason":"incomplete"}"#)
            .expect("没有 input 字段的数据仍然可以读取");
    assert_eq!(older.input, None);

    let current: Continuation = serde_json::from_str(
        r#"{"is_continue":true,"source":"hook","reason":"incomplete","input":"answer part two"}"#,
    )
    .expect("带 input 字段的数据可以读取");
    assert_eq!(current.input.as_deref(), Some("answer part two"));
}
