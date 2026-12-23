//! ToolPort DTOs: fixed catalog, side-effect-free preparation, permit-gated
//! execution and receipt queries (ports.md 4.4/5.3). Shapes not fixed by the
//! design are candidates pending contract freeze.

use crate::agent_kernel::{CallId, Digest, ExecutionPermit, PermitId, RunId, ToolOutcome};
use crate::{CancellationToken, TurnId};
use serde::{Deserialize, Serialize};

/// Preparation context fixed by the run and reconstructed only from committed facts.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct GateToolCall {
    /// Original model intent and fixed catalog.
    pub request: PrepareToolCall,
    /// Trusted immutable run authorization boundary.
    pub binding: crate::agent_kernel::RunBinding,
    /// Frozen preparation to reconstruct without executing a tool.
    pub restored: Option<PreparedToolCall>,
    /// Existing durable approval; reconnect to this request rather than asking again.
    pub approval: Option<crate::agent_kernel::ApprovalRef>,
    /// Previously committed resolution, if any.
    pub approval_resolution: Option<crate::agent_kernel::ApprovalResolution>,
}

/// Authorization result returned by the host's tool adapter without waiting for a human.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ToolGateDecision {
    /// The grant mirror has committed and the execution gate may validate it.
    Ready(crate::agent_kernel::ExecutionGrant),
    /// Explicit terminal refusal.
    Denied(crate::agent_kernel::DenialData),
    /// Durable pending interaction; no execution eligibility exists yet.
    WaitingExternal(crate::agent_kernel::ApprovalRef),
    /// Preparation was cancelled before any execution permit.
    Aborted(crate::agent_kernel::CancellationData),
}

/// Frozen preparation together with its host authorization result.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolPreparation {
    /// Canonical arguments, tool generation and execution capabilities.
    pub prepared: PreparedToolCall,
    /// Explicit ready, refused, waiting or aborted disposition.
    pub decision: ToolGateDecision,
    /// Resolution of the supplied approval, acknowledged durably by the host.
    pub approval_resolution: Option<crate::agent_kernel::ApprovalResolution>,
}

/// Catalog query for one Run's fixed tool catalog. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolCatalogQuery {
    /// Run whose fixed catalog is queried.
    pub run_id: RunId,
}

/// Declared concurrency mode; missing or unrecognized declarations are treated
/// as exclusive or rejected. Candidate shape.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ToolExecutionMode {
    /// Exclusive execution.
    Exclusive,
    /// Declared safe for concurrent execution.
    Concurrent,
}

/// Declared idempotency capability. Candidate minimal shape.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct IdempotencyCapability {
    /// Whether an idempotency key is required for execution.
    pub key_required: bool,
}

/// Declared receipt query capability. Candidate minimal shape.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReceiptCapability {
    /// Whether a trustworthy receipt can be queried after execution.
    pub queryable: bool,
}

/// One tool entry of the fixed catalog. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolDefinitionView {
    /// Fixed tool name.
    pub tool_name: String,
    /// Human-readable description.
    pub description: String,
    /// JSON schema of the tool input.
    pub input_schema: serde_json::Value,
    /// Declared concurrency mode.
    pub execution_mode: ToolExecutionMode,
    /// Declared idempotency capability.
    pub idempotency: Option<IdempotencyCapability>,
    /// Declared receipt query capability.
    pub receipt_query: Option<ReceiptCapability>,
}

/// Fixed catalog snapshot bound to one Run.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolCatalogSnapshot {
    /// Run whose catalog is frozen.
    pub run_id: RunId,
    /// Digest of the whole catalog.
    pub catalog_digest: Digest,
    /// Tool entries of the fixed catalog.
    pub tools: Vec<ToolDefinitionView>,
}

/// Side-effect-free preparation input. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PrepareToolCall {
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Call to prepare.
    pub call_id: CallId,
    /// Fixed tool name.
    pub tool_name: String,
    /// Raw model-proposed arguments.
    pub arguments: serde_json::Value,
    /// Digest of the fixed catalog.
    pub tool_catalog_digest: Digest,
}

/// Frozen preparation result: final arguments, digests and capabilities.
/// Any argument change requires re-prepare and re-decide.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PreparedToolCall {
    /// Owning execution attempt.
    pub run_id: RunId,
    /// Owning logical Turn.
    pub turn_id: TurnId,
    /// Prepared call identity.
    pub call_id: CallId,
    /// Fixed tool name.
    pub tool_name: String,
    /// Final arguments after preparation.
    pub final_args: serde_json::Value,
    /// Digest of the final arguments.
    pub args_digest: Digest,
    /// Digest of the fixed tool binding.
    pub tool_binding_digest: Digest,
    /// Declared concurrency mode.
    pub execution_mode: ToolExecutionMode,
    /// Declared idempotency capability.
    pub idempotency: Option<IdempotencyCapability>,
    /// Declared receipt query capability.
    pub receipt_query: Option<ReceiptCapability>,
}

/// The only real execution input, accepted at most once per permit_id.
/// The cancellation token never participates in serialization or digests
/// (contract_freeze.md 3.1/5.6), so this request is not a wire DTO.
#[derive(Clone, Debug)]
pub struct ExecuteToolCall {
    /// Frozen preparation result.
    pub prepared: PreparedToolCall,
    /// Valid permit minted by the commit gate.
    pub permit: ExecutionPermit,
    /// Optional idempotency key for the execution domain.
    pub idempotency_key: Option<String>,
    /// Cancellation propagated into the execution.
    pub cancellation: CancellationToken,
}

/// Trustworthy execution receipt.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolReceipt {
    /// Executed call.
    pub call_id: CallId,
    /// Permit the execution was accepted under.
    pub permit_id: PermitId,
    /// Receipt identity in the execution domain.
    pub receipt_id: String,
    /// Proven outcome.
    pub outcome: ToolOutcome,
    /// Digest of the receipt.
    pub receipt_digest: Digest,
}

/// Trusted execution report returned by commit_and_execute. Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolExecutionReport {
    /// The trustworthy receipt of the accepted execution.
    pub receipt: ToolReceipt,
}

/// Receipt query by permit/call/idempotency key (commit_and_recovery.md 3.6).
/// Candidate shape.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolReceiptQuery {
    /// Crossed-gate call.
    pub call_id: CallId,
    /// Permit to query by.
    pub permit_id: PermitId,
    /// Optional idempotency key used at execution.
    pub idempotency_key: Option<String>,
}

/// Receipt query result; Unknown never means not-executed.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ReceiptQueryResult {
    /// A trustworthy receipt proves the outcome.
    Confirmed(ToolReceipt),
    /// Trustworthy evidence proves the tool was not executed.
    NotExecuted(ToolReceipt),
    /// Execution is still in flight.
    Pending,
    /// No trustworthy evidence is available.
    Unknown,
}
