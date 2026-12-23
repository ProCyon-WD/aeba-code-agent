//! Framework-independent execution protocol shared by kernels and host adapters.
//!
//! This leaf package contains no plugin framework, database, transport or product types.
#![forbid(unsafe_code)]

mod ids;
pub use ids::*;
pub mod agent_kernel;

/// A logical model identity resolved by the host before execution.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelRef {
    /// Optional provider identity, resolved before opening a model call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
    /// Provider-local model identity.
    pub model_id: String,
}
