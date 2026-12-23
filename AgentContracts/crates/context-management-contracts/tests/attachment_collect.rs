//! 附件收集事件：一个事件 + phase 变体，公共字段只在载荷上定义一次。

use std::collections::BTreeMap;

use context_management_contracts::SessionId;
use context_management_contracts::context::QuerySource;
use context_management_contracts::context::context_attachments::{
    AttachmentCollectPayload, AttachmentCollectPhase, Prompt,
};
use context_management_contracts::context::service::context_attachments::AttachmentCollectEvent;
use context_management_contracts::session::{AttachmentMessage, Message, MessageHead, MessageId};
use cordis_rs::Event;
use core_contracts::{CancellationToken, ModelRef, TurnId};

fn payload(phase: AttachmentCollectPhase) -> AttachmentCollectPayload {
    AttachmentCollectPayload {
        session_id: SessionId::from("session-1"),
        query_source: QuerySource("main".into()),
        model: ModelRef {
            provider_id: Some("provider".into()),
            model_id: "model".into(),
        },
        messages: Vec::<Message>::new(),
        cancellation: CancellationToken::new(),
        phase,
        attachments: Vec::new(),
    }
}

#[test]
fn collect_event_uses_slash_name() {
    assert_eq!(AttachmentCollectEvent::NAME, "context/attachments/collect");
}

#[test]
fn context_assembly_phase_carries_window_and_model_limits() {
    let payload = payload(AttachmentCollectPhase::ContextAssembly {
        context_window: 200_000,
        max_input: 180_000,
        max_output: 20_000,
    });
    let AttachmentCollectPhase::ContextAssembly {
        context_window,
        max_input,
        max_output,
    } = payload.phase
    else {
        panic!("phase must stay ContextAssembly");
    };
    assert_eq!(
        (context_window, max_input, max_output),
        (200_000, 180_000, 20_000)
    );
}

#[test]
fn user_prompt_submit_phase_carries_the_submitted_prompt() {
    let prompt = Prompt::text("改一下 context-attachments");
    let payload = payload(AttachmentCollectPhase::UserPromptSubmit {
        prompt: prompt.clone(),
    });
    let AttachmentCollectPhase::UserPromptSubmit { prompt: carried } = payload.phase else {
        panic!("phase must stay UserPromptSubmit");
    };
    assert_eq!(carried, prompt);
}

#[test]
fn turn_phases_carry_the_turn_id() {
    let start = payload(AttachmentCollectPhase::TurnStart {
        turn_id: TurnId::from("turn-1"),
    });
    let end = payload(AttachmentCollectPhase::TurnEnd {
        turn_id: TurnId::from("turn-1"),
    });
    assert!(matches!(
        start.phase,
        AttachmentCollectPhase::TurnStart { .. }
    ));
    assert!(matches!(end.phase, AttachmentCollectPhase::TurnEnd { .. }));
}

#[test]
fn payload_keeps_the_attachment_accumulator_alongside_the_phase() {
    let mut payload = payload(AttachmentCollectPhase::TurnEnd {
        turn_id: TurnId::from("turn-1"),
    });
    payload.attachments.push(AttachmentMessage {
        head: MessageHead {
            id: MessageId::default(),
            uuid: String::new(),
            timestamp: String::new(),
            is_persist: true,
            is_mute: false,
            meta: BTreeMap::new(),
        },
        subtype: "file".to_owned(),
        content: serde_json::json!("file body"),
        part_kind: None,
    });
    assert_eq!(payload.attachments.len(), 1);
    assert_eq!(payload.query_source.0, "main");
}
