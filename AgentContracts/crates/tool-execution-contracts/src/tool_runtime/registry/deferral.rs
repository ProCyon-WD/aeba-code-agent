//! The port that decides whether one listing defers loadable tools.
//!
//! [`ToolSchemaQuery::defer_loading`] is the switch; this port is who may set
//! it. The runtime consumes the port and never reads environment variables or
//! thresholds itself. Implementations travel with the plugin that owns the
//! rule, and trusted assembly injects one into the catalog provider.

use core_contracts::{ModelRef, SessionId};

/// What a policy needs to decide about one request.
#[derive(Clone, Copy, Debug)]
pub struct DeferralContext<'a> {
    /// The session the listing is assembled for.
    pub session_id: &'a SessionId,
    /// The model of the request the listing is assembled for.
    pub model: &'a ModelRef,
    /// Character volume of the deferrable tools visible to the caller.
    pub deferrable_chars: u64,
}

/// Decides whether one request defers its deferrable tools.
pub trait ToolDeferralPolicy: Send + Sync {
    /// Returns `true` when deferrable tools are hidden from this listing until
    /// the session discovers them.
    fn should_defer(&self, context: DeferralContext<'_>) -> bool;
}
