//! 区分逻辑 Agent、运行实例、输入提交、单次 Run 与 Runtime 的标识。
//!
//! `RuntimeId` 与 `AgentInstanceId` 随 [`core_contracts::AgentIdentity`] 定义在
//! `core-contracts`（身份要随 `CallContext` 跨插件传递），这里保持原路径转出，调用方不用改
//! `use`。

pub use core_contracts::{AgentInstanceId, RuntimeId};

use core_contracts::id_type;

id_type!(AgentId);
id_type!(SubmissionId);
id_type!(RunId);
