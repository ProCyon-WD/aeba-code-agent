//! Cordis compatibility slots wrapping the framework-independent protocol.
pub use agent_core_spec::agent_kernel::*;
use cordis_rs::Service;
use futures_util::future::BoxFuture;

/// Required policy port: final-argument decisions and approval terminal states.
pub trait PolicyService: Send + Sync {
    /// Decides on final arguments; Allow is reported only after the grant
    /// mirror is durably confirmed, otherwise PolicyUnavailable.
    fn decide<'a>(
        &'a self,
        request: PolicyDecisionRequest,
    ) -> BoxFuture<'a, Result<PolicyDecision, KernelError>>;
    /// Resolves an approval; replays never create a new ApprovalRef.
    fn resolve<'a>(
        &'a self,
        request: ResolveApproval,
    ) -> BoxFuture<'a, Result<ApprovalResolution, KernelError>>;
}

/// Cordis Service wrapper for the candidate LoopFactory v1 contract.
pub struct AgentKernelLoopFactoryService {
    pub api: Box<dyn LoopFactory>,
}

impl Service for AgentKernelLoopFactoryService {
    const NAME: &'static str = "agent_kernel.loop_factory.v1";
}

/// Cordis Service wrapper for the candidate AgentRuntime v1 contract.
pub struct AgentKernelRuntimeService {
    pub api: Box<dyn AgentRuntime>,
}

impl Service for AgentKernelRuntimeService {
    const NAME: &'static str = "agent_kernel.runtime.v1";
}
/// Cordis Service wrapper for the candidate ModelPort v1 contract.
pub struct AgentKernelModelPortService {
    /// The object-safe port implementation.
    pub api: Box<dyn ModelPort>,
}

impl Service for AgentKernelModelPortService {
    const NAME: &'static str = "agent_kernel.model_port.v1";
}

/// Cordis Service wrapper for the candidate ToolPort v1 contract.
pub struct AgentKernelToolPortService {
    /// The object-safe port implementation.
    pub api: Box<dyn ToolPort>,
}

impl Service for AgentKernelToolPortService {
    const NAME: &'static str = "agent_kernel.tool_port.v1";
}

/// Cordis Service wrapper for the candidate RunStore v1 contract.
pub struct AgentKernelRunStoreService {
    /// The object-safe port implementation.
    pub api: Box<dyn RunStore>,
}

impl Service for AgentKernelRunStoreService {
    const NAME: &'static str = "agent_kernel.run_store.v1";
}

/// Cordis Service wrapper for the candidate AgentKernel v1 PolicyService.
pub struct AgentKernelPolicyService {
    /// The object-safe port implementation.
    pub api: Box<dyn PolicyService>,
}

impl Service for AgentKernelPolicyService {
    const NAME: &'static str = "agent_kernel.policy_service.v1";
}

/// Cordis Service wrapper for the optional ContextAssembler v1 contract.
pub struct AgentKernelContextAssemblerService {
    /// The object-safe port implementation.
    pub api: Box<dyn ContextAssembler>,
}

impl Service for AgentKernelContextAssemblerService {
    const NAME: &'static str = "agent_kernel.context_assembler.v1";
}

// Product compatibility interfaces are deliberately outside the pure kernel ports.
/// Required tool port: fixed catalog, side-effect-free preparation,
/// permit-gated execution and receipt queries.
pub trait ToolPort: Send + Sync {
    /// Reads the Run's fixed catalog.
    fn catalog<'a>(
        &'a self,
        query: ToolCatalogQuery,
    ) -> BoxFuture<'a, Result<ToolCatalogSnapshot, KernelError>>;
    /// Side-effect-free: structural validation, final arguments and tool-side
    /// non-permission gates; never grants permission itself.
    fn prepare_and_gate<'a>(
        &'a self,
        request: PrepareToolCall,
    ) -> BoxFuture<'a, Result<PreparedToolCall, KernelError>>;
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

/// Internal cordis/SSE/audit adaptation seam; production and in-memory test
/// implementations differ. Not a fifth required host port.
pub trait EventSink: Send + Sync {
    /// Publishes an online-only delta; failure never rewrites committed facts.
    fn ephemeral<'a>(&'a self, delta: EphemeralDelta) -> BoxFuture<'a, Result<(), KernelError>>;
    /// Publishes a durable event; Ok requires an actual journal save
    /// confirmation, never mere in-memory listener success.
    fn publish_durable<'a>(
        &'a self,
        event: DurableEvent,
    ) -> BoxFuture<'a, Result<EventPublishReceipt, KernelError>>;
    /// Accepts the request audit record; body sampling may be omitted but
    /// identity, digests, binding and dispatch form are always accepted.
    fn audit_before_send<'a>(
        &'a self,
        record: RequestAuditRecord,
    ) -> BoxFuture<'a, Result<ObservationAccepted, KernelError>>;
}
