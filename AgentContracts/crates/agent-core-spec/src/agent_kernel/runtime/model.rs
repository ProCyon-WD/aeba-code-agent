//! ModelPort DTOs: capabilities, immutable preparation, before_send observation
//! and reply streaming (ports.md 4.3/5.2). Shapes not fixed by the design are
//! candidates pending contract freeze.

use super::{AssembledContext, EphemeralDelta};
use crate::TurnId;
use crate::agent_kernel::{
    AttemptId, BarrierReceipt, Digest, ModelBinding, ModelBlock, RunId, UsageSnapshot,
};
use serde::{Deserialize, Serialize};

/// Capability query bound to one model binding. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelCapabilityQuery {
    /// The binding whose capabilities are queried.
    pub binding: ModelBinding,
}

/// Whether real server-side continuation is available.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ContinuationCapability {
    /// No server-side continuation.
    Unsupported,
    /// Real server-side continuation with token and original request digest.
    Supported,
}

/// Declared retry safety; actual sends still pass exposure, tool-state and
/// barrier checks.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RetrySafety {
    /// Never retry automatically.
    Never,
    /// Retry only before any body exposure.
    BeforeExposureOnly,
    /// Same logical request is idempotent; still not exempt from red lines.
    SameRequestIdempotent,
}

/// Capabilities of one model binding.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelCapabilities {
    /// Context window in tokens.
    pub context_window: u64,
    /// Optional input token bound.
    pub max_input_tokens: Option<u64>,
    /// Optional output token bound.
    pub max_output_tokens: Option<u64>,
    /// Server-side continuation capability.
    pub continuation: ContinuationCapability,
    /// Declared retry safety.
    pub retry_safety: RetrySafety,
}

/// Server-side continuation token bound to the original logical request and
/// its digest (ports.md 4.3).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContinuationToken {
    /// Opaque server-side token.
    pub token: String,
    /// Original logical model request identity.
    pub model_request_id: String,
    /// Digest of the original request.
    pub request_digest: Digest,
}

/// Immutable preparation input freezing context, barrier receipt and binding.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PrepareModelCall {
    /// Schema version of this request.
    pub schema_version: u32,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Physical attempt identity of this dispatch.
    pub attempt_id: AttemptId,
    /// Logical model request identity.
    pub model_request_id: String,
    /// Fixed model binding.
    pub binding: ModelBinding,
    /// Digest of the model binding.
    pub binding_digest: Digest,
    /// Assembled committed context.
    pub context: AssembledContext,
    /// Frozen pre-send barrier receipt.
    pub barrier: BarrierReceipt,
    /// Optional server-side continuation.
    pub continuation: Option<ContinuationToken>,
}

/// Frozen descriptor of one prepared model call.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelCallDescriptor {
    /// Logical model request identity.
    pub model_request_id: String,
    /// Physical attempt identity.
    pub attempt_id: AttemptId,
    /// Digest of the final encoded request.
    pub request_digest: Digest,
    /// Digest of the model binding.
    pub binding_digest: Digest,
    /// Optional continuation.
    pub continuation: Option<ContinuationToken>,
}

/// Controlled read-only view of the final encoded request; authentication
/// material is separated at assembly time, never redacted after capture.
/// Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EncodedRequestView {
    /// Media type of the encoded body.
    pub content_type: String,
    /// Final semantic body without credentials.
    pub body: serde_json::Value,
}

/// Whether request body sampling is allowed (contract_freeze.md 3.10).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AuditBodySampling {
    /// No body samples are written.
    Disabled,
    /// The sampler may select bodies under the registered policy.
    Enabled,
}

/// Audit policy fixed for one model call. Candidate minimal shape.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AuditPolicy {
    /// Body sampling decision.
    pub body_sampling: AuditBodySampling,
}

/// Synchronous before_send observation input; the digest must be identical
/// before and after observation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BeforeSendRequest {
    /// Frozen call descriptor.
    pub descriptor: ModelCallDescriptor,
    /// Controlled view of the final encoded request.
    pub encoded_request: EncodedRequestView,
    /// Digest of the final encoded request.
    pub request_digest: Digest,
    /// Audit policy of this call.
    pub audit: AuditPolicy,
}

// ToolCallIntent moved to core-contracts so the durable reply fact can persist
// full intents; the original merged path is preserved by this re-export.
pub use crate::agent_kernel::ToolCallIntent;

/// Reply finish category. Candidate shape pending freeze.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ModelFinish {
    /// Natural stop.
    Stop,
    /// Stopped to request tool calls.
    ToolCalls,
    /// Output length bound reached.
    Length,
    /// Cancelled by the caller.
    Cancelled,
    /// Provider error.
    Error,
}

/// Complete model reply; committed by the kernel, never replaced by delta
/// concatenation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ModelReply {
    /// Logical model request identity.
    pub model_request_id: String,
    /// Physical attempt identity.
    pub attempt_id: AttemptId,
    /// Complete reply content.
    pub content: Vec<ModelBlock>,
    /// All tool call intents of the reply.
    pub tool_calls: Vec<ToolCallIntent>,
    /// Trusted usage snapshot.
    pub usage: UsageSnapshot,
    /// Finish category.
    pub finish: ModelFinish,
    /// Optional server-side continuation.
    pub continuation: Option<ContinuationToken>,
}

/// One streamed item; online deltas never advance a durable cursor.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ModelChunk {
    /// Online-only preview delta.
    Delta(EphemeralDelta),
    /// One completed content block.
    BlockCompleted(ModelBlock),
    /// The complete reply terminating the stream.
    Finish(ModelReply),
}

/// Synchronous acceptance of a before_send observation. Candidate shape;
/// acceptance always covers identity, digest and dispatch form.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ObservationAccepted {
    /// Observed logical model request identity.
    pub model_request_id: String,
    /// Observed physical attempt identity.
    pub attempt_id: AttemptId,
    /// Digest accepted as the final request digest.
    pub request_digest: Digest,
}
