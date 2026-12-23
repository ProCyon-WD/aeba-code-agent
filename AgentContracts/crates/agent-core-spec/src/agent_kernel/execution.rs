//! Shared execution vocabulary of the candidate AgentKernel contracts:
//! Turn-scoped counters, one-shot grants and permits, durable tool outcomes,
//! the atomic execution gate and the pre-send barrier.
//!
//! Field names and semantics follow ports.md 5.1/5.3/5.4 and
//! commit_and_recovery.md 5.1. Types whose exact shape is not given by the
//! design are marked as candidates pending contract freeze.

use crate::TurnId;
use crate::agent_kernel::{CallId, Digest, FactId, GrantId, OperationId, PermitId, RunId};
use serde::{Deserialize, Serialize};

/// Turn-scoped write revision; strictly increasing inside one Turn.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Revision(pub u64);

/// Turn-scoped commit sequence; one per appended durable fact, strictly increasing.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CommitSeq(pub u64);

/// Persistent fencing token bound to the current Run; reissued monotonically on takeover.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FencingToken(pub u64);

/// Absolute cross-host timestamp. Candidate convention: RFC 3339 UTC with
/// millisecond precision, matching the existing event envelope; pending freeze.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Timestamp(pub String);

/// Grant execution kinds. Only `Once` may open an execution gate; `Always`
/// is a candidate persistent-rule kind that never opens a gate by itself.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrantKind {
    /// One-shot execution grant; the only kind eligible for the commit gate.
    Once,
    /// Candidate: a persistent rule, not a one-shot execution permit.
    Always,
}

/// Independent grant lifecycle state; never shared with Run or ToolCall state.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GrantState {
    /// Granted but not yet consumed by an execution gate.
    Active,
    /// One execution gate has already been opened; irreversible.
    Consumed,
    /// Revoked before consumption; consumed history is never rewritten.
    Revoked,
    /// Expired before consumption.
    Expired,
    /// Superseded by a newer decision for the same call.
    Superseded,
}

/// One-shot execution grant issued by PolicyService and mirrored into RunStore.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExecutionGrant {
    /// Schema version of this durable record.
    pub schema_version: u32,
    /// Grant identity assigned by PolicyService.
    pub grant_id: GrantId,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Bound tool call.
    pub call_id: CallId,
    /// Digest of the bound subject.
    pub subject_digest: Digest,
    /// Digest of the final approved arguments.
    pub args_digest: Digest,
    /// Digest of the fixed tool binding.
    pub tool_binding_digest: Digest,
    /// Policy generation the decision was made under.
    pub policy_generation: u64,
    /// Digest of the permission boundary.
    pub permission_boundary_digest: Digest,
    /// Grant kind; only `Once` is gate-eligible.
    pub kind: GrantKind,
    /// Issue time.
    pub issued_at: Timestamp,
    /// Optional expiry checked by the gate transaction.
    pub expires_at: Option<Timestamp>,
}

/// Durable execution eligibility minted only inside the atomic commit gate.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExecutionPermit {
    /// Schema version of this durable record.
    pub schema_version: u32,
    /// Permit identity assigned by RunStore inside the gate transaction.
    pub permit_id: PermitId,
    /// Consumed grant.
    pub grant_id: GrantId,
    /// Digest of the bound subject.
    pub subject_digest: Digest,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Bound tool call.
    pub call_id: CallId,
    /// Fence current when the gate committed.
    pub fencing_token: FencingToken,
    /// Turn revision after the gate batch.
    pub gate_revision: Revision,
    /// Turn commit sequence of the ExecutionPermitted fact.
    pub gate_commit_seq: CommitSeq,
    /// Digest of the final arguments.
    pub args_digest: Digest,
    /// Digest of the fixed tool binding.
    pub tool_binding_digest: Digest,
    /// Digest of the permission boundary.
    pub permission_boundary_digest: Digest,
    /// Idempotent gate operation identity.
    pub gate_operation_id: OperationId,
}

/// Stable denial reasons shared by policy decisions and Denied outcomes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DenialReason {
    /// Explicitly rejected by policy or the user.
    Rejected,
    /// Grant revoked before execution.
    GrantRevoked,
    /// Approval expired before resolution.
    ApprovalExpired,
    /// One-shot grant expired before the gate.
    GrantExpired,
}

/// Policy-side denial fact carried by `PolicyDecision::Deny`. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DenialFact {
    /// Stable denial category.
    pub reason: DenialReason,
    /// Controlled diagnostic message without credentials or payloads.
    pub message: String,
}

/// Normalized successful tool result content or reference. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolResultData {
    /// Normalized result content; the result digest covers this payload.
    pub content: serde_json::Value,
}

/// Failed tool execution evidence. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolFailureData {
    /// Stable failure category.
    pub error_kind: String,
    /// Controlled diagnostic message.
    pub message: String,
}

/// Denial evidence persisted as a Denied outcome. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DenialData {
    /// Stable denial category.
    pub reason: DenialReason,
    /// Controlled diagnostic message.
    pub message: String,
}

/// Cancellation evidence; only trustworthy pre-gate or proven-not-executed
/// cancellations may be persisted as Cancelled. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CancellationData {
    /// Cancellation reason category.
    pub reason: String,
}

/// Evidence that a gate was crossed but no trustworthy receipt is available.
/// Candidate shape; run/turn/call/permit association lives in the fact record.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct UnknownOutcomeData {
    /// Unknown reason category.
    pub reason: String,
    /// First discovery time.
    pub discovered_at: Timestamp,
    /// Whether a receipt query capability was declared for this call.
    pub receipt_queryable: bool,
}

/// The five durable tool outcomes. WaitingExternal, Prepared, Approved and
/// ExecutionPermitted are process states, never ToolOutcome variants.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolOutcome {
    /// Execution succeeded with trustworthy evidence.
    Succeeded(ToolResultData),
    /// Execution failed with trustworthy evidence.
    Failed(ToolFailureData),
    /// Denied before execution; never an external execution failure.
    Denied(DenialData),
    /// Cancelled before the gate or with proven-not-executed evidence.
    Cancelled(CancellationData),
    /// Gate crossed but the outcome cannot be proven; awaits reconciliation.
    OutcomeUnknown(UnknownOutcomeData),
}

/// Evidence-backed resolution of an OutcomeUnknown fact. Candidate: only
/// Succeeded/Failed/Cancelled carry provable post-gate conclusions.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolvedToolOutcome {
    /// Proven success.
    Succeeded(ToolResultData),
    /// Proven failure.
    Failed(ToolFailureData),
    /// Proven safe cancellation.
    Cancelled(CancellationData),
}

/// Append-only reconciliation fact referencing the original OutcomeUnknown;
/// never a second base ToolOutcome and never a rewrite of the source fact.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OutcomeResolved {
    /// Schema version of this durable record.
    pub schema_version: u32,
    /// The original OutcomeUnknown fact.
    pub source_fact_id: FactId,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Reconciled tool call.
    pub call_id: CallId,
    /// Permit of the crossed gate.
    pub permit_id: PermitId,
    /// Evidence-backed resolved outcome.
    pub resolved_outcome: ResolvedToolOutcome,
    /// Trustworthy receipt identity.
    pub receipt_id: String,
    /// Digest of the receipt.
    pub receipt_digest: Digest,
    /// Idempotent resolution operation identity.
    pub resolution_operation_id: OperationId,
}

/// Durable record of one successfully opened execution gate.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExecutionGateRecord {
    /// Schema version of this durable record.
    pub schema_version: u32,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Gated tool call.
    pub call_id: CallId,
    /// Consumed grant.
    pub grant_id: GrantId,
    /// Minted permit.
    pub permit: ExecutionPermit,
    /// Idempotent gate operation identity.
    pub operation_id: OperationId,
    /// Digest of the gate request.
    pub request_digest: Digest,
    /// Turn revision after the gate batch.
    pub revision: Revision,
    /// Turn commit sequence of the gate record.
    pub commit_seq: CommitSeq,
}

/// The single durable base result record of one tool call.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolOutcomeFact {
    /// Unique fact identity within the Turn.
    pub fact_id: FactId,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Result-bearing tool call.
    pub call_id: CallId,
    /// Permit when the gate was crossed.
    pub permit_id: Option<PermitId>,
    /// The durable outcome.
    pub outcome: ToolOutcome,
    /// Idempotent commit operation identity.
    pub operation_id: OperationId,
    /// Digest in the agent_kernel.tool_outcome.v1 domain.
    pub result_digest: Digest,
    /// Turn commit sequence assigned at commit.
    pub commit_seq: CommitSeq,
}

/// One locally returned result presented to the pre-send barrier; the store
/// compares result_digest and evidence item by item, not merely by call_id.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LocalOutcomeEvidence {
    /// Result-bearing tool call.
    pub call_id: CallId,
    /// Digest of the locally returned result.
    pub result_digest: Digest,
    /// Permit evidence when available.
    pub permit_id: Option<PermitId>,
    /// Receipt digest evidence when available.
    pub receipt_digest: Option<Digest>,
}

/// Pre-send barrier request joining Loop-local evidence with durable state.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BarrierRequest {
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Current fence.
    pub fencing_token: FencingToken,
    /// Expected Turn revision.
    pub expected_revision: Revision,
    /// Digest of the immutable RunBinding.
    pub binding_digest: Digest,
    /// Latest committed reply; None for the first model step of a new Run.
    pub reply_fact_id: Option<FactId>,
    /// Locally returned results with digests and execution evidence.
    pub locally_returned: Vec<LocalOutcomeEvidence>,
}

/// Barrier success receipt frozen by ModelPort.prepare; invalidated when the
/// revision or binding changes before the actual send.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BarrierReceipt {
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// The checked reply fact, if any.
    pub reply_fact_id: Option<FactId>,
    /// Turn revision read by the consistent barrier snapshot.
    pub revision: Revision,
    /// Digest of the immutable RunBinding.
    pub binding_digest: Digest,
    /// Durable outcome commit sequence per call.
    pub outcome_commit_seqs: Vec<(CallId, CommitSeq)>,
    /// Durable result digest per call.
    pub outcome_digests: Vec<(CallId, Digest)>,
}

/// Barrier failure categories; never a successful receipt.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BarrierFailure {
    /// Missing, uncommitted or digest-mismatched results.
    Unsatisfied {
        /// Calls whose results are missing or uncommitted.
        missing_or_uncommitted: Vec<CallId>,
    },
    /// Unresolved OutcomeUnknown facts require explicit reconciliation.
    NeedsReconciliation {
        /// Calls with unresolved unknown outcomes.
        unknown: Vec<CallId>,
    },
    /// Expected revision does not match.
    RevisionConflict,
    /// Fencing token is stale.
    StaleRun,
    /// Binding drift.
    BindingChanged,
    /// Subject drift.
    SubjectChanged,
    /// Budget exhausted; never a barrier success.
    BudgetExceeded,
}

/// Atomic execution gate request; the only permit consumption point.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OpenExecutionGate {
    /// Schema version of this write request.
    pub schema_version: u32,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Call to gate.
    pub call_id: CallId,
    /// Digest of the bound subject.
    pub subject_digest: Digest,
    /// Grant to consume.
    pub grant_id: GrantId,
    /// Expected Turn revision for a new gate operation.
    pub expected_revision: Revision,
    /// Current fence.
    pub fencing_token: FencingToken,
    /// Digest of the immutable RunBinding.
    pub binding_digest: Digest,
    /// Digest of the final arguments.
    pub args_digest: Digest,
    /// Digest of the fixed tool binding.
    pub tool_binding_digest: Digest,
    /// Digest of the permission boundary.
    pub permission_boundary_digest: Digest,
    /// Idempotent gate operation identity.
    pub operation_id: OperationId,
    /// Digest of the semantic gate request, excluding the fence.
    pub request_digest: Digest,
}
