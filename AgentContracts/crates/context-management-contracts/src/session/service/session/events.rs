use crate::session::{
    MessageCreatedPayload, SessionActivityPayload, SessionClosedPayload, SessionCreatedPayload,
    SessionDeletedPayload, SessionRestoredPayload, SessionStartPayload,
    SessionStateRestoredPayload,
};
use cordis_rs::Event;
use core_domain_events::EventEnvelope;

/// 会话开始运行：新建或恢复完成后、`SessionStart` hook 之前发布。
///
/// 订阅方用它初始化按会话作用域的分段缓存；恢复既有会话同样发布，区别记在 `source`。
pub struct SessionStartEvent;

impl Event for SessionStartEvent {
    const NAME: &'static str = "session/start";
    type Args = SessionStartPayload;
    type Output = ();
}

/// 会话成功登记后发布的 Cordis 事件 `session/created`，通过 `parallel` 分发并等待全部订阅方执行完成。
/// 由 `session-management` 组件发布：事件名带域前缀，业务属性放在 `EventEnvelope` 里，会话归属在外层。
///
/// **仅新建**：恢复已有会话只发布 [`SessionStateRestoredEvent`]，不重发本事件——`session-meta`
/// 订阅它触发 `session-meta/create` 初值 hook，恢复重发会覆盖已持久化的元数据。
/// 订阅方在创建返回前跑 SessionStart hook、写会话消息；发布方等待它们完成后再交出会话句柄，
/// 首轮"先读修订、再以该修订追加"才不会与这些写入并发抢修订。
pub struct SessionCreatedEvent;

impl Event for SessionCreatedEvent {
    const NAME: &'static str = "session-management/session/created";
    type Args = EventEnvelope<SessionCreatedPayload>;
    type Output = ();
}

/// 转录恢复后发布 `session/state-restored`，通过 `parallel` 分发并等待全部订阅方执行完成；元数据由
/// session-meta 订阅并回填。
///
/// 与 [`SessionCreatedEvent`] 同理：订阅方在恢复返回前重放状态、跑 SessionStart hook（`resume`），
/// 发布方等待它们完成后再交出会话句柄。
/// 由 `session-management` 组件发布：事件名带域前缀，业务属性放在 `EventEnvelope` 里，会话归属在外层。
pub struct SessionStateRestoredEvent;

impl Event for SessionStateRestoredEvent {
    const NAME: &'static str = "session-management/session/state-restored";
    type Args = EventEnvelope<SessionStateRestoredPayload>;
    type Output = ();
}

/// 转录加载完成后发布 `session/restored`，通过 `emit` 分发，携带重建工具结果替换状态所需的会话历史。
pub struct SessionRestoredEvent;

impl Event for SessionRestoredEvent {
    const NAME: &'static str = "session/restored";
    type Args = SessionRestoredPayload;
    type Output = ();
}

/// 会话完成 dispose 后发布 `session/next/closed`，通过 `emit` 分发。
/// 由 `session-management` 组件发布：事件名带域前缀，业务属性放在 `EventEnvelope` 里，会话归属在外层。
///
/// 对外 SSE 事件名是 `session.deleted`：会话关闭后不再可用，沿用它兼容既有客户端。
pub struct SessionClosedEvent;

impl Event for SessionClosedEvent {
    const NAME: &'static str = "session-management/session/next/closed";
    type Args = EventEnvelope<SessionClosedPayload>;
    type Output = ();
}

/// 会话删除完成后发布 `session/next/deleted`，通过 `parallel` 分发并等待全部订阅方执行完成。
/// 由 `session-management` 组件发布：事件名带域前缀，业务属性放在 `EventEnvelope` 里，会话归属在外层。
///
/// 订阅方没有决策可返回；这个事件只告知删除已生效，删除结果不取决于订阅方是否成功。
/// 对外 SSE 事件名是 `session.next.deleted`。
pub struct SessionDeletedEvent;

impl Event for SessionDeletedEvent {
    const NAME: &'static str = "session-management/session/next/deleted";
    type Args = EventEnvelope<SessionDeletedPayload>;
    type Output = ();
}

/// 一条消息追加成功后发布 `message/created`，通过 `emit` 分发。
/// 由 `session-management` 组件发布：事件名带域前缀，业务属性放在 `EventEnvelope` 里，会话归属在外层。
///
/// 只由 `append_message` 发布；`insert_message` 和 `replace_message` 写入的消息不发布本事件。
pub struct MessageCreatedEvent;

impl Event for MessageCreatedEvent {
    const NAME: &'static str = "session-management/message/created";
    type Args = EventEnvelope<MessageCreatedPayload>;
    type Output = ();
}

/// 工具执行或模型调用开始时发布 `session/activity-started`，通过 `emit` 分发；session 据此维护租约计数与心跳。
pub struct SessionActivityStartedEvent;

impl Event for SessionActivityStartedEvent {
    const NAME: &'static str = "session/activity-started";
    type Args = SessionActivityPayload;
    type Output = ();
}

/// 工具执行或模型调用结束时发布 `session/activity-stopped`，通过 `emit` 分发；计数归零时刷新空闲计时。
pub struct SessionActivityStoppedEvent;

impl Event for SessionActivityStoppedEvent {
    const NAME: &'static str = "session/activity-stopped";
    type Args = SessionActivityPayload;
    type Output = ();
}
