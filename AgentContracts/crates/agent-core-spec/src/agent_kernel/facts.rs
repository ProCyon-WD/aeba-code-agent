//! Durable fact catalog, commit envelopes and recovery/publication diagnostics
//! of the candidate AgentKernel contracts.
//!
//! Field names follow ports.md 5.4/5.5 and commit_and_recovery.md 3.7/5.1/5.2.
//! Shapes not fixed by the design are marked as candidates pending freeze.
//! The catalog lives in core-contracts because every payload type is shared
//! cross-plugin vocabulary; RunTerminal is re-exported by
//! agent-runtime-contracts to preserve its merged !89 path.

use super::{
    CommitSeq, ExecutionGrant, ExecutionPermit, FencingToken, OutcomeResolved, Revision, Timestamp,
    ToolOutcome,
};
use crate::agent_kernel::{
    AttemptId, CallId, Digest, FactId, GrantId, OperationId, PermitId, RunBinding, RunId,
};
use crate::{ApprovalId, TurnId};
use serde::{Deserialize, Serialize};

/// The single terminal category of a Run. Moved from agent-runtime-contracts
/// so the durable fact catalog can reference it without a dependency cycle;
/// the original path remains available through a re-export.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RunTerminal {
    /// Completed normally.
    Completed,
    /// Failed.
    Failed,
    /// Cancelled; never rewrites crossed-gate OutcomeUnknown facts.
    Cancelled,
    /// Terminated by a budget bound.
    BudgetExceeded,
}

/// Stable discriminants of the durable fact catalog. Candidate enumeration of
/// the fact kinds named across ports.md, commit_and_recovery.md and
/// contract_freeze.md 3.7.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FactKind {
    /// A Run was durably admitted.
    RunAdmitted,
    /// A Run was taken over with a reissued fence.
    RunResumed,
    /// A complete model reply with all call intents was committed.
    ModelResponseCommitted,
    /// A prepared call with final arguments was committed.
    CallPrepared,
    /// An approval request was persisted.
    ApprovalPending,
    /// An approval reached a terminal resolution.
    ApprovalResolved,
    /// The Run entered WaitingExternal for an approval.
    WaitingExternal,
    /// A committed preparation cannot currently be reconstructed before the gate.
    PreparationDeferred,
    /// An execution gate minted a permit.
    ExecutionPermitted,
    /// A grant was consumed by a gate.
    GrantConsumed,
    /// The single base tool outcome was committed.
    ToolOutcomeCommitted,
    /// An OutcomeUnknown was reconciled by append-only resolution.
    OutcomeResolved,
    /// A cancellation intent was accepted.
    CancelRequested,
    /// A Run was superseded by a new execution attempt.
    RunSuperseded,
    /// The unique Run terminal fact.
    RunTerminal,
}

/// One tool call intent of a model reply. Moved from agent-runtime-contracts
/// so the durable reply fact can persist full intents; the original path is
/// preserved by a re-export.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolCallIntent {
    /// Call identity bound after validation.
    pub call_id: CallId,
    /// Requested tool name.
    pub tool_name: String,
    /// Raw model-proposed arguments before preparation.
    pub arguments: serde_json::Value,
}

/// Normalized model content block. Candidate shape pending freeze.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelBlock {
    /// Assistant text.
    Text(String),
    /// Reasoning text.
    Reasoning(String),
}

/// Trusted token usage of one reply or cumulative Run usage. Candidate shape.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct UsageSnapshot {
    /// Input tokens of the reply.
    pub input_tokens: u64,
    /// Output tokens of the reply.
    pub output_tokens: u64,
    /// Cumulative total tokens.
    pub total_tokens: u64,
}

/// Persisted approval reference bound to one call and its final digests.
/// Candidate shape; PolicyService assigns approval_id.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ApprovalRef {
    /// Approval identity assigned by PolicyService.
    pub approval_id: ApprovalId,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Call awaiting approval.
    pub call_id: CallId,
    /// Digest of the final arguments under approval.
    pub args_digest: Digest,
    /// Digest of the fixed tool binding.
    pub tool_binding_digest: Digest,
    /// Request time.
    pub requested_at: Timestamp,
}

/// Approval resolution states returned by PolicyService.resolve.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalResolution {
    /// Still awaiting an answer; never executable.
    Pending,
    /// Approved with a one-shot grant mirrored into RunStore. The grant is
    /// boxed to keep the enum small; the wire form is unchanged.
    Approved(Box<ExecutionGrant>),
    /// Denied by the user or policy.
    Denied,
    /// Expired before resolution.
    Expired,
    /// Cancelled by the requester.
    Cancelled,
    /// Revoked after approval.
    Revoked,
}

/// The durable fact payload catalog. Process states such as Prepared or
/// Approved are not facts; OutcomeResolved appends to, never replaces, the
/// original OutcomeUnknown fact.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DurableFact {
    /// A Run was admitted with its immutable binding. Candidate payload.
    RunAdmitted {
        /// The immutable RunBinding fixed at admission.
        binding: RunBinding,
        /// The durable user input fixed at admission; recovery reads it back.
        input: String,
    },
    /// A Run was taken over; the fence was reissued. Candidate payload.
    RunResumed {
        /// Newly issued fencing token.
        fencing_token: FencingToken,
        /// Turn revision the takeover was planned from.
        source_revision: Revision,
    },
    /// A complete model reply and all its call intents were committed in one
    /// batch. Candidate payload following loop_and_state.md ModelReplyRecord.
    ModelResponseCommitted {
        /// Logical model request identity.
        model_request_id: String,
        /// Physical attempt that produced the reply.
        attempt_id: AttemptId,
        /// Complete reply content.
        content: Vec<ModelBlock>,
        /// All call intents of the reply, committed in the same batch.
        calls: Vec<CallId>,
        /// Full tool call intents (identity, name, arguments) persisted with
        /// the reply so a takeover can re-validate and re-gate from facts.
        tool_calls: Vec<ToolCallIntent>,
        /// Trusted usage of the reply.
        usage: UsageSnapshot,
    },
    /// A prepared call froze its final arguments. Candidate payload.
    CallPrepared {
        /// Prepared tool call.
        call_id: CallId,
        /// Fixed tool name.
        tool_name: String,
        /// Final arguments after preparation.
        final_args: serde_json::Value,
        /// Digest of the final arguments.
        args_digest: Digest,
        /// Digest of the fixed tool binding.
        tool_binding_digest: Digest,
    },
    /// An approval request was persisted. Candidate payload.
    ApprovalPending {
        /// The persisted approval reference.
        approval: ApprovalRef,
    },
    /// An approval reached a terminal resolution. Candidate payload.
    ApprovalResolved {
        /// Resolved approval identity.
        approval_id: ApprovalId,
        /// Terminal resolution; Approved carries the mirrored grant.
        resolution: ApprovalResolution,
    },
    /// The Run entered WaitingExternal for one approval. Candidate payload.
    WaitingExternal {
        /// The approval being waited on.
        approval_id: ApprovalId,
    },
    /// Durable pre-gate recovery wait; never implies an executed or unknown effect.
    PreparationDeferred {
        /// Call whose committed preparation must be restored.
        call_id: CallId,
        /// Restricted machine-readable reason, without arguments or host paths.
        reason: crate::agent_kernel::KernelErrorCode,
    },
    /// An execution gate minted a permit (commit_and_recovery.md 3.2).
    ExecutionPermitted {
        /// The minted permit.
        permit: ExecutionPermit,
    },
    /// A grant was consumed by a gate (commit_and_recovery.md 3.2).
    GrantConsumed {
        /// Consumed grant.
        grant_id: GrantId,
        /// Permit minted by the same gate batch.
        permit_id: PermitId,
    },
    /// The single base tool outcome was committed. Candidate payload carrying
    /// the semantic fields of ToolOutcomeFact; envelope fields live outside.
    ToolOutcomeCommitted {
        /// Result-bearing tool call.
        call_id: CallId,
        /// Permit when the gate was crossed.
        permit_id: Option<PermitId>,
        /// The durable outcome.
        outcome: ToolOutcome,
        /// Digest in the agent_kernel.tool_outcome.v1 domain.
        result_digest: Digest,
    },
    /// Append-only reconciliation of an OutcomeUnknown fact.
    OutcomeResolved(OutcomeResolved),
    /// A cancellation intent was accepted. Candidate payload.
    CancelRequested {
        /// Idempotent control operation identity.
        operation_id: OperationId,
        /// Cancellation reason category.
        reason: String,
    },
    /// A Run was superseded by a new execution attempt. Candidate payload.
    RunSuperseded {
        /// The successor Run of the same logical Turn.
        successor_run_id: RunId,
    },
    /// The unique terminal fact of a Run. Candidate payload.
    RunTerminal {
        /// Terminal category.
        terminal: RunTerminal,
    },
}

impl DurableFact {
    /// The stable kind discriminant of this payload.
    pub fn kind(&self) -> FactKind {
        match self {
            Self::RunAdmitted { .. } => FactKind::RunAdmitted,
            Self::RunResumed { .. } => FactKind::RunResumed,
            Self::ModelResponseCommitted { .. } => FactKind::ModelResponseCommitted,
            Self::CallPrepared { .. } => FactKind::CallPrepared,
            Self::ApprovalPending { .. } => FactKind::ApprovalPending,
            Self::ApprovalResolved { .. } => FactKind::ApprovalResolved,
            Self::WaitingExternal { .. } => FactKind::WaitingExternal,
            Self::PreparationDeferred { .. } => FactKind::PreparationDeferred,
            Self::ExecutionPermitted { .. } => FactKind::ExecutionPermitted,
            Self::GrantConsumed { .. } => FactKind::GrantConsumed,
            Self::ToolOutcomeCommitted { .. } => FactKind::ToolOutcomeCommitted,
            Self::OutcomeResolved(_) => FactKind::OutcomeResolved,
            Self::CancelRequested { .. } => FactKind::CancelRequested,
            Self::RunSuperseded { .. } => FactKind::RunSuperseded,
            Self::RunTerminal { .. } => FactKind::RunTerminal,
        }
    }
}

/// Typed fact payload; an alias of the catalog so NewFact stays design-exact.
pub type FactPayload = DurableFact;

/// One committed durable fact with its Turn-scoped identity and sequence.
/// Candidate typed form of the FactRecord logical record
/// (storage_and_policy.md 5.1).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FactEnvelope {
    /// Schema version of this durable record.
    pub schema_version: u32,
    /// Fact identity unique within the Turn.
    pub fact_id: FactId,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Associated tool call when the fact is call-scoped.
    pub call_id: Option<CallId>,
    /// Turn commit sequence assigned by RunStore at commit.
    pub commit_seq: CommitSeq,
    /// Idempotent operation that committed the fact.
    pub operation_id: OperationId,
    /// Occurrence time.
    pub occurred_at: Timestamp,
    /// Digest of the payload in its internal fact domain.
    pub payload_digest: Digest,
    /// The durable payload.
    pub fact: DurableFact,
}

/// One kernel-constructed fact submitted inside a CommitFacts batch.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct NewFact {
    /// Fact identity generated before commit; RunStore checks Turn uniqueness.
    pub fact_id: FactId,
    /// Stable kind discriminant.
    pub kind: FactKind,
    /// Typed payload.
    pub payload: FactPayload,
    /// Digest of the payload.
    pub payload_digest: Digest,
    /// Occurrence time.
    pub occurred_at: Timestamp,
}

/// Atomic multi-fact commit request in the Turn write domain.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CommitFacts {
    /// Schema version of this write request.
    pub schema_version: u32,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Expected Turn revision for a new operation.
    pub expected_revision: Revision,
    /// Current fence.
    pub fencing_token: FencingToken,
    /// Digest of the immutable RunBinding.
    pub binding_digest: Digest,
    /// Idempotent operation identity.
    pub operation_id: OperationId,
    /// Semantic request digest excluding the fence.
    pub request_digest: Digest,
    /// The whole batch; committed atomically or not at all.
    pub facts: Vec<NewFact>,
}

/// Receipt of one committed fact batch; revision advances exactly once.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CommitReceipt {
    /// Idempotent operation identity.
    pub operation_id: OperationId,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Turn revision after the batch.
    pub committed_revision: Revision,
    /// First Turn commit sequence of the batch.
    pub first_commit_seq: CommitSeq,
    /// Last Turn commit sequence of the batch.
    pub last_commit_seq: CommitSeq,
    /// Committed fact identities in batch order.
    pub fact_ids: Vec<FactId>,
}

/// Stable reasons a publication gap is registered.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PublicationGapReason {
    /// Retry fell outside the current dedup window.
    DedupWindowExpired,
    /// Same publish key with a different payload digest.
    SameKeyDifferentPayload,
    /// Journal identity changed.
    JournalIdentityChanged,
    /// Publication was rejected.
    PublicationRejected,
}

/// Internal publication diagnostic; never a public business fact and never a
/// rewrite of the source fact.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PublicationGap {
    /// Deterministic publish key of the affected projection.
    pub publish_key: String,
    /// Source fact that could not be published.
    pub source_fact_id: FactId,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Turn commit sequence of the source fact.
    pub commit_seq: CommitSeq,
    /// Public projection digest.
    pub payload_digest: Digest,
    /// Gap reason.
    pub reason: PublicationGapReason,
    /// Detection time.
    pub detected_at: Timestamp,
}

/// Recovery actions classified from the last durable state
/// (commit_and_recovery.md 3.6/5.2).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecoveryDecision {
    /// Keep WaitingExternal and resolve the same approval.
    WaitForApproval {
        /// Approval to resolve.
        approval_id: ApprovalId,
    },
    /// Re-validate subject, binding, arguments and grant before re-gating.
    RetryGateAfterValidation {
        /// Call to re-validate.
        call_id: CallId,
    },
    /// Query the trustworthy receipt of a crossed gate.
    QueryReceipt {
        /// Crossed-gate call.
        call_id: CallId,
        /// Permit to query by.
        permit_id: PermitId,
    },
    /// Replay the original commit under the same operation identity.
    ReplayCommit {
        /// Original operation identity.
        operation_id: OperationId,
    },
    /// Persist OutcomeUnknown for a crossed gate without a receipt.
    PersistOutcomeUnknown {
        /// Call with an unprovable outcome.
        call_id: CallId,
    },
    /// Append OutcomeResolved referencing the original unknown fact.
    AppendOutcomeResolved {
        /// Original OutcomeUnknown fact.
        source_fact_id: FactId,
    },
    /// The host explicitly starts a new Run.
    StartExplicitNewRun,
    /// Return the existing terminal state without re-execution.
    ReturnExistingTerminal,
    /// The client rebuilds its view after a gap or reset.
    RebuildClientView,
}
