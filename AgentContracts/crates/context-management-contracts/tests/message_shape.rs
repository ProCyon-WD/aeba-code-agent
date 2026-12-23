//! 会话消息与转录条目的形状：转录条目直接使用消息协议形态，`type` 区分消息与内容块，
//! user/assistant 的 `message` 为 `{id, role, content}`，附件载荷收在内层 `message` 里。
//! 契约只定义数据结构，这里只用结构体字面量和序列化。

use std::collections::BTreeMap;

use context_management_contracts::session::{MessageBlock, MessageId, ParentType, PartKind};
use context_management_contracts::transcript::transcript::{
    AssistantEntryInput, AssistantMessage, ChainEntryInput, MessageFlags, MessagePart,
    ProviderEntryInput, ProviderMessage, SessionInitEntry, SessionInitEntryInput, SystemEntryInput,
    SystemMessage, TranscriptMessage, TranscriptMessageInput, UsagePayload, UserContent,
    UserEntryInput, UserMessage,
};
use core_contracts::ToolCallId;
use serde_json::json;

fn chain() -> ChainEntryInput {
    ChainEntryInput {
        uuid: Some("u1".to_owned()),
        timestamp: "2026-12-09T00:00:00.000Z".to_owned(),
        is_sidechain: false,
        cwd: "/tmp".to_owned(),
        user_type: "external".to_owned(),
        version: "1".to_owned(),
    }
}

fn user_message(text: &str) -> UserMessage {
    UserMessage {
        id: MessageId::default(),
        role: "user".to_owned(),
        content: UserContent::Text(text.to_owned()),
        synthesized: false,
        metadata: None,
    }
}

fn assistant_message(content: Vec<MessagePart>) -> AssistantMessage {
    AssistantMessage {
        id: MessageId::default(),
        kind: "message".to_owned(),
        role: "assistant".to_owned(),
        content,
        provider_id: Some("volc-test".to_owned()),
        model_id: Some("glm-5.4".to_owned()),
        metadata: None,
        usage: Some(UsagePayload {
            input_tokens: 12,
            cache_creation_input_tokens: 0,
            cache_read_input_tokens: 8,
            output_tokens: 3,
        }),
        is_api_error: false,
        stop_reason: Some("end_turn".to_owned()),
        model_response_id: None,
        synthesized: false,
    }
}

fn steer_input() -> TranscriptMessageInput {
    TranscriptMessageInput::Attachment(ProviderEntryInput {
        chain: chain(),
        meta: BTreeMap::new(),
        message: ProviderMessage {
            provider_type: "steer".to_owned(),
            content: json!("继续"),
            part_kind: None,
            message_id: None,
        },
    })
}

fn user_input(meta: BTreeMap<String, serde_json::Value>) -> TranscriptMessageInput {
    TranscriptMessageInput::User(UserEntryInput {
        chain: chain(),
        flags: MessageFlags::default(),
        meta,
        message: user_message("你好"),
        is_user_prompt: false,
    })
}

fn assistant_input() -> TranscriptMessageInput {
    TranscriptMessageInput::Assistant(AssistantEntryInput {
        chain: chain(),
        message: assistant_message(vec![
            MessagePart::Text {
                text: "我来读".to_owned(),
            },
            MessagePart::ToolUse {
                id: "call-1".to_owned(),
                name: "Read".to_owned(),
                input: json!({"path": "a.txt"}),
            },
        ]),
    })
}

/// 会话消息模型（内存/接口用）仍按 `part_type` 序列化，与转录条目的 `type` 无关。
#[test]
fn message_block_round_trips_with_part_type() {
    let text = serde_json::to_value(MessageBlock::Text {
        text: "a".to_owned(),
    })
    .unwrap();
    assert_eq!(text, json!({ "part_type": "text", "text": "a" }));

    let tool = MessageBlock::ToolUse {
        id: ToolCallId::new("call-1"),
        name: "Read".to_owned(),
        input: json!({}),
    };
    let value = serde_json::to_value(&tool).unwrap();
    assert_eq!(value["part_type"], "tool_use");

    let back: MessageBlock = serde_json::from_value(value).unwrap();
    assert!(
        matches!(&back, MessageBlock::ToolUse { id, name, .. } if id.as_str() == "call-1" && name == "Read"),
        "unexpected block: {back:?}"
    );
}

#[test]
fn tool_result_without_the_error_flag_reads_as_a_success() {
    let value = json!({ "part_type": "tool_result", "tool_use_id": "call-1", "content": "ok" });

    let back: MessageBlock = serde_json::from_value(value).unwrap();

    assert!(
        matches!(
            &back,
            MessageBlock::ToolResult {
                is_error: false,
                ..
            }
        ),
        "unexpected block: {back:?}"
    );
}

#[test]
fn unknown_part_type_fails_to_deserialize() {
    let value = json!({ "part_type": "unknown", "text": "a" });

    assert!(serde_json::from_value::<MessageBlock>(value).is_err());
}

#[test]
fn user_entry_serializes_as_the_message_protocol() {
    let user = serde_json::to_value(user_input(BTreeMap::new())).unwrap();
    assert_eq!(user["type"], "user");
    assert_eq!(user["message"]["role"], "user");
    assert_eq!(user["message"]["content"], "你好");
    assert!(user.get("isUserPrompt").is_none(), "{user}");

    let mut prompt = user_input(BTreeMap::new());
    let TranscriptMessageInput::User(entry) = &mut prompt else {
        unreachable!("user_input builds a user entry");
    };
    entry.is_user_prompt = true;
    let prompt = serde_json::to_value(&prompt).unwrap();
    assert_eq!(prompt["isUserPrompt"], true);
}

#[test]
fn assistant_entry_carries_the_model_and_snake_case_usage() {
    let assistant = serde_json::to_value(assistant_input()).unwrap();
    assert_eq!(assistant["type"], "assistant");
    assert_eq!(assistant["message"]["type"], "message");
    assert_eq!(assistant["message"]["role"], "assistant");
    assert_eq!(assistant["message"]["content"][0]["type"], "text");
    assert_eq!(assistant["message"]["content"][1]["type"], "tool_use");
    assert_eq!(assistant["message"]["providerId"], "volc-test");
    assert_eq!(assistant["message"]["modelId"], "glm-5.4");
    assert_eq!(
        assistant["message"]["usage"],
        json!({
            "input_tokens": 12,
            "cache_creation_input_tokens": 0,
            "cache_read_input_tokens": 8,
            "output_tokens": 3,
        })
    );
    // 可选字段缺省不写，为真的标志位才写。
    assert!(assistant["message"].get("metadata").is_none());
    assert!(assistant["message"].get("isApiError").is_none());
}

#[test]
fn tool_result_is_a_user_entry_part() {
    let value = json!({
        "type": "user",
        "uuid": "u2",
        "timestamp": "2026-12-09T00:00:00.000Z",
        "sessionId": "s1",
        "version": "1",
        "isSidechain": false,
        "cwd": "/tmp",
        "userType": "external",
        "message": {
            "id": "msg-2",
            "role": "user",
            "content": [{"type": "tool_result", "tool_use_id": "call-1", "content": "文件内容"}],
        },
    });
    let back: TranscriptMessage = serde_json::from_value(value).unwrap();
    let TranscriptMessage::User(entry) = back else {
        panic!("expected a user entry");
    };
    assert!(
        matches!(&entry.message.content, UserContent::Parts(parts) if matches!(&parts[0], MessagePart::ToolResult { tool_use_id, .. } if tool_use_id == "call-1")),
        "{:?}",
        entry.message.content
    );
}

#[test]
fn attachment_payload_lives_inside_its_message() {
    let attachment = serde_json::to_value(steer_input()).unwrap();
    assert_eq!(attachment["type"], "attachment");
    assert_eq!(attachment["message"]["type"], "steer");
    assert_eq!(attachment["message"]["content"], "继续");
    assert!(attachment.get("subtype").is_none());
    assert!(attachment.get("content").is_none());

    let mut value = attachment;
    value["sessionId"] = json!("session-1");
    let back: TranscriptMessage = serde_json::from_value(value).unwrap();
    match back {
        TranscriptMessage::Attachment(entry) => {
            assert_eq!(entry.message.provider_type, "steer");
            assert_eq!(entry.message.content, json!("继续"));
            assert_eq!(entry.chain.uuid, "u1");
        }
        other => panic!("expected an attachment entry, got {other:?}"),
    }
}

#[test]
fn entry_metadata_wins_over_empty_flags() {
    let mut meta = BTreeMap::new();
    meta.insert("isCompactSummary".to_owned(), json!(true));

    let entry = serde_json::to_value(user_input(meta)).unwrap();

    assert_eq!(entry["isCompactSummary"], true);
    assert_eq!(entry["isMeta"], serde_json::Value::Null);
}

#[test]
fn provider_entry_carries_the_part_kind() {
    let mut shown = steer_input();
    let TranscriptMessageInput::Attachment(entry) = &mut shown else {
        unreachable!("steer_input builds an attachment entry");
    };
    entry.message.part_kind = Some(PartKind::File);

    let shown = serde_json::to_value(&shown).unwrap();
    let hidden = serde_json::to_value(steer_input()).unwrap();

    assert_eq!(shown["message"]["partKind"], "file");
    assert_eq!(hidden["message"].get("partKind"), None, "{hidden}");
}

#[test]
fn system_message_keeps_its_envelope() {
    let input = TranscriptMessageInput::System(SystemEntryInput {
        chain: chain(),
        flags: MessageFlags::default(),
        meta: BTreeMap::new(),
        message: Some(SystemMessage {
            id: MessageId::default(),
            content: vec![MessagePart::Text {
                text: "系统提示".to_owned(),
            }],
            synthesized: false,
        }),
    });
    let value = serde_json::to_value(input).unwrap();
    assert_eq!(value["type"], "system");
    assert!(value["message"].get("role").is_none());
    assert_eq!(value["message"]["content"][0]["type"], "text");
}

#[test]
fn session_init_entry_serializes_flat_fields() {
    let input = SessionInitEntryInput {
        chain: chain(),
        permission_mode: Some("default".to_owned()),
        workspace_id: None,
        parent_session_id: Some("session-parent".to_owned()),
        parent_type: Some(ParentType::Parent),
    };
    let mut value = serde_json::to_value(&input).unwrap();
    assert!(value.get("message").is_none());
    assert_eq!(value["cwd"], "/tmp");
    assert_eq!(value["permissionMode"], "default");
    assert_eq!(value["parentType"], "parent");

    // 转录层在追加时为条目补上会话 ID，读取侧要求它存在。
    value["sessionId"] = json!("session-1");
    let back: SessionInitEntry = serde_json::from_value(value).unwrap();
    assert_eq!(back.chain.cwd, "/tmp");
    assert_eq!(back.permission_mode.as_deref(), Some("default"));
    assert_eq!(back.parent_session_id.as_deref(), Some("session-parent"));
    assert_eq!(back.parent_type, Some(ParentType::Parent));
}

/// 旧数据没有 `parentType`：读取为「未记录」，不猜测形态。
#[test]
fn session_init_entry_without_a_parent_type_reads_as_unrecorded() {
    let mut value = json!({
        "type": "system",
        "subtype": "init",
        "sessionId": "session-1",
        "uuid": "u1",
        "timestamp": "2026-12-09T00:00:00.000Z",
        "isSidechain": false,
        "cwd": "/tmp",
        "userType": "external",
        "version": "1",
    });
    let back: SessionInitEntry = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(back.parent_type, None);

    value["parentType"] = json!("fork_root");
    let back: SessionInitEntry = serde_json::from_value(value).unwrap();
    assert_eq!(back.parent_type, Some(ParentType::ForkRoot));
}

#[test]
fn part_kinds_are_the_part_types_of_the_message_api() {
    use core_wire::events::message as wire;

    let expected = [
        (PartKind::Text, json!(wire::TextPartType::Text)),
        (PartKind::Subtask, json!(wire::SubtaskPartType::Subtask)),
        (
            PartKind::Reasoning,
            json!(wire::ReasoningPartType::Reasoning),
        ),
        (PartKind::File, json!(wire::FilePartType::File)),
        (PartKind::Tool, json!(wire::ToolPartType::Tool)),
        (
            PartKind::StepStart,
            json!(wire::StepStartPartType::StepStart),
        ),
        (
            PartKind::StepFinish,
            json!(wire::StepFinishPartType::StepFinish),
        ),
        (PartKind::Snapshot, json!(wire::SnapshotPartType::Snapshot)),
        (PartKind::Patch, json!(wire::PatchPartType::Patch)),
        (PartKind::Agent, json!(wire::AgentPartType::Agent)),
        (PartKind::Retry, json!(wire::RetryPartType::Retry)),
        (
            PartKind::Compaction,
            json!(wire::CompactionPartType::Compaction),
        ),
    ];

    for (kind, wire_type) in expected {
        assert_eq!(json!(kind), wire_type, "{kind:?} 的落盘取值");
    }
}
