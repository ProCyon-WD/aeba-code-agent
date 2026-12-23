//! Durable/transient event semantics and storage facts, without transport or implementation dependencies.
//!
//! 进程内事件的统一外层结构见 [`envelope`] 模块；本文件其余部分描述持久事实的存储语义。
mod catalog;
pub use catalog::*;
mod envelope;
pub use envelope::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Durability {
    Durable,
    Transient,
}

/// 经过存储层读取的持久事实，保留内容引用、摘要及原始时间。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventRecord {
    pub event_id: String,
    pub session_id: String,
    pub turn_id: Option<String>,
    pub sequence: i64,
    pub event_type: String,
    pub event_version: i64,
    pub payload_json: Option<String>,
    pub payload_digest: String,
    pub payload_reference: Option<String>,
    pub occurred_at: String,
}
