//! PolicyService and restricted grant-mirror DTOs (ports.md 4.6/5.3).
//! The AgentKernel v1 PolicyService is distinct from the existing
//! codeagent.policy contract; it decides on final arguments and mirrors
//! terminal decisions into the commit gate's readable grant mirror.

use crate::agent_kernel::{
    ApprovalRef, CallId, DenialFact, Digest, ExecutionGrant, OperationId, Revision, RunId,
    SubjectRef,
};
use crate::{ApprovalId, TurnId};
use serde::{Deserialize, Serialize};

/// Decision input consuming only final arguments and the fixed binding.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PolicyDecisionRequest {
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Call to decide.
    pub call_id: CallId,
    /// Current subject.
    pub subject: SubjectRef,
    /// Digest of the bound subject.
    pub subject_digest: Digest,
    /// Final prepared arguments.
    pub final_args: serde_json::Value,
    /// Digest of the final arguments.
    pub args_digest: Digest,
    /// Digest of the fixed tool binding.
    pub tool_binding_digest: Digest,
    /// Policy generation of the Run binding.
    pub policy_generation: u64,
    /// Digest of the permission boundary.
    pub permission_boundary_digest: Digest,
}

/// The three decision states; Allow is reported only after the grant mirror
/// has been durably confirmed.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PolicyDecision {
    /// Allowed with a one-shot grant bound to the final digests.
    Allow(ExecutionGrant),
    /// Denied with a stable denial fact.
    Deny(DenialFact),
    /// Approval required; the kernel commits WaitingExternal.
    NeedApproval(ApprovalRef),
}

/// Approval resolution input; replays never create a new ApprovalRef.
/// Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ResolveApproval {
    /// Approval to resolve.
    pub approval_id: ApprovalId,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Idempotent resolution operation identity.
    pub operation_id: OperationId,
}

/// Restricted mirror write granted by the storage provider to the policy
/// adapter; never a general RunStore write capability.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GrantMirrorWrite {
    /// The original decision request.
    pub decision_request: PolicyDecisionRequest,
    /// The decision to mirror.
    pub decision: PolicyDecision,
    /// Idempotent mirror operation identity.
    pub operation_id: OperationId,
    /// Semantic request digest.
    pub request_digest: Digest,
}

/// Mirror confirmation returned only after durable commit; the kernel
/// re-reads from turn_revision before opening the gate.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GrantMirrorReceipt {
    /// Idempotent mirror operation identity.
    pub operation_id: OperationId,
    /// Turn revision after the mirror commit.
    pub turn_revision: Revision,
    /// Digest of the mirrored decision state.
    pub mirror_digest: Digest,
}
