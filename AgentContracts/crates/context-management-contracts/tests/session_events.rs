//! 上下文模块对内发布的 Cordis 事件统一使用 `域/事件` 命名；对外的 SSE 事件名另行约定。
//!
//! `session-management` 组件发布的通知事件以 `EventEnvelope` 包裹，会话归属写在外层，
//! 载荷里不再重复 `session_id`。

use context_management_contracts::EventEnvelope;
use context_management_contracts::context::service::context::{
    ContextPostContextEvent, ContextPreContextEvent,
};
use context_management_contracts::context::service::context_attachments::AttachmentCollectEvent;
#[allow(deprecated)]
use context_management_contracts::context::service::context_attachments::AttachmentsCollectEvent;
use context_management_contracts::context::service::context_token_meter::{
    ContextPostUsageEvent, ContextPreUsageEvent,
};
use context_management_contracts::session::service::{
    MessageCreatedEvent, SessionActivityStartedEvent, SessionActivityStoppedEvent,
    SessionClosedEvent, SessionCreatedEvent, SessionDeletedEvent, SessionRestoredEvent,
    SessionStateRestoredEvent,
};
use context_management_contracts::session::{
    MessageCreatedPayload, SessionClosedPayload, SessionCreatedPayload, SessionDeletedPayload,
    SessionRestoreSource, SessionStateRestoredPayload,
};
use cordis_rs::Event;

#[test]
fn session_events_use_slash_names() {
    assert_eq!(
        SessionCreatedEvent::NAME,
        "session-management/session/created"
    );
    assert_eq!(
        SessionStateRestoredEvent::NAME,
        "session-management/session/state-restored"
    );
    assert_eq!(SessionRestoredEvent::NAME, "session/restored");
    assert_eq!(
        SessionClosedEvent::NAME,
        "session-management/session/next/closed"
    );
    assert_eq!(
        SessionDeletedEvent::NAME,
        "session-management/session/next/deleted"
    );
    assert_eq!(
        SessionActivityStartedEvent::NAME,
        "session/activity-started"
    );
    assert_eq!(
        SessionActivityStoppedEvent::NAME,
        "session/activity-stopped"
    );
    assert_eq!(
        MessageCreatedEvent::NAME,
        "session-management/message/created"
    );
}

/// 断言事件 `E` 的 `Args` 恰好是 `EventEnvelope<P>`：闭包参数类型与 `E::Args` 不一致时无法编译。
fn assert_envelope_args<E: Event>(_: fn(E::Args)) {}

#[test]
fn session_management_notifications_wrap_properties_in_the_envelope() {
    assert_envelope_args::<SessionCreatedEvent>(|_: EventEnvelope<SessionCreatedPayload>| {});
    assert_envelope_args::<SessionStateRestoredEvent>(
        |_: EventEnvelope<SessionStateRestoredPayload>| {},
    );
    assert_envelope_args::<SessionClosedEvent>(|_: EventEnvelope<SessionClosedPayload>| {});
    assert_envelope_args::<SessionDeletedEvent>(|_: EventEnvelope<SessionDeletedPayload>| {});
    assert_envelope_args::<MessageCreatedEvent>(|_: EventEnvelope<MessageCreatedPayload>| {});
}

#[test]
fn session_management_properties_do_not_carry_the_session_id() {
    let cwd = std::path::PathBuf::from("/tmp");
    let _created = SessionCreatedPayload {
        cwd: cwd.clone(),
        params: Default::default(),
        parent_session_id: None,
        parent_type: Default::default(),
    };
    let _closed = SessionClosedPayload {
        cwd: None,
        reason: Default::default(),
        parent_session_id: None,
        parent_type: None,
    };
    let _deleted = SessionDeletedPayload {
        parent_session_id: None,
        parent_type: None,
    };
    let _restored = SessionStateRestoredPayload {
        source: SessionRestoreSource::Open,
        cwd,
        created_at: None,
        parent_session_id: None,
        parent_type: None,
    };
}

#[test]
fn context_events_use_slash_names() {
    assert_eq!(ContextPreContextEvent::NAME, "pre/context");
    assert_eq!(ContextPostContextEvent::NAME, "post/context");
    assert_eq!(ContextPreUsageEvent::NAME, "pre/context-usage");
    assert_eq!(ContextPostUsageEvent::NAME, "post/context-usage");
    assert_eq!(AttachmentCollectEvent::NAME, "context/attachments/collect");
    // 旧事件在迁移窗口内继续可用，名称保持不变，未迁移的订阅方不会因升级契约而失效。
    #[allow(deprecated)]
    {
        assert_eq!(AttachmentsCollectEvent::NAME, "context/attachments");
    }
}
