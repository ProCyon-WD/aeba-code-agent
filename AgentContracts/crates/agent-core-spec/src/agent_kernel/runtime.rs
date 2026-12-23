//! Candidate object-safe execution contracts for AgentKernel v1.

use crate::TurnId;
use crate::agent_kernel::{KernelError, OperationId, RunBinding, RunId};
use futures_util::{future::BoxFuture, stream::BoxStream};
use serde::{Deserialize, Serialize};

mod events;
mod model;
mod policy;
mod ports;
mod store;
mod tool;
pub use events::*;
pub use model::*;
pub use policy::*;
pub use ports::*;
pub use store::*;
pub use tool::*;

/// A stable handle returned after a Run has been durably admitted.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RunHandle {
    /// Version of this serialized contract.
    pub schema_version: u32,
    /// Owning logical turn identity.
    pub turn_id: TurnId,
    /// Owning execution attempt identity, when available.
    pub run_id: RunId,
    /// Committed revision at which the request was accepted.
    pub accepted_revision: u64,
}

/// Observable phase of a Run; it is not shared with ToolCall or Grant state.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RunState {
    /// The run has been durably accepted.
    Admitted,
    /// The driver is actively advancing execution.
    Running,
    /// The run is parked awaiting external approval.
    WaitingExternal,
    /// The run is settling an atomic fact transaction.
    Committing,
    /// The driver is reconstructing committed state.
    Recovering,
    /// Crossed execution requires trustworthy receipt reconciliation.
    Reconciling,
    /// Execution is explicitly suspended.
    Suspended,
    /// The run reached its unique terminal classification.
    Terminated(RunTerminal),
}

// RunTerminal moved to core-contracts so the shared durable fact catalog can
// reference it; the !89 path and wire form are preserved by this re-export.
pub use crate::agent_kernel::RunTerminal;

/// A consistent public view of a Run at one Turn revision.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RunSnapshot {
    /// Stable identity and admission receipt for this run.
    pub handle: RunHandle,
    /// Immutable execution bindings fixed at admission.
    pub binding: RunBinding,
    /// Current committed turn revision.
    pub revision: u64,
    /// Current execution classification derived from committed facts.
    pub state: RunState,
}

/// Start input containing an immutable binding and idempotent operation identity.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StartRunRequest {
    /// Version of this serialized contract.
    pub schema_version: u32,
    /// Caller-assigned idempotency identity.
    pub operation_id: OperationId,
    /// Owning logical turn identity.
    pub turn_id: TurnId,
    /// Logical input for the next undispatched model request.
    pub input: String,
    /// Immutable execution bindings fixed at admission.
    pub binding: RunBinding,
}

/// Resume input. A successful resume keeps run_id and issues a new fence in RunStore.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ResumeRunRequest {
    /// Version of this serialized contract.
    pub schema_version: u32,
    /// Caller-assigned idempotency identity.
    pub operation_id: OperationId,
    /// Owning execution attempt identity, when available.
    pub run_id: RunId,
    /// Required committed revision for optimistic concurrency.
    pub expected_revision: u64,
}

/// Bounded recovery scan input.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecoveryScanRequest {
    /// Exclusive continuation position for the bounded scan.
    pub after: Option<RunId>,
    /// Maximum number of results in this page.
    pub limit: u32,
}

/// One page of recovery candidates.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecoveryBatch {
    /// Run handles returned by the bounded scan.
    pub runs: Vec<RunHandle>,
    /// Exclusive continuation position for the next page, if any.
    pub next: Option<RunId>,
}

/// A cancellation request; acceptance does not mean that execution has stopped.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CancelRunRequest {
    /// Owning execution attempt identity, when available.
    pub run_id: RunId,
    /// Caller-assigned idempotency identity.
    pub operation_id: OperationId,
    /// Host-supplied control reason.
    pub reason: String,
}

/// Delivery intent for new input associated with an existing logical Turn.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SteerIntent {
    /// Request interruption at the next safe execution boundary.
    Interject,
    /// Queue input after the current iteration settles.
    AfterTurn,
    /// Supersede the current run with a newly fenced run.
    Redirect,
}

/// Steering input. Redirect or a logical retry must produce a new Run.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SteerRunRequest {
    /// Owning logical turn identity.
    pub turn_id: TurnId,
    /// Caller-assigned idempotency identity.
    pub operation_id: OperationId,
    /// Logical input for the next undispatched model request.
    pub input: String,
    /// Requested steering behavior.
    pub intent: SteerIntent,
}

/// Subscription filter for one Run or the current adapter scope.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RunSubscription {
    /// Owning execution attempt identity, when available.
    pub run_id: Option<RunId>,
}

/// Close one Run without deleting its durable facts.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CloseRunRequest {
    /// Owning execution attempt identity, when available.
    pub run_id: RunId,
    /// Caller-assigned idempotency identity.
    pub operation_id: OperationId,
}

/// Receipt for a control operation accepted by the runtime.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ControlAccepted {
    /// Caller-assigned idempotency identity.
    pub operation_id: OperationId,
    /// Committed revision at which the request was accepted.
    pub accepted_revision: u64,
}

/// The kind of an online-only delta. It never advances a durable cursor.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum DeltaKind {
    /// User-visible text preview.
    Text,
    /// Reasoning preview subject to host visibility policy.
    Reasoning,
    /// A speculative tool-call preview, never execution authority.
    ToolPreview,
    /// Retracts a previously exposed preview segment.
    Retract,
}

/// An online delta with its causal Run, physical attempt and segment ordering.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RuntimeDelta {
    /// Owning execution attempt identity, when available.
    pub run_id: RunId,
    /// Physical model dispatch attempt identity.
    pub attempt_id: crate::agent_kernel::AttemptId,
    /// Preview segment identity.
    pub segment_id: crate::agent_kernel::SegmentId,
    /// Monotonic ordering inside the preview segment.
    pub segment_seq: u64,
    /// Preview content classification.
    pub kind: DeltaKind,
    /// Online preview content; never authoritative execution evidence.
    pub payload: String,
}

/// Signals emitted by the runtime adapter; durable and ephemeral projection remains external.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RuntimeSignal {
    /// A consistent current execution snapshot.
    Snapshot(RunSnapshot),
    /// A snapshot proving terminal settlement.
    Terminal(RunSnapshot),
    /// An online-only preview update.
    Delta(RuntimeDelta),
}

/// Candidate LoopFactory contract for starting and recovering Runs.
pub trait LoopFactory: Send + Sync {
    /// Durably admits a run and schedules its driver.
    fn start<'a>(
        &'a self,
        request: StartRunRequest,
    ) -> BoxFuture<'a, Result<RunHandle, KernelError>>;
    /// Takes over persisted execution with a new fence.
    fn resume<'a>(
        &'a self,
        request: ResumeRunRequest,
    ) -> BoxFuture<'a, Result<RunHandle, KernelError>>;
    /// Scans a bounded page of recoverable committed runs.
    fn recover<'a>(
        &'a self,
        request: RecoveryScanRequest,
    ) -> BoxFuture<'a, Result<RecoveryBatch, KernelError>>;
}

/// Candidate AgentRuntime control and query contract.
pub trait AgentRuntime: Send + Sync {
    /// Reads a consistent committed execution snapshot.
    fn snapshot<'a>(&'a self, run_id: RunId) -> BoxFuture<'a, Result<RunSnapshot, KernelError>>;
    /// Records cancellation intent for settlement at a safe boundary.
    fn cancel<'a>(
        &'a self,
        request: CancelRunRequest,
    ) -> BoxFuture<'a, Result<ControlAccepted, KernelError>>;
    /// Submits an idempotent execution steering intent.
    fn steer<'a>(
        &'a self,
        request: SteerRunRequest,
    ) -> BoxFuture<'a, Result<SteerAccepted, KernelError>>;
    /// Observes snapshots and online deltas without granting execution authority.
    fn subscribe<'a>(
        &'a self,
        request: RunSubscription,
    ) -> BoxStream<'a, Result<RuntimeSignal, KernelError>>;
    /// Requests closure while preserving unresolved side-effect evidence.
    fn close<'a>(
        &'a self,
        request: CloseRunRequest,
    ) -> BoxFuture<'a, Result<ControlAccepted, KernelError>>;
}

/// Acceptance of steering, optionally identifying the new Run created by the transition.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SteerAccepted {
    /// Caller-assigned idempotency identity.
    pub operation_id: OperationId,
    /// Owning logical turn identity.
    pub turn_id: TurnId,
    /// Committed revision at which the request was accepted.
    pub accepted_revision: u64,
    /// Newly admitted run, when steering creates one.
    pub resulting_run: Option<RunHandle>,
}
