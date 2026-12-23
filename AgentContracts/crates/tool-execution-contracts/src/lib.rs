// 本 crate 保留已废弃的继承树访问器：`deprecated` 警告只在外部使用者那里有意义。
#![allow(deprecated)]

//! Contracts of the `tool_execution` unit: its domain ports and Service slots.

pub mod tool_access;
pub use tool_access::*;
pub mod tool_runtime;
pub use tool_runtime::*;
pub mod artifact;
pub use artifact::*;

pub mod services;
pub use services::*;
