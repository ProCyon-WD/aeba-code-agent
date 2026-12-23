//! session 插件契约。

pub mod service;
pub mod session;

pub use session::*;

pub const PLUGIN_NAMES: &[&str] = &["session"];
