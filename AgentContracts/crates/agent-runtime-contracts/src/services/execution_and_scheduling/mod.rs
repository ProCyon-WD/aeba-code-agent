//! 执行与调度的接口契约：由 Runtime、Loop 和外部适配器实现的端口在此声明。
//!
//! 数据、错误和报告类型仍由 `core-contracts` 的 `execution_and_scheduling` 提供；
//! 本模块只保存跨插件共享的接口定义，不携带任何生产实现类型。

pub mod delegates;
pub use delegates::*;
pub mod r#loop;
pub use r#loop::*;
pub mod events;
pub mod loop_events;
pub use loop_events::*;
pub mod recovery;
pub mod runtime;
pub use recovery::*;
pub use runtime::*;
