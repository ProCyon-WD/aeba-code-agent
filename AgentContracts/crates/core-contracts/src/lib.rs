#![allow(async_fn_in_trait)]

//! CodeAgent 共享的稳定契约。按标识、上下文、错误、事件、DTO 和 Trait 边界拆分模块。

mod context;
mod dto;
mod errors;
mod events;
mod identity;
mod ids;
pub mod model;
mod model_error;
pub use model_error::*;
mod model_discovery;
pub mod runtime_health;
mod session_lifecycle;
pub mod sse_event;
pub mod structured_model;
pub mod turn_runtime;
pub use model::*;
pub use model_discovery::*;
pub use turn_runtime::*;
mod turn_lifecycle;
mod verified_events;

pub use context::*;
pub use dto::*;
pub use errors::*;
pub use events::*;
pub use identity::*;
pub use ids::*;
pub use session_lifecycle::*;
pub use sse_event::*;
pub use turn_lifecycle::*;
pub use verified_events::*;
mod write_observation;
pub use write_observation::WriteTransactionOutcome;
pub mod capability;
pub mod policy_advice;

pub use core_domain_events::{
    CatalogRefreshOutcome, CatalogRefreshPhase, CatalogRefreshTrigger, Durability, EventRecord,
};
pub type ModelCatalogUpdated = core_domain_events::ModelCatalogUpdated<ModelRouteScope>;
pub type ModelCatalogRefreshFinished =
    core_domain_events::ModelCatalogRefreshFinished<ModelRouteScope>;

pub mod runtime_diagnostics;

pub mod agent_kernel;

pub mod plugin_descriptor;

// 只导出子模块，不做类型 glob：`ids`/`runtime` 中的 `AgentId`、`ModelRef` 与 crate 根的
// `ids::AgentId`、`model::ModelRef` 同名但类型不同，经 `use crate::X` 引用时会产生歧义。

// Preserve the existing macro path while execution IDs live in the pure leaf.
pub use agent_core_spec::id_type;
