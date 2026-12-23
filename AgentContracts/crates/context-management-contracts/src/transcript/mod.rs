//! transcript 插件契约。

pub mod service;
pub mod transcript;

pub use transcript::*;

pub const PLUGIN_NAMES: &[&str] = &["transcript"];
