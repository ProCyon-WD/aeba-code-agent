//! In-process Service slots of this unit; each slot wraps a domain port.

mod inference;
pub mod model;
mod settings;
pub use inference::{LlmRuntimeBinder, LlmRuntimeService};
pub use model::*;
pub use settings::ThinkingNotifications;
