//! Object-safe, framework-independent execution host ports.

use super::{
    AdmitRun, AssembleRequest, AssembledContext, BeforeSendRequest, EphemeralDelta,
    ExecuteToolCall, GrantMirrorReceipt, GrantMirrorWrite, HistoryPage, HistoryQuery, LoadRun,
    ModelCallDescriptor, ModelCapabilities, ModelCapabilityQuery, ModelChunk, ModelReply,
    ObservationAccepted, PrepareModelCall, PublishBatch, PublishScan, ReceiptQueryResult,
    RecoveryBatch, RecoveryScan, RequestAuditRecord, ResumeRun, RunLease, RunSnapshot,
    ToolCatalogQuery, ToolCatalogSnapshot, ToolExecutionReport, ToolReceiptQuery,
};
use crate::CancellationToken;
use crate::agent_kernel::{
    BarrierReceipt, BarrierRequest, CommitFacts, CommitReceipt, ExecutionPermit, KernelError,
    OpenExecutionGate,
};
use futures_util::{future::BoxFuture, stream::BoxStream};
use std::sync::Arc;

/// Required model port: capability queries and immutable preparation.
pub trait ModelPort: Send + Sync {
    /// Queries capabilities of one model binding.
    fn capabilities<'a>(
        &'a self,
        query: ModelCapabilityQuery,
    ) -> BoxFuture<'a, Result<ModelCapabilities, KernelError>>;
    /// Prepares an immutable call; no outbound traffic happens here.
    fn prepare<'a>(
        &'a self,
        request: PrepareModelCall,
        observer: Arc<dyn BeforeSendObserver>,
    ) -> BoxFuture<'a, Result<Arc<dyn PreparedModelCall>, KernelError>>;
}

/// Immutable prepared model call; stream and complete share one dispatch
/// eligibility and a repeated dispatch returns CallAlreadyDispatched.
pub trait PreparedModelCall: Send + Sync {
    /// The frozen descriptor of this call.
    fn descriptor(&self) -> ModelCallDescriptor;
    /// Streams chunks under the shared one-shot dispatch eligibility.
    fn stream<'a>(
        &'a self,
        cancel: CancellationToken,
    ) -> BoxStream<'a, Result<ModelChunk, KernelError>>;
    /// Completes the call under the shared one-shot dispatch eligibility.
    fn complete<'a>(
        &'a self,
        cancel: CancellationToken,
    ) -> BoxFuture<'a, Result<ModelReply, KernelError>>;
}

/// Internal per-call callback invoked after final encoding and before the
/// actual transport; not a fifth host-assembled port.
pub trait BeforeSendObserver: Send + Sync {
    /// Synchronously accepts the observation; a digest change after acceptance
    /// returns ModelRequestChanged and nothing is sent.
    fn before_send<'a>(
        &'a self,
        request: BeforeSendRequest,
    ) -> BoxFuture<'a, Result<ObservationAccepted, KernelError>>;
}

/// Required tool port: fixed catalog, side-effect-free preparation,
/// permit-gated execution and receipt queries.
pub trait ToolPort: Send + Sync {
    /// Reads the Run's fixed catalog.
    fn catalog<'a>(
        &'a self,
        query: ToolCatalogQuery,
    ) -> BoxFuture<'a, Result<ToolCatalogSnapshot, KernelError>>;
    /// Freezes arguments without asking for approval or executing a tool.
    /// The kernel commits this descriptor before requesting authorization.
    fn prepare<'a>(
        &'a self,
        request: super::PrepareToolCall,
    ) -> BoxFuture<'a, Result<super::PreparedToolCall, KernelError>>;
    /// Authorizes a committed preparation without waiting for human input.
    /// Pending approval returns WaitingExternal so the kernel can park.
    fn prepare_and_gate<'a>(
        &'a self,
        request: super::GateToolCall,
    ) -> BoxFuture<'a, Result<super::ToolPreparation, KernelError>>;
    /// The only real execution entry; permit_id is accepted at most once in
    /// the execution domain.
    fn commit_and_execute<'a>(
        &'a self,
        request: ExecuteToolCall,
    ) -> BoxFuture<'a, Result<ToolExecutionReport, KernelError>>;
    /// Queries a trustworthy receipt after a crossed gate.
    fn query_receipt<'a>(
        &'a self,
        query: ToolReceiptQuery,
    ) -> BoxFuture<'a, Result<ReceiptQueryResult, KernelError>>;
}

/// Required authoritative fact store: revision, fence, atomic fact commits,
/// the execution gate, the pre-send barrier and bounded scans.
pub trait RunStore: Send + Sync {
    /// Durably admits a Run and issues its fence.
    fn admit<'a>(&'a self, request: AdmitRun) -> BoxFuture<'a, Result<RunLease, KernelError>>;
    /// Takes over a Run by reissuing a monotonically increasing fence first.
    fn resume<'a>(&'a self, request: ResumeRun) -> BoxFuture<'a, Result<RunLease, KernelError>>;
    /// Loads a consistent Run snapshot.
    fn load<'a>(&'a self, request: LoadRun) -> BoxFuture<'a, Result<RunSnapshot, KernelError>>;
    /// Reads committed history in the Turn write domain.
    fn history<'a>(
        &'a self,
        query: HistoryQuery,
    ) -> BoxFuture<'a, Result<HistoryPage, KernelError>>;
    /// Atomically commits one fact batch; revision advances exactly once.
    fn commit<'a>(
        &'a self,
        request: CommitFacts,
    ) -> BoxFuture<'a, Result<CommitReceipt, KernelError>>;
    /// The only permit consumption point; at most one transaction per grant.
    fn open_execution_gate<'a>(
        &'a self,
        request: OpenExecutionGate,
    ) -> BoxFuture<'a, Result<ExecutionPermit, KernelError>>;
    /// Consistent-read pre-send barrier; never appends facts or waits for the
    /// journal.
    fn assert_pre_send_barrier<'a>(
        &'a self,
        request: BarrierRequest,
    ) -> BoxFuture<'a, Result<BarrierReceipt, KernelError>>;
    /// Bounded recovery scan over committed facts only.
    fn scan_recovery<'a>(
        &'a self,
        request: RecoveryScan,
    ) -> BoxFuture<'a, Result<RecoveryBatch, KernelError>>;
    /// Bounded publish scan located by turn_id plus after_commit_seq.
    fn scan_publishable<'a>(
        &'a self,
        request: PublishScan,
    ) -> BoxFuture<'a, Result<PublishBatch, KernelError>>;
}

/// Restricted capability granted by the storage provider to the policy
/// adapter; an integration contract between port providers, not a fifth
/// required AgentKernel port and not a general RunStore write entry.
pub trait ExecutionGrantMirrorWriter: Send + Sync {
    /// Applies one decision mirror write and returns its durable confirmation.
    fn apply<'a>(
        &'a self,
        request: GrantMirrorWrite,
    ) -> BoxFuture<'a, Result<GrantMirrorReceipt, KernelError>>;
}

/// Optional context assembler; the kernel default is used when absent.
pub trait ContextAssembler: Send + Sync {
    /// Assembles committed history; never deletes unknown results.
    fn assemble<'a>(
        &'a self,
        request: AssembleRequest,
    ) -> BoxFuture<'a, Result<AssembledContext, KernelError>>;
}

/// Required framework-independent sink for committed facts, previews and audit.
/// The host owns public event projection and transport delivery.
pub trait EventSink: Send + Sync {
    /// Publishes an online-only delta; failure never rewrites committed facts.
    fn ephemeral<'a>(&'a self, delta: EphemeralDelta) -> BoxFuture<'a, Result<(), KernelError>>;
    /// Publishes a durable event; Ok requires an actual journal save
    /// confirmation, never mere in-memory listener success.
    fn durable<'a>(
        &'a self,
        fact: crate::agent_kernel::FactEnvelope,
    ) -> BoxFuture<'a, Result<(), KernelError>>;
    /// Accepts the request audit record; body sampling may be omitted but
    /// identity, digests, binding and dispatch form are always accepted.
    fn audit_before_send<'a>(
        &'a self,
        record: RequestAuditRecord,
    ) -> BoxFuture<'a, Result<ObservationAccepted, KernelError>>;
}
