//! SSE 公共事件与内部事实通告的共享类型。
//!
//! 业务插件先绑定 workspace Scope，再发布公共事件；总线不从 payload 或业务库推导归属。
//! 已确认的公共事件写入独立文件日志，实时和续传使用相同记录；游标属于具体读取视图。
//! SessionFact 是独立的业务提交事实，不能据此假定所有会话状态都写入 SQLite。

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use core_domain_events::EventVisibility as EnvelopeVisibility;

/// 总线规范出口：业务字段仅保存在 properties，日志身份不属于业务载荷。
pub type PublicEventEnvelope = core_domain_events::EventEnvelope<Value>;

/// 事件发布失败，调用者不得将失败当作已交付。
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum EventAppendError {
    /// 所属总线代次已退役。
    #[error("event bus generation has retired")]
    Retired,
    /// 序号已耗尽，必须创建新的运行身份。
    #[error("event sequence exhausted")]
    SequenceExhausted,
    /// 有界工作队列已满。
    #[error("event bus worker queue is full")]
    Busy,
    /// 工作线程不可用。
    #[error("event bus worker is unavailable")]
    Unavailable,
    /// 保留的业务恢复失败分类，不代表 SSE 仍会查询业务快照。
    #[error("session_recovery_required")]
    RecoveryRequired,
    /// 事件上下文缺失或非法（来源端口返回无效上下文）。
    #[error("event source context is missing or invalid")]
    InvalidContext,
    /// 同发布键异载荷摘要：重复发布同一条事实时载荷变了。
    #[error("publication key conflicts with an accepted record")]
    PublicationConflict,
    /// 发布键超出去重窗口（重发太迟）。
    #[error("publication is outside the dedup window")]
    PublicationExpired,
    /// 被写侧过滤器拦下，未落盘。
    #[error("publication rejected by a write filter")]
    Filtered,
}

/// 发布确认：公共事件路径在独立事件日志同步成功后返回此身份。
#[derive(Clone, Debug)]
pub struct EventAppendReceipt {
    pub event: ServerEvent,
}

/// 会话存储自己的提交事实，供业务消费者使用，不代表 SSE 完整状态来源。
/// 公共 SSE 仍需公开投影和预先绑定的 Scope；缺失 directory 不会降级为全局。
#[derive(Clone, Debug)]
pub struct SessionFact {
    /// 事实归属会话。
    pub session_id: String,
    /// 事实归属 Turn。
    pub turn_id: Option<String>,
    /// 父会话元数据，不用于推导 workspace。
    pub parent_session_id: Option<String>,
    /// 业务事务捕获的目录元数据；缺失不决定公共事件的归属。
    pub directory: Option<String>,
    /// 会话域事实类型（如 `TurnCompleted`、`ApprovalRequested`、`SessionArchived`）。
    pub fact: String,
    /// 幂等状态通告载荷。
    pub payload: Value,
}

/// 不含会话标识或业务正文的总线聚合观测。
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct SseEventBusObservation {
    pub active_streams: u64,
    pub queued_operations: usize,
    pub streaming_channels: usize,
    /// 已接收公共通知累计数（包括已登记的流式增量）。
    pub notifications: u64,
    /// 映射丢弃计数：限速超限。
    pub mapping_dropped_rate_limited: u64,
    /// 映射丢弃计数：投影过滤。
    pub mapping_dropped_filtered: u64,
    /// 映射丢弃计数：上下文缺失。
    pub mapping_dropped_invalid_context: u64,
    /// 映射丢弃计数：监听回调 panic。
    pub mapping_dropped_panicked: u64,
    pub lagged_receivers: u64,
}

/// SSE 事件总线的统一事件结构。
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ServerEvent {
    /// 事实身份，格式 `{journalIdentity}:{sequence}`；不是 SSE 视图游标。
    pub id: String,
    /// 同一事件日志内单调递增的记录序号，重启后延续。
    pub sequence: u64,
    /// 事件类型字符串。
    pub event_type: String,
    /// 关联会话 ID。
    pub session_id: Option<String>,
    /// 父会话元数据，不用于推导 workspace。
    pub parent_session_id: Option<String>,
    /// 事件数据。workspace 归属另由发布来源绑定，不能从载荷猜测。
    pub payload: Value,
    /// ISO-8601 时间戳。
    pub created_at: String,
}

/// 事件追加输入。公开发布需要同时提供已绑定的来源；本类型不承担路由。
#[derive(Clone, Debug)]
pub struct EventAppendInput {
    pub event_type: String,
    pub session_id: Option<String>,
    pub parent_session_id: Option<String>,
    pub payload: Value,
    /// 发布方已有规范外层时原样保存；归属仍需与签发的 Scope 一致。
    pub envelope: Option<PublicEventEnvelope>,
}

impl EventAppendInput {
    /// 创建追加输入。无会话事件传 `None`。
    pub fn new(event_type: impl Into<String>, session_id: Option<String>, payload: Value) -> Self {
        Self {
            event_type: event_type.into(),
            session_id,
            parent_session_id: None,
            payload,
            envelope: None,
        }
    }

    /// 补充父会话元数据；公开事件归属由来源绑定决定。
    pub fn with_parent_session_id(mut self, parent: Option<String>) -> Self {
        self.parent_session_id = parent;
        self
    }

    pub fn from_envelope(envelope: PublicEventEnvelope) -> Self {
        Self {
            event_type: envelope.r#type.clone(),
            session_id: envelope.session_id.clone(),
            parent_session_id: None,
            payload: envelope.properties.clone(),
            envelope: Some(envelope),
        }
    }
}

/// 连接/注册租约；释放后撤销未来回调，已开始的回调可以完成。
pub struct EventRegistration(Option<Box<dyn FnOnce() + Send + Sync>>);

impl EventRegistration {
    pub fn new(cleanup: impl FnOnce() + Send + Sync + 'static) -> Self {
        Self(Some(Box::new(cleanup)))
    }
}

impl Drop for EventRegistration {
    fn drop(&mut self) {
        if let Some(cleanup) = self.0.take() {
            cleanup();
        }
    }
}

impl std::fmt::Debug for EventRegistration {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EventRegistration")
            .finish_non_exhaustive()
    }
}
