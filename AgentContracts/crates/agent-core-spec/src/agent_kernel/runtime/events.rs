//! ContextAssembler, internal EventSink and request-audit DTOs
//! (ports.md 4.7/5.5, contract_freeze.md 5.3/5.5). EventSink is an internal
//! host port, one of the four required execution ports. Shapes not fixed by the
//! design are candidates pending contract freeze.

use super::DeltaKind;
use crate::TurnId;
use crate::agent_kernel::{
    AttemptId, CallId, CommitSeq, Digest, FactId, ModelBlock, Revision, RunBinding, RunId,
    SegmentId, Timestamp, ToolOutcome,
};
use serde::{Deserialize, Serialize};

/// One projected context message. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ContextMessage {
    /// Message role.
    pub role: String,
    /// Projected content blocks.
    pub content: Vec<ModelBlock>,
}

/// Assembly input over committed history and the fixed binding. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AssembleRequest {
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Immutable binding of the Run.
    pub binding: RunBinding,
    /// Turn revision the history is read from.
    pub source_revision: Revision,
    /// Current logical input.
    pub input: String,
}

/// Assembled context preserving every durable call outcome, including
/// Denied, Cancelled and OutcomeUnknown; unknown results are never deleted.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AssembledContext {
    /// Source Turn revision of the committed history.
    pub source_revision: Revision,
    /// Referenced fact identities.
    pub referenced_facts: Vec<FactId>,
    /// Projected messages.
    pub messages: Vec<ContextMessage>,
    /// Digest of the fixed tool catalog.
    pub tool_catalog_digest: Digest,
    /// Durable outcome of every initiated call.
    pub call_outcomes: Vec<(CallId, ToolOutcome)>,
}

/// Public projection of an online delta. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PublicDeltaProjection {
    /// Whitelisted delta content.
    pub content: serde_json::Value,
}

/// Online-only delta; never occupies a durable cursor or advances a revision,
/// and never reclassifies registered public persistent deltas.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EphemeralDelta {
    /// Causal Run.
    pub run_id: RunId,
    /// Physical attempt.
    pub attempt_id: AttemptId,
    /// Preview segment.
    pub segment_id: SegmentId,
    /// Ordering inside the segment.
    pub segment_seq: u64,
    /// Delta kind.
    pub kind: DeltaKind,
    /// Public delta projection.
    pub payload: PublicDeltaProjection,
}

/// Versioned public projection of one source fact (contract_freeze.md 5.3);
/// the whole structure participates in the agent_kernel.public_event.v1 digest.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PublicFactProjection {
    /// Schema version of the projection.
    pub schema_version: u32,
    /// Fixed projection version of the Run.
    pub projection_version: String,
    /// Registered public event type.
    pub event_type: String,
    /// Stable public object key.
    pub object_key: String,
    /// Public object revision, never a journal cursor.
    pub object_revision: Option<u64>,
    /// Source Turn.
    pub source_turn_id: TurnId,
    /// Source Run.
    pub source_run_id: RunId,
    /// Source fact identity.
    pub source_fact_id: FactId,
    /// Source Turn commit sequence.
    pub source_commit_seq: CommitSeq,
    /// Payload matching the public schema of event_type.
    pub wire_payload: serde_json::Value,
}

/// Durable event published after the source fact committed; publish_key is
/// deterministically agent_kernel:{turn_id}:{fact_id}.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DurableEvent {
    /// Source fact identity.
    pub fact_id: FactId,
    /// Deterministic publish key.
    pub publish_key: String,
    /// Source Turn commit sequence.
    pub commit_seq: CommitSeq,
    /// Source Run.
    pub run_id: RunId,
    /// Source Turn.
    pub turn_id: TurnId,
    /// Schema version of the event.
    pub schema_version: u32,
    /// Public projection payload.
    pub payload: PublicFactProjection,
    /// Digest of the public projection.
    pub payload_digest: Digest,
}

/// Publication receipt; Ok requires an actual journal save confirmation.
/// On a successful durable publish the three journal fields must all be set.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct EventPublishReceipt {
    /// Deterministic publish key.
    pub publish_key: String,
    /// Public projection digest.
    pub payload_digest: Digest,
    /// Journal identity assigned after save.
    pub journal_identity: Option<String>,
    /// Journal fact identity assigned after save.
    pub journal_fact_id: Option<String>,
    /// View cursor assigned after save.
    pub cursor: Option<String>,
}

/// Physical dispatch form of one model send. Candidate shape.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ModelDispatchKind {
    /// Streaming dispatch.
    Stream,
    /// Complete dispatch.
    Complete,
}

/// Body sampling decision recorded per attempt (contract_freeze.md 3.10).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AuditSamplingDecision {
    /// Sampling disabled for this call.
    Disabled,
    /// A body sample was taken.
    Sampled,
    /// Sampling enabled but this call was not selected.
    NotSampled,
    /// Sampling suppressed by policy.
    SuppressedByPolicy,
}

/// Redacted body sample restricted to whitelisted fields; never credentials,
/// URIs, query tokens, local paths or arbitrary headers. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RedactedRequestSample {
    /// Whitelisted redacted body.
    pub body: serde_json::Value,
}

/// Third-ledger request audit record; never enters the public business event
/// stream. The minimal record is accepted even when body sampling is disabled.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RequestAuditRecord {
    /// Schema version of the audit record.
    pub schema_version: u32,
    /// Audit identity of this physical send.
    pub audit_id: String,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Physical attempt identity.
    pub attempt_id: AttemptId,
    /// Logical model request identity.
    pub model_request_id: String,
    /// Digest of the final request.
    pub request_digest: Digest,
    /// Digest of the model binding.
    pub binding_digest: Digest,
    /// Physical dispatch form.
    pub dispatch_kind: ModelDispatchKind,
    /// Occurrence time.
    pub occurred_at: Timestamp,
    /// Sampling decision.
    pub sampling: AuditSamplingDecision,
    /// Redaction policy version.
    pub redaction_version: String,
    /// Registered retention class.
    pub retention_class: String,
    /// Optional redacted body sample.
    pub body_sample: Option<RedactedRequestSample>,
}
