//! SDV tests for the object-safe AgentKernel port traits and their dedicated
//! DTOs in agent-runtime-contracts::agent_kernel, through the public interface.

use agent_runtime_contracts::agent_kernel::{
    AdmitRun, AgentKernelContextAssemblerService, AgentKernelModelPortService,
    AgentKernelPolicyService, AgentKernelRunStoreService, AgentKernelToolPortService,
    AssembleRequest, AssembledContext, AuditBodySampling, AuditPolicy, AuditSamplingDecision,
    BeforeSendObserver, BeforeSendRequest, ContextAssembler, ContextMessage,
    ContinuationCapability, ContinuationToken, DeltaKind, DurableEvent, EncodedRequestView,
    EphemeralDelta, EventPublishReceipt, EventSink, ExecuteToolCall, ExecutionGrantMirrorWriter,
    GrantMirrorReceipt, GrantMirrorWrite, HistoryPage, HistoryQuery, IdempotencyCapability,
    LoadRun, ModelCallDescriptor, ModelCapabilities, ModelCapabilityQuery, ModelChunk,
    ModelDispatchKind, ModelFinish, ModelPort, ModelReply, ObservationAccepted, PolicyDecision,
    PolicyDecisionRequest, PolicyService, PrepareModelCall, PrepareToolCall, PreparedModelCall,
    PreparedToolCall, PublicDeltaProjection, PublicFactProjection, PublishBatch, PublishScan,
    ReceiptCapability, ReceiptQueryResult, RecoveryBatch, RecoveryScan, RedactedRequestSample,
    RequestAuditRecord, ResolveApproval, ResumeRun, RetrySafety, RunHandle, RunLease, RunSnapshot,
    RunStore, RunTerminal, ToolCatalogQuery, ToolCatalogSnapshot, ToolDefinitionView,
    ToolExecutionMode, ToolExecutionReport, ToolPort, ToolReceipt, ToolReceiptQuery,
};
use cordis_rs::Service;
use core_contracts::agent_kernel::{
    ApprovalRef, ApprovalResolution, BarrierReceipt, CommitFacts, CommitReceipt, CommitSeq,
    DenialFact, DenialReason, Digest, DigestAlgorithm, DurableFact, ExecutionGrant,
    ExecutionPermit, FactEnvelope, FactId, FactKind, FencingToken, GrantId, KernelError,
    KernelErrorCode, LocalOutcomeEvidence, ModelBinding, ModelBlock, NewFact, OperationId,
    PermitId, Revision, RunBinding, RunId, RunLimits, SubjectRef, Timestamp, ToolOutcome,
    UnknownOutcomeData, UsageSnapshot,
};
use core_contracts::{ApprovalId, CancellationToken, ModelRef, SubjectId, TurnId};
use futures_util::{StreamExt, future::BoxFuture, stream::BoxStream};
use std::sync::Arc;

struct Probe;

fn not_ready() -> KernelError {
    KernelError::new(KernelErrorCode::NotReady, "port probe")
}

fn digest() -> Digest {
    Digest::new(DigestAlgorithm::Sha256Rfc8785, "0".repeat(64)).unwrap()
}

fn digest_a() -> Digest {
    Digest::new(DigestAlgorithm::Sha256, "a".repeat(64)).unwrap()
}

fn ts() -> Timestamp {
    Timestamp("2026-12-12T00:00:00.000Z".to_owned())
}

fn roundtrip<T>(value: &T) -> T
where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(value).unwrap();
    let back: T = serde_json::from_str(&json).unwrap();
    assert_eq!(&back, value);
    back
}

fn binding() -> RunBinding {
    RunBinding {
        schema_version: 1,
        subject: SubjectRef {
            subject_kind: "user".to_owned(),
            subject_id: SubjectId::from("subject-1"),
        },
        subject_digest: digest(),
        model: ModelBinding {
            logical: ModelRef {
                provider_id: None,
                model_id: "logical".to_owned(),
            },
            resolved: ModelRef {
                provider_id: Some("provider".to_owned()),
                model_id: "resolved".to_owned(),
            },
        },
        tool_catalog_digest: digest(),
        policy_generation: 3,
        policy_digest: digest(),
        permission_boundary_digest: digest(),
        config_snapshot_digest: digest(),
        limits: RunLimits {
            max_turns: Some(8),
            max_total_tokens: Some(1_000),
            total_time_ms: Some(5_000),
        },
    }
}

fn grant() -> ExecutionGrant {
    ExecutionGrant {
        schema_version: 1,
        grant_id: GrantId::from("grant-1"),
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        call_id: "call-1".into(),
        subject_digest: digest(),
        args_digest: digest_a(),
        tool_binding_digest: digest(),
        policy_generation: 3,
        permission_boundary_digest: digest(),
        kind: core_contracts::agent_kernel::GrantKind::Once,
        issued_at: ts(),
        expires_at: None,
    }
}

fn permit() -> ExecutionPermit {
    ExecutionPermit {
        schema_version: 1,
        permit_id: PermitId::from("permit-1"),
        grant_id: GrantId::from("grant-1"),
        subject_digest: digest(),
        run_id: RunId::from("run-1"),
        turn_id: TurnId::from("turn-1"),
        call_id: "call-1".into(),
        fencing_token: FencingToken(4),
        gate_revision: Revision(7),
        gate_commit_seq: CommitSeq(12),
        args_digest: digest_a(),
        tool_binding_digest: digest(),
        permission_boundary_digest: digest(),
        gate_operation_id: OperationId::from("gate-op-1"),
    }
}

fn barrier_receipt() -> BarrierReceipt {
    BarrierReceipt {
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        reply_fact_id: Some(FactId::from("fact-reply")),
        revision: Revision(7),
        binding_digest: digest(),
        outcome_commit_seqs: vec![("call-1".into(), CommitSeq(11))],
        outcome_digests: vec![("call-1".into(), digest_a())],
    }
}

fn assembled() -> AssembledContext {
    AssembledContext {
        source_revision: Revision(7),
        referenced_facts: vec![FactId::from("fact-reply")],
        messages: vec![ContextMessage {
            role: "user".to_owned(),
            content: vec![ModelBlock::Text("hello".to_owned())],
        }],
        tool_catalog_digest: digest(),
        call_outcomes: vec![
            (
                "call-1".into(),
                ToolOutcome::OutcomeUnknown(UnknownOutcomeData {
                    reason: "receipt_unavailable".to_owned(),
                    discovered_at: ts(),
                    receipt_queryable: true,
                }),
            ),
            (
                "call-2".into(),
                ToolOutcome::Succeeded(core_contracts::agent_kernel::ToolResultData {
                    content: serde_json::json!({"ok": true}),
                }),
            ),
        ],
    }
}

fn reply() -> ModelReply {
    ModelReply {
        model_request_id: "req-1".to_owned(),
        attempt_id: "attempt-1".into(),
        content: vec![ModelBlock::Text("done".to_owned())],
        tool_calls: vec![agent_runtime_contracts::agent_kernel::ToolCallIntent {
            call_id: "call-1".into(),
            tool_name: "read_file".to_owned(),
            arguments: serde_json::json!({"path": "a.txt"}),
        }],
        usage: UsageSnapshot {
            input_tokens: 10,
            output_tokens: 20,
            total_tokens: 30,
        },
        finish: ModelFinish::ToolCalls,
        continuation: Some(ContinuationToken {
            token: "server-token".to_owned(),
            model_request_id: "req-1".to_owned(),
            request_digest: digest(),
        }),
    }
}

fn descriptor() -> ModelCallDescriptor {
    ModelCallDescriptor {
        model_request_id: "req-1".to_owned(),
        attempt_id: "attempt-1".into(),
        request_digest: digest(),
        binding_digest: digest(),
        continuation: None,
    }
}

fn prepare_model_call() -> PrepareModelCall {
    PrepareModelCall {
        schema_version: 1,
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        attempt_id: "attempt-1".into(),
        model_request_id: "req-1".to_owned(),
        binding: binding().model,
        binding_digest: digest(),
        context: assembled(),
        barrier: barrier_receipt(),
        continuation: None,
    }
}

fn prepared_tool_call() -> PreparedToolCall {
    PreparedToolCall {
        run_id: RunId::from("run-1"),
        turn_id: TurnId::from("turn-1"),
        call_id: "call-1".into(),
        tool_name: "read_file".to_owned(),
        final_args: serde_json::json!({"path": "a.txt"}),
        args_digest: digest_a(),
        tool_binding_digest: digest(),
        execution_mode: ToolExecutionMode::Concurrent,
        idempotency: Some(IdempotencyCapability {
            key_required: false,
        }),
        receipt_query: Some(ReceiptCapability { queryable: true }),
    }
}

fn decision_request() -> PolicyDecisionRequest {
    PolicyDecisionRequest {
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        call_id: "call-1".into(),
        subject: binding().subject,
        subject_digest: digest(),
        final_args: serde_json::json!({"path": "a.txt"}),
        args_digest: digest_a(),
        tool_binding_digest: digest(),
        policy_generation: 3,
        permission_boundary_digest: digest(),
    }
}

fn approval_ref() -> ApprovalRef {
    ApprovalRef {
        approval_id: ApprovalId::from("approval-1"),
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        call_id: "call-1".into(),
        args_digest: digest_a(),
        tool_binding_digest: digest(),
        requested_at: ts(),
    }
}

fn tool_receipt() -> ToolReceipt {
    ToolReceipt {
        call_id: "call-1".into(),
        permit_id: PermitId::from("permit-1"),
        receipt_id: "receipt-1".to_owned(),
        outcome: ToolOutcome::Succeeded(core_contracts::agent_kernel::ToolResultData {
            content: serde_json::json!({"ok": true}),
        }),
        receipt_digest: digest(),
    }
}

impl ModelPort for Probe {
    fn capabilities<'a>(
        &'a self,
        _query: ModelCapabilityQuery,
    ) -> BoxFuture<'a, Result<ModelCapabilities, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn prepare<'a>(
        &'a self,
        _request: PrepareModelCall,
        _observer: Arc<dyn BeforeSendObserver>,
    ) -> BoxFuture<'a, Result<Arc<dyn PreparedModelCall>, KernelError>> {
        Box::pin(async { Ok(Arc::new(Probe) as Arc<dyn PreparedModelCall>) })
    }
}

impl PreparedModelCall for Probe {
    fn descriptor(&self) -> ModelCallDescriptor {
        descriptor()
    }
    fn stream<'a>(
        &'a self,
        _cancel: CancellationToken,
    ) -> BoxStream<'a, Result<ModelChunk, KernelError>> {
        Box::pin(futures_util::stream::empty())
    }
    fn complete<'a>(
        &'a self,
        _cancel: CancellationToken,
    ) -> BoxFuture<'a, Result<ModelReply, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
}

impl BeforeSendObserver for Probe {
    fn before_send<'a>(
        &'a self,
        _request: BeforeSendRequest,
    ) -> BoxFuture<'a, Result<ObservationAccepted, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
}

impl ToolPort for Probe {
    fn catalog<'a>(
        &'a self,
        _query: ToolCatalogQuery,
    ) -> BoxFuture<'a, Result<ToolCatalogSnapshot, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn prepare_and_gate<'a>(
        &'a self,
        _request: PrepareToolCall,
    ) -> BoxFuture<'a, Result<PreparedToolCall, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn commit_and_execute<'a>(
        &'a self,
        _request: ExecuteToolCall,
    ) -> BoxFuture<'a, Result<ToolExecutionReport, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn query_receipt<'a>(
        &'a self,
        _query: ToolReceiptQuery,
    ) -> BoxFuture<'a, Result<ReceiptQueryResult, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
}

impl RunStore for Probe {
    fn admit<'a>(&'a self, _request: AdmitRun) -> BoxFuture<'a, Result<RunLease, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn resume<'a>(&'a self, _request: ResumeRun) -> BoxFuture<'a, Result<RunLease, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn load<'a>(&'a self, _request: LoadRun) -> BoxFuture<'a, Result<RunSnapshot, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn history<'a>(
        &'a self,
        _query: HistoryQuery,
    ) -> BoxFuture<'a, Result<HistoryPage, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn commit<'a>(
        &'a self,
        _request: CommitFacts,
    ) -> BoxFuture<'a, Result<CommitReceipt, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn open_execution_gate<'a>(
        &'a self,
        _request: core_contracts::agent_kernel::OpenExecutionGate,
    ) -> BoxFuture<'a, Result<ExecutionPermit, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn assert_pre_send_barrier<'a>(
        &'a self,
        _request: core_contracts::agent_kernel::BarrierRequest,
    ) -> BoxFuture<'a, Result<BarrierReceipt, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn scan_recovery<'a>(
        &'a self,
        _request: RecoveryScan,
    ) -> BoxFuture<'a, Result<RecoveryBatch, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn scan_publishable<'a>(
        &'a self,
        _request: PublishScan,
    ) -> BoxFuture<'a, Result<PublishBatch, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
}

impl PolicyService for Probe {
    fn decide<'a>(
        &'a self,
        _request: PolicyDecisionRequest,
    ) -> BoxFuture<'a, Result<PolicyDecision, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn resolve<'a>(
        &'a self,
        _request: ResolveApproval,
    ) -> BoxFuture<'a, Result<ApprovalResolution, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
}

impl ExecutionGrantMirrorWriter for Probe {
    fn apply<'a>(
        &'a self,
        _request: GrantMirrorWrite,
    ) -> BoxFuture<'a, Result<GrantMirrorReceipt, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
}

impl ContextAssembler for Probe {
    fn assemble<'a>(
        &'a self,
        _request: AssembleRequest,
    ) -> BoxFuture<'a, Result<AssembledContext, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
}

impl EventSink for Probe {
    fn ephemeral<'a>(&'a self, _delta: EphemeralDelta) -> BoxFuture<'a, Result<(), KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn publish_durable<'a>(
        &'a self,
        _event: DurableEvent,
    ) -> BoxFuture<'a, Result<EventPublishReceipt, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
    fn audit_before_send<'a>(
        &'a self,
        _record: RequestAuditRecord,
    ) -> BoxFuture<'a, Result<ObservationAccepted, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
}

/// SDV for object safety of all nine port traits.
/// # Brief
/// Coerce one probe into Box<dyn> for every trait (Arc<dyn> for the prepared
/// call), invoke each method through the trait object and assert the stable
/// NotReady error or the empty stream; no generic escape hatch is used.
#[tokio::test]
async fn sdv_all_nine_port_traits_are_object_safe() {
    let model: Box<dyn ModelPort> = Box::new(Probe);
    let error = model
        .capabilities(ModelCapabilityQuery {
            binding: binding().model,
        })
        .await
        .unwrap_err();
    assert_eq!(error.code, KernelErrorCode::NotReady);
    let observer: Arc<dyn BeforeSendObserver> = Arc::new(Probe);
    let prepared: Arc<dyn PreparedModelCall> = model
        .prepare(prepare_model_call(), observer.clone())
        .await
        .unwrap();
    assert_eq!(prepared.descriptor().model_request_id, "req-1");
    let token = CancellationToken::new();
    let chunks: Vec<_> = prepared.stream(token.clone()).collect().await;
    assert!(chunks.is_empty());
    assert_eq!(
        prepared.complete(token).await.unwrap_err().code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        observer
            .before_send(BeforeSendRequest {
                descriptor: descriptor(),
                encoded_request: EncodedRequestView {
                    content_type: "application/json".to_owned(),
                    body: serde_json::json!({"messages": []}),
                },
                request_digest: digest(),
                audit: AuditPolicy {
                    body_sampling: AuditBodySampling::Disabled,
                },
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );

    let tool: Box<dyn ToolPort> = Box::new(Probe);
    assert_eq!(
        tool.catalog(ToolCatalogQuery {
            run_id: RunId::from("run-1"),
        })
        .await
        .unwrap_err()
        .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        tool.prepare_and_gate(PrepareToolCall {
            turn_id: TurnId::from("turn-1"),
            run_id: RunId::from("run-1"),
            call_id: "call-1".into(),
            tool_name: "read_file".to_owned(),
            arguments: serde_json::json!({"path": "a.txt"}),
            tool_catalog_digest: digest(),
        })
        .await
        .unwrap_err()
        .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        tool.commit_and_execute(ExecuteToolCall {
            prepared: prepared_tool_call(),
            permit: permit(),
            idempotency_key: None,
            cancellation: CancellationToken::new(),
        })
        .await
        .unwrap_err()
        .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        tool.query_receipt(ToolReceiptQuery {
            call_id: "call-1".into(),
            permit_id: PermitId::from("permit-1"),
            idempotency_key: None,
        })
        .await
        .unwrap_err()
        .code,
        KernelErrorCode::NotReady
    );

    let store: Box<dyn RunStore> = Box::new(Probe);
    assert_eq!(
        store
            .admit(AdmitRun {
                schema_version: 1,
                turn_id: TurnId::from("turn-1"),
                run_id: RunId::from("run-1"),
                operation_id: OperationId::from("admit-op"),
                expected_revision: None,
                binding: binding(),
                input: "hello".to_owned(),
                request_digest: digest(),
                initial_facts: Vec::new(),
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        store
            .resume(ResumeRun {
                schema_version: 1,
                turn_id: TurnId::from("turn-1"),
                run_id: RunId::from("run-1"),
                operation_id: OperationId::from("resume-op"),
                expected_revision: Revision(7),
                binding_digest: digest(),
                subject_digest: digest(),
                request_digest: digest(),
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        store
            .load(LoadRun {
                turn_id: TurnId::from("turn-1"),
                run_id: RunId::from("run-1"),
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        store
            .history(HistoryQuery {
                turn_id: TurnId::from("turn-1"),
                run_id: None,
                after_commit_seq: None,
                limit: 10,
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        store
            .commit(CommitFacts {
                schema_version: 1,
                turn_id: TurnId::from("turn-1"),
                run_id: RunId::from("run-1"),
                expected_revision: Revision(7),
                fencing_token: FencingToken(4),
                binding_digest: digest(),
                operation_id: OperationId::from("commit-op"),
                request_digest: digest(),
                facts: Vec::new(),
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        store
            .open_execution_gate(core_contracts::agent_kernel::OpenExecutionGate {
                schema_version: 1,
                turn_id: TurnId::from("turn-1"),
                run_id: RunId::from("run-1"),
                call_id: "call-1".into(),
                subject_digest: digest(),
                grant_id: GrantId::from("grant-1"),
                expected_revision: Revision(7),
                fencing_token: FencingToken(4),
                binding_digest: digest(),
                args_digest: digest_a(),
                tool_binding_digest: digest(),
                permission_boundary_digest: digest(),
                operation_id: OperationId::from("gate-op-1"),
                request_digest: digest(),
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        store
            .assert_pre_send_barrier(core_contracts::agent_kernel::BarrierRequest {
                turn_id: TurnId::from("turn-1"),
                run_id: RunId::from("run-1"),
                fencing_token: FencingToken(4),
                expected_revision: Revision(7),
                binding_digest: digest(),
                reply_fact_id: None,
                locally_returned: vec![LocalOutcomeEvidence {
                    call_id: "call-1".into(),
                    result_digest: digest_a(),
                    permit_id: None,
                    receipt_digest: None,
                }],
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        store
            .scan_recovery(RecoveryScan {
                after: None,
                limit: 10,
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        store
            .scan_publishable(PublishScan {
                turn_id: TurnId::from("turn-1"),
                after: None,
                limit: 10,
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );

    let policy: Box<dyn PolicyService> = Box::new(Probe);
    assert_eq!(
        policy.decide(decision_request()).await.unwrap_err().code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        policy
            .resolve(ResolveApproval {
                approval_id: ApprovalId::from("approval-1"),
                turn_id: TurnId::from("turn-1"),
                run_id: RunId::from("run-1"),
                operation_id: OperationId::from("resolve-op"),
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );

    let mirror: Box<dyn ExecutionGrantMirrorWriter> = Box::new(Probe);
    assert_eq!(
        mirror
            .apply(GrantMirrorWrite {
                decision_request: decision_request(),
                decision: PolicyDecision::Allow(grant()),
                operation_id: OperationId::from("mirror-op"),
                request_digest: digest(),
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );

    let assembler: Box<dyn ContextAssembler> = Box::new(Probe);
    assert_eq!(
        assembler
            .assemble(AssembleRequest {
                turn_id: TurnId::from("turn-1"),
                run_id: RunId::from("run-1"),
                binding: binding(),
                source_revision: Revision(7),
                input: "hello".to_owned(),
            })
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );

    let sink: Box<dyn EventSink> = Box::new(Probe);
    assert_eq!(
        sink.ephemeral(EphemeralDelta {
            run_id: RunId::from("run-1"),
            attempt_id: "attempt-1".into(),
            segment_id: "segment-1".into(),
            segment_seq: 1,
            kind: DeltaKind::Text,
            payload: PublicDeltaProjection {
                content: serde_json::json!({"text": "hi"}),
            },
        })
        .await
        .unwrap_err()
        .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        sink.publish_durable(durable_event())
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );
    assert_eq!(
        sink.audit_before_send(audit_record(AuditSamplingDecision::Disabled, None))
            .await
            .unwrap_err()
            .code,
        KernelErrorCode::NotReady
    );
}

/// SDV for the versioned Service wrappers of the four required ports and the
/// optional assembler.
/// # Brief
/// Wrap the probe into each Service struct and lock the exact candidate
/// Service strings from contract_freeze.md 2.2.
#[test]
fn sdv_port_service_names_are_exact() {
    let model = AgentKernelModelPortService {
        api: Box::new(Probe),
    };
    assert_eq!(
        AgentKernelModelPortService::NAME,
        "agent_kernel.model_port.v1"
    );
    drop(model);
    let tool = AgentKernelToolPortService {
        api: Box::new(Probe),
    };
    assert_eq!(
        AgentKernelToolPortService::NAME,
        "agent_kernel.tool_port.v1"
    );
    drop(tool);
    let store = AgentKernelRunStoreService {
        api: Box::new(Probe),
    };
    assert_eq!(
        AgentKernelRunStoreService::NAME,
        "agent_kernel.run_store.v1"
    );
    drop(store);
    let policy = AgentKernelPolicyService {
        api: Box::new(Probe),
    };
    assert_eq!(
        AgentKernelPolicyService::NAME,
        "agent_kernel.policy_service.v1"
    );
    drop(policy);
    let assembler = AgentKernelContextAssemblerService {
        api: Box::new(Probe),
    };
    assert_eq!(
        AgentKernelContextAssemblerService::NAME,
        "agent_kernel.context_assembler.v1"
    );
    drop(assembler);
}

/// SDV for PolicyDecision's three states and ApprovalResolution's six states.
/// # Brief
/// Round-trip every state and lock the wire discriminants as literals; the
/// Approved resolution carries the one-shot grant.
#[test]
fn sdv_policy_decision_three_states_and_resolution_six() {
    let decisions = [
        PolicyDecision::Allow(grant()),
        PolicyDecision::Deny(DenialFact {
            reason: DenialReason::Rejected,
            message: "policy".to_owned(),
        }),
        PolicyDecision::NeedApproval(approval_ref()),
    ];
    let mut tags = Vec::new();
    for decision in &decisions {
        roundtrip(decision);
        let wire = serde_json::to_value(decision).unwrap();
        tags.push(wire.as_object().unwrap().keys().next().unwrap().clone());
    }
    assert_eq!(tags, vec!["Allow", "Deny", "NeedApproval"]);

    let resolutions = [
        ApprovalResolution::Pending,
        ApprovalResolution::Approved(Box::new(grant())),
        ApprovalResolution::Denied,
        ApprovalResolution::Expired,
        ApprovalResolution::Cancelled,
        ApprovalResolution::Revoked,
    ];
    let mut resolution_tags = Vec::new();
    for resolution in &resolutions {
        roundtrip(resolution);
        let wire = serde_json::to_value(resolution).unwrap();
        resolution_tags.push(
            wire.as_object()
                .map(|object| object.keys().next().unwrap().clone())
                .unwrap_or_else(|| wire.as_str().unwrap().to_owned()),
        );
    }
    // ApprovalResolution lives in core-contracts and follows its snake_case
    // wire convention, unlike the runtime-module enums above.
    assert_eq!(
        resolution_tags,
        vec![
            "pending",
            "approved",
            "denied",
            "expired",
            "cancelled",
            "revoked"
        ]
    );
    match roundtrip(&ApprovalResolution::Approved(Box::new(grant()))) {
        ApprovalResolution::Approved(grant_back) => {
            assert_eq!(grant_back.grant_id.as_str(), "grant-1");
        }
        other => panic!("expected Approved grant, got {other:?}"),
    }
}

/// SDV for model reply, immutable preparation and streamed chunks.
/// # Brief
/// Round-trip ModelReply, PrepareModelCall (freezing the barrier receipt),
/// ModelCallDescriptor, BeforeSendRequest and all three ModelChunk variants.
#[test]
fn sdv_model_reply_prepare_and_chunks_roundtrip() {
    let reply_back = roundtrip(&reply());
    assert_eq!(reply_back.tool_calls.len(), 1);
    assert_eq!(reply_back.finish, ModelFinish::ToolCalls);
    assert_eq!(
        reply_back.continuation.as_ref().unwrap().model_request_id,
        "req-1"
    );

    let prepare_back = roundtrip(&prepare_model_call());
    assert_eq!(prepare_back.barrier.revision, Revision(7));
    assert_eq!(prepare_back.context.call_outcomes.len(), 2);
    let wire = serde_json::to_value(&prepare_back).unwrap();
    assert_eq!(wire["barrier"]["revision"], 7);
    assert_eq!(wire["schema_version"], 1);

    roundtrip(&descriptor());
    let observation = BeforeSendRequest {
        descriptor: descriptor(),
        encoded_request: EncodedRequestView {
            content_type: "application/json".to_owned(),
            body: serde_json::json!({"messages": []}),
        },
        request_digest: digest(),
        audit: AuditPolicy {
            body_sampling: AuditBodySampling::Enabled,
        },
    };
    let observation_back = roundtrip(&observation);
    assert_eq!(
        observation_back.audit.body_sampling,
        AuditBodySampling::Enabled
    );

    let capabilities = ModelCapabilities {
        context_window: 128_000,
        max_input_tokens: Some(64_000),
        max_output_tokens: None,
        continuation: ContinuationCapability::Supported,
        retry_safety: RetrySafety::BeforeExposureOnly,
    };
    roundtrip(&capabilities);

    let chunks = [
        ModelChunk::Delta(EphemeralDelta {
            run_id: RunId::from("run-1"),
            attempt_id: "attempt-1".into(),
            segment_id: "segment-1".into(),
            segment_seq: 1,
            kind: DeltaKind::Text,
            payload: PublicDeltaProjection {
                content: serde_json::json!({"text": "hi"}),
            },
        }),
        ModelChunk::BlockCompleted(ModelBlock::Reasoning("think".to_owned())),
        ModelChunk::Finish(reply()),
    ];
    let mut chunk_tags = Vec::new();
    for chunk in &chunks {
        roundtrip(chunk);
        let wire = serde_json::to_value(chunk).unwrap();
        chunk_tags.push(wire.as_object().unwrap().keys().next().unwrap().clone());
    }
    assert_eq!(chunk_tags, vec!["Delta", "BlockCompleted", "Finish"]);
}

/// SDV for tool preparation, permit-gated execution input and receipts.
/// # Brief
/// Round-trip catalog/preparation/receipt DTOs, lock the four receipt query
/// states, and verify ExecuteToolCall carries a live cancellation token that
/// is shared with clones (the token is never serialized).
#[test]
fn sdv_tool_preparation_execution_and_receipts() {
    let catalog = ToolCatalogSnapshot {
        run_id: RunId::from("run-1"),
        catalog_digest: digest(),
        tools: vec![ToolDefinitionView {
            tool_name: "read_file".to_owned(),
            description: "reads a file".to_owned(),
            input_schema: serde_json::json!({"type": "object"}),
            execution_mode: ToolExecutionMode::Concurrent,
            idempotency: Some(IdempotencyCapability {
                key_required: false,
            }),
            receipt_query: Some(ReceiptCapability { queryable: true }),
        }],
    };
    roundtrip(&catalog);
    roundtrip(&prepared_tool_call());
    let wire = serde_json::to_value(prepared_tool_call()).unwrap();
    assert_eq!(wire["final_args"]["path"], "a.txt");
    assert_eq!(wire["args_digest"]["value"], "a".repeat(64));

    let token = CancellationToken::new();
    let request = ExecuteToolCall {
        prepared: prepared_tool_call(),
        permit: permit(),
        idempotency_key: Some("key-1".to_owned()),
        cancellation: token.clone(),
    };
    assert_eq!(request.permit.permit_id.as_str(), "permit-1");
    assert!(!request.cancellation.is_cancelled());
    token.cancel();
    assert!(request.cancellation.is_cancelled());

    let report = ToolExecutionReport {
        receipt: tool_receipt(),
    };
    roundtrip(&report);
    roundtrip(&ToolReceiptQuery {
        call_id: "call-1".into(),
        permit_id: PermitId::from("permit-1"),
        idempotency_key: Some("key-1".to_owned()),
    });

    let results = [
        ReceiptQueryResult::Confirmed(tool_receipt()),
        ReceiptQueryResult::NotExecuted(tool_receipt()),
        ReceiptQueryResult::Pending,
        ReceiptQueryResult::Unknown,
    ];
    let mut tags = Vec::new();
    for result in &results {
        roundtrip(result);
        let wire = serde_json::to_value(result).unwrap();
        tags.push(
            wire.as_object()
                .map(|object| object.keys().next().unwrap().clone())
                .unwrap_or_else(|| wire.as_str().unwrap().to_owned()),
        );
    }
    assert_eq!(tags, vec!["Confirmed", "NotExecuted", "Pending", "Unknown"]);
}

fn durable_event() -> DurableEvent {
    DurableEvent {
        fact_id: FactId::from("fact-1"),
        publish_key: "agent_kernel:turn-1:fact-1".to_owned(),
        commit_seq: CommitSeq(5),
        run_id: RunId::from("run-1"),
        turn_id: TurnId::from("turn-1"),
        schema_version: 1,
        payload: PublicFactProjection {
            schema_version: 1,
            projection_version: "proj-v1".to_owned(),
            event_type: "session.completed".to_owned(),
            object_key: "session-1".to_owned(),
            object_revision: Some(4),
            source_turn_id: TurnId::from("turn-1"),
            source_run_id: RunId::from("run-1"),
            source_fact_id: FactId::from("fact-1"),
            source_commit_seq: CommitSeq(5),
            wire_payload: serde_json::json!({"reason": "completed"}),
        },
        payload_digest: digest(),
    }
}

/// SDV for durable events, public projections and publication receipts.
/// # Brief
/// Round-trip the event with its deterministic publish key literal and the
/// receipt carrying all three journal identities assigned after save.
#[test]
fn sdv_durable_event_projection_and_publish_receipt() {
    let event_back = roundtrip(&durable_event());
    assert_eq!(event_back.publish_key, "agent_kernel:turn-1:fact-1");
    assert_eq!(event_back.payload.source_fact_id.as_str(), "fact-1");
    assert_eq!(event_back.payload.object_revision, Some(4));
    let wire = serde_json::to_value(&event_back).unwrap();
    assert_eq!(wire["payload"]["wire_payload"]["reason"], "completed");

    let receipt = EventPublishReceipt {
        publish_key: "agent_kernel:turn-1:fact-1".to_owned(),
        payload_digest: digest(),
        journal_identity: Some("journal-1".to_owned()),
        journal_fact_id: Some("journal-fact-1".to_owned()),
        cursor: Some("cursor-1".to_owned()),
    };
    let receipt_back = roundtrip(&receipt);
    assert_eq!(
        receipt_back.journal_fact_id.as_deref(),
        Some("journal-fact-1")
    );
    assert_eq!(receipt_back.cursor.as_deref(), Some("cursor-1"));

    let unknown_receipt = EventPublishReceipt {
        publish_key: "agent_kernel:turn-1:fact-1".to_owned(),
        payload_digest: digest(),
        journal_identity: None,
        journal_fact_id: None,
        cursor: None,
    };
    roundtrip(&unknown_receipt);
}

fn audit_record(
    sampling: AuditSamplingDecision,
    body_sample: Option<RedactedRequestSample>,
) -> RequestAuditRecord {
    RequestAuditRecord {
        schema_version: 1,
        audit_id: "audit-1".to_owned(),
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        attempt_id: "attempt-1".into(),
        model_request_id: "req-1".to_owned(),
        request_digest: digest(),
        binding_digest: digest(),
        dispatch_kind: ModelDispatchKind::Stream,
        occurred_at: ts(),
        sampling,
        redaction_version: "redact-v1".to_owned(),
        retention_class: "default".to_owned(),
        body_sample,
    }
}

/// SDV for request audit records and the four sampling decisions.
/// # Brief
/// Round-trip the minimal record with sampling disabled and no body sample,
/// then a sampled record; the digest and dispatch form survive both.
#[test]
fn sdv_request_audit_record_sampling_states() {
    let minimal = audit_record(AuditSamplingDecision::Disabled, None);
    let back = roundtrip(&minimal);
    assert_eq!(back.request_digest, digest());
    assert_eq!(back.dispatch_kind, ModelDispatchKind::Stream);
    assert!(back.body_sample.is_none());
    let wire = serde_json::to_value(&back).unwrap();
    assert!(wire["body_sample"].is_null());

    let sampled = audit_record(
        AuditSamplingDecision::Sampled,
        Some(RedactedRequestSample {
            body: serde_json::json!({"messages": ["hello"]}),
        }),
    );
    let sampled_back = roundtrip(&sampled);
    assert!(sampled_back.body_sample.is_some());

    for sampling in [
        AuditSamplingDecision::Disabled,
        AuditSamplingDecision::Sampled,
        AuditSamplingDecision::NotSampled,
        AuditSamplingDecision::SuppressedByPolicy,
    ] {
        roundtrip(&sampling);
    }
    assert_eq!(
        serde_json::to_value(AuditSamplingDecision::SuppressedByPolicy).unwrap(),
        serde_json::json!("SuppressedByPolicy")
    );
    roundtrip(&ModelDispatchKind::Complete);
}

/// SDV for assembled context preserving every durable outcome.
/// # Brief
/// Round-trip a context containing OutcomeUnknown and Succeeded outcomes and
/// assert neither is dropped or reclassified; unknown results stay visible.
#[test]
fn sdv_assembled_context_preserves_unknown_outcomes() {
    let context = assembled();
    let back = roundtrip(&context);
    assert_eq!(back.call_outcomes.len(), 2);
    assert!(matches!(
        back.call_outcomes[0].1,
        ToolOutcome::OutcomeUnknown(_)
    ));
    assert!(matches!(back.call_outcomes[1].1, ToolOutcome::Succeeded(_)));
    assert_eq!(back.source_revision, Revision(7));
    assert_eq!(back.referenced_facts[0].as_str(), "fact-reply");

    let request = AssembleRequest {
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        binding: binding(),
        source_revision: Revision(7),
        input: "hello".to_owned(),
    };
    roundtrip(&request);
}

/// SDV for RunStore request, lease and page DTOs.
/// # Brief
/// Round-trip admission (new and existing Turn), takeover, lease, load,
/// history and both scans with their bounded pages.
#[test]
fn sdv_run_store_request_and_page_dtos() {
    let admit = AdmitRun {
        schema_version: 1,
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        operation_id: OperationId::from("admit-op"),
        expected_revision: None,
        binding: binding(),
        input: "hello".to_owned(),
        request_digest: digest(),
        initial_facts: vec![NewFact {
            fact_id: FactId::from("fact-1"),
            kind: FactKind::RunAdmitted,
            payload: DurableFact::RunAdmitted {
                binding: binding(),
                input: "hello".to_owned(),
            },
            payload_digest: digest(),
            occurred_at: ts(),
        }],
    };
    let admit_back = roundtrip(&admit);
    assert!(admit_back.expected_revision.is_none());
    assert_eq!(admit_back.initial_facts.len(), 1);
    let mut existing = admit.clone();
    existing.expected_revision = Some(Revision(2));
    roundtrip(&existing);

    let resume = ResumeRun {
        schema_version: 1,
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        operation_id: OperationId::from("resume-op"),
        expected_revision: Revision(7),
        binding_digest: digest(),
        subject_digest: digest(),
        request_digest: digest(),
    };
    roundtrip(&resume);

    let lease = RunLease {
        handle: RunHandle {
            schema_version: 1,
            turn_id: TurnId::from("turn-1"),
            run_id: RunId::from("run-1"),
            accepted_revision: 3,
        },
        fencing_token: FencingToken(4),
        binding: binding(),
    };
    let lease_back = roundtrip(&lease);
    assert_eq!(lease_back.fencing_token, FencingToken(4));
    assert_eq!(lease_back.handle.accepted_revision, 3);

    roundtrip(&LoadRun {
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
    });
    let query = HistoryQuery {
        turn_id: TurnId::from("turn-1"),
        run_id: Some(RunId::from("run-1")),
        after_commit_seq: Some(CommitSeq(5)),
        limit: 10,
    };
    roundtrip(&query);

    let envelope = FactEnvelope {
        schema_version: 1,
        fact_id: FactId::from("fact-1"),
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        call_id: None,
        commit_seq: CommitSeq(6),
        operation_id: OperationId::from("op-1"),
        occurred_at: ts(),
        payload_digest: digest(),
        fact: DurableFact::RunTerminal {
            terminal: RunTerminal::Completed,
        },
    };
    let page = HistoryPage {
        facts: vec![envelope.clone()],
        next: Some(CommitSeq(6)),
    };
    let page_back = roundtrip(&page);
    assert_eq!(page_back.facts[0].commit_seq, CommitSeq(6));

    roundtrip(&RecoveryScan {
        after: Some(RunId::from("run-0")),
        limit: 10,
    });
    roundtrip(&PublishScan {
        turn_id: TurnId::from("turn-1"),
        after: Some(CommitSeq(5)),
        limit: 10,
    });
    let batch = PublishBatch {
        facts: vec![envelope],
        next: None,
    };
    let batch_back = roundtrip(&batch);
    assert!(batch_back.next.is_none());
}

/// SDV for the restricted grant mirror write and its durable confirmation.
/// # Brief
/// Round-trip the mirror write carrying the original decision request and
/// decision; the receipt returns the post-commit turn revision for re-read.
#[test]
fn sdv_grant_mirror_write_and_receipt() {
    let write = GrantMirrorWrite {
        decision_request: decision_request(),
        decision: PolicyDecision::Allow(grant()),
        operation_id: OperationId::from("mirror-op"),
        request_digest: digest(),
    };
    let back = roundtrip(&write);
    assert_eq!(back.operation_id.as_str(), "mirror-op");
    assert!(matches!(back.decision, PolicyDecision::Allow(_)));

    let receipt = GrantMirrorReceipt {
        operation_id: OperationId::from("mirror-op"),
        turn_revision: Revision(8),
        mirror_digest: digest(),
    };
    let receipt_back = roundtrip(&receipt);
    assert_eq!(receipt_back.turn_revision, Revision(8));
}
