//! context 插件契约。

pub mod context;
#[path = "context-attachments/mod.rs"]
pub mod context_attachments;
#[path = "context-prompt/mod.rs"]
pub mod context_prompt;
#[path = "context-token-meter/mod.rs"]
pub mod context_token_meter;
pub mod service;

pub use context::*;
pub use context_attachments::*;
pub use context_prompt::*;
pub use context_token_meter::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionAction {
    Abort,
    Final,
}

pub const PLUGIN_NAMES: &[&str] = &[
    "context",
    "context-attachments",
    "context-prompt",
    "context-token-meter",
];
