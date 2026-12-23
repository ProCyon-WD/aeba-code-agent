//! `task.*` 领域事件属性：注册表发布，终端、SDK 与运行时各自订阅。
//!
//! 属性字段名与 SDK 事件契约一致（`sessionID` 保持驼峰）。归属与投递提示
//! 以 [`TaskEventRouting`] 随属性序列化，字段名带 `_jobs` 前缀：只在进程内传递，
//! SSE 层剥离后不对外输出，SDK 契约类型也不含这些字段。
//!
//! Every event is carried in the unified [`EventEnvelope`]; business fields stay
//! in `properties`.

use cordis_rs::Event;
pub use core_domain_events::{EventEnvelope, EventVisibility};
use serde::{Deserialize, Serialize};

/// The source written to the envelope of every `task.*` event.
pub const SOURCE: &str = "task-jobs";

/// 事件附带的路由与投递提示。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskEventRouting {
    /// 任务所属会话的父会话；终端与 SDK 据此做双路路由。
    #[serde(
        rename = "_jobs_parent_session_id",
        skip_serializing_if = "Option::is_none"
    )]
    pub parent_session_id: Option<String>,
    /// 结果已经由 tool_result 同步返回或读取方已收集终态；运行时不应再把它作为新输入投递。
    #[serde(
        rename = "_jobs_acknowledged",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub acknowledged: bool,
}

impl TaskEventRouting {
    /// `parent_session_id` 在属性上的序列化字段名；SSE 层据此剥离。
    pub const PARENT_FIELD: &'static str = "_jobs_parent_session_id";
    /// `acknowledged` 在属性上的序列化字段名；SSE 层据此剥离。
    pub const ACKNOWLEDGED_FIELD: &'static str = "_jobs_acknowledged";
}

/// `task.started` 的属性。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskStartedProperties {
    #[serde(rename = "sessionID")]
    pub session_id: String,
    pub task_id: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_use_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_id: Option<String>,
    /// 本次登记是否为终态任务续跑。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_resume: Option<bool>,
    /// 工具自定义字段；注册表原样透传，不解释。
    #[serde(flatten)]
    pub attributes: serde_json::Map<String, serde_json::Value>,
    #[serde(flatten)]
    pub routing: TaskEventRouting,
}

impl TaskStartedProperties {
    pub const EVENT_TYPE: &'static str = "task.started";
}

/// `task.progress` 的属性。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskProgressProperties {
    #[serde(rename = "sessionID")]
    pub session_id: String,
    pub task_id: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_use_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_tool_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    /// 工具自定义字段；注册表原样透传，不解释。
    #[serde(flatten)]
    pub attributes: serde_json::Map<String, serde_json::Value>,
    #[serde(flatten)]
    pub routing: TaskEventRouting,
}

impl TaskProgressProperties {
    pub const EVENT_TYPE: &'static str = "task.progress";
}

/// `task.notification` 的属性。`status` 取 completed / failed / stopped。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TaskNotificationProperties {
    #[serde(rename = "sessionID")]
    pub session_id: String,
    pub task_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_use_id: Option<String>,
    pub status: String,
    pub output_file: String,
    pub summary: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<serde_json::Value>,
    /// 结果已经由 tool_result 同步返回；消费端不应再作为新输入投递。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreground: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancelled: Option<bool>,
    /// 这次结算的时刻（Unix 毫秒）。
    ///
    /// 同一任务可以被反复唤醒并多次结算（每次重新登记、各自结算），`task_id` 始终不变；消费方
    /// 用它区分「同一任务的第几次结算」，否则第二次起会被当成同一条事件。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settled_at_ms: Option<i64>,
    /// 工具自定义字段；与 `task.started` 相同，便于消费方不反查注册表。
    #[serde(flatten)]
    pub attributes: serde_json::Map<String, serde_json::Value>,
    #[serde(flatten)]
    pub routing: TaskEventRouting,
}

impl TaskNotificationProperties {
    pub const EVENT_TYPE: &'static str = "task.notification";
}

/// A `task.*` event carried in the unified envelope. Visibility and source are
/// fixed by the event type; a publisher cannot change them.
///
/// The publisher generates the id and the timestamp and hands both to
/// [`Self::envelope`]; the contract never generates ids or reads process state.
pub trait TaskEvent: Event<Output = ()> {
    /// Business properties of the event.
    type Properties;

    /// Builds the envelope for an event owned by `session_id`.
    fn envelope(
        event_id: String,
        timestamp: String,
        session_id: &str,
        properties: Self::Properties,
    ) -> EventEnvelope<Self::Properties>;
}

/// Defines a `task.*` notification carried in the unified envelope.
macro_rules! task_notification {
    ($(#[$meta:meta])* $name:ident => $event:literal, $args:ty) => {
        $(#[$meta])*
        pub struct $name;

        impl Event for $name {
            const NAME: &'static str = $event;
            type Args = EventEnvelope<$args>;
            type Output = ();
        }

        impl TaskEvent for $name {
            type Properties = $args;

            fn envelope(
                event_id: String,
                timestamp: String,
                session_id: &str,
                properties: Self::Properties,
            ) -> EventEnvelope<Self::Properties> {
                EventEnvelope::new(event_id, $event, timestamp, properties)
                    .with_visibility(EventVisibility::Public)
                    .with_source(SOURCE)
                    .with_session_id(session_id)
            }
        }
    };
}

task_notification!(
    /// A registered task started running.
    TaskStarted => "task.started",
    TaskStartedProperties
);

task_notification!(
    /// A background task reported progress.
    TaskProgress => "task.progress",
    TaskProgressProperties
);

task_notification!(
    /// A task reached a terminal state.
    TaskNotification => "task.notification",
    TaskNotificationProperties
);
