//! Contracts of the `session_management` unit: its domain ports and Service slots.

pub mod session_artifacts;
pub use session_artifacts::*;
pub mod session_catalog;
pub use session_catalog::*;
pub mod session_data;
pub use session_data::*;
pub mod session_deletion;
pub use session_deletion::*;
pub mod session_export;
pub use session_export::*;
pub mod session_projection;
pub use session_projection::*;
pub mod snapshot_capture;
pub use snapshot_capture::*;
pub mod memory;
pub use memory::*;

pub mod services;
pub use services::*;

pub mod context;
pub mod session;
pub mod transcript;

pub use context::DecisionAction;

pub use core_contracts::{CancellationToken, CheckpointId, SessionId, TurnId, WorkspaceId};
/// 统一事件外层：`session-management` 通知事件的 `Args` 都是 `EventEnvelope<业务属性>`。
pub use core_domain_events::EventEnvelope;

use std::{future::Future, pin::Pin};

/// 供进程内异步接口以 trait object 形式使用的返回类型。
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
