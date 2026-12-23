//! Model call lifecycle and session inference settings notifications.
//! Session and workspace identity belong to the envelope. Publishers set its
//! visibility from the event type. Only the SDK projection may leave the process.

use cordis_rs::Event;
use core_contracts::{
    ErrorCategory, ModelUsage, PublicModelError,
    structured_model::{ContentBlock, StopReason},
};
use core_domain_events::{EventEnvelope, EventVisibility};

macro_rules! notification {
    ($name:ident => $key:literal, $payload:ty, $visibility:ident) => {
        pub struct $name;

        impl $name {
            pub const VISIBILITY: EventVisibility = EventVisibility::$visibility;
        }

        impl Event for $name {
            const NAME: &'static str = $key;
            type Args = EventEnvelope<$payload>;
            type Output = ();
        }
    };
}

/// A retry decision for an authorized session model call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionRetryScheduled {
    pub model_request_id: String,
    /// One-based index of the scheduled retry, excluding the initial attempt.
    pub retry_number: u32,
    pub max_retries: u32,
    pub delay_ms: u64,
    pub error_category: ErrorCategory,
}

notification!(
    SessionRetryScheduledEvent => "cac-llm/session.retry_scheduled", SessionRetryScheduled, Public
);

/// Result of one logical model call, after any adapter retries have settled.
/// The SDK projects permitted blocks only when result delivery is enabled.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionModelResultReady {
    pub model_request_id: String,
    pub model_id: String,
    pub result: ModelCallResult,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ModelCallResult {
    Succeeded {
        message_id: Option<String>,
        content: Vec<ContentBlock>,
        usage: ModelUsage,
        stop_reason: StopReason,
    },
    Failed(PublicModelError),
}

notification!(
    SessionModelResultReadyEvent => "cac-llm/session.model_result_ready", SessionModelResultReady, Public
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoveryMode {
    NonStreaming,
}

/// A queue driver without a session supplies the workspace on the envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueueStatusChanged {
    pub model_request_id: String,
    pub queue_count: u32,
    pub estimated_wait_seconds: u64,
}

notification!(
    QueueStatusChangedEvent => "cac-llm-enterprise/queue.status_changed", QueueStatusChanged, Internal
);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamingFallback {
    pub model_request_id: String,
    pub attempt_id: u32,
    pub recovery_mode: RecoveryMode,
    pub reason: String,
}

notification!(
    StreamingFallbackEvent => "cac-llm/retry.streaming_fallback", StreamingFallback, Public
);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThinkingChanged {
    pub thinking_enabled: bool,
}

notification!(
    ThinkingChangedEvent => "cac-llm/settings.thinking_changed", ThinkingChanged, Internal
);

/// Confirmed terminal failure. Agent Runtime owns the public session error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionModelRequestFailed {
    pub model_request_id: String,
    /// Total attempts started, including the initial request.
    pub attempt_count: u32,
    pub error_category: ErrorCategory,
    pub error_message: String,
}

notification!(
    SessionModelRequestFailedEvent => "cac-llm/session.request_failed", SessionModelRequestFailed, Internal
);
