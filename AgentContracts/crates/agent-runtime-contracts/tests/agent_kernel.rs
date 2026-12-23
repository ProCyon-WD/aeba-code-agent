use agent_runtime_contracts::agent_kernel::{
    AgentKernelLoopFactoryService, AgentKernelRuntimeService, AgentRuntime, CancelRunRequest,
    CloseRunRequest, ControlAccepted, DeltaKind, LoopFactory, RecoveryBatch, RecoveryScanRequest,
    ResumeRunRequest, RunHandle, RunSnapshot, RunState, RunSubscription, RunTerminal, RuntimeDelta,
    RuntimeSignal, StartRunRequest, SteerAccepted, SteerIntent, SteerRunRequest,
};
use cordis_rs::Service;
use core_contracts::agent_kernel::{
    Digest, DigestAlgorithm, KernelError, KernelErrorCode, ModelBinding, RunBinding, RunLimits,
    SubjectRef,
};
use core_contracts::{ModelRef, SubjectId, TurnId};
use futures_util::{future::BoxFuture, stream::BoxStream};

struct ContractProbe;

fn not_ready() -> KernelError {
    KernelError::new(KernelErrorCode::NotReady, "contract probe")
}

impl LoopFactory for ContractProbe {
    fn start<'a>(
        &'a self,
        _request: StartRunRequest,
    ) -> BoxFuture<'a, Result<RunHandle, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }

    fn resume<'a>(
        &'a self,
        _request: ResumeRunRequest,
    ) -> BoxFuture<'a, Result<RunHandle, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }

    fn recover<'a>(
        &'a self,
        _request: RecoveryScanRequest,
    ) -> BoxFuture<'a, Result<RecoveryBatch, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
}

impl AgentRuntime for ContractProbe {
    fn snapshot<'a>(
        &'a self,
        _run_id: core_contracts::agent_kernel::RunId,
    ) -> BoxFuture<'a, Result<RunSnapshot, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }

    fn cancel<'a>(
        &'a self,
        _request: CancelRunRequest,
    ) -> BoxFuture<'a, Result<ControlAccepted, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }

    fn steer<'a>(
        &'a self,
        _request: SteerRunRequest,
    ) -> BoxFuture<'a, Result<SteerAccepted, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }

    fn subscribe<'a>(
        &'a self,
        _request: RunSubscription,
    ) -> BoxStream<'a, Result<RuntimeSignal, KernelError>> {
        Box::pin(futures_util::stream::empty())
    }

    fn close<'a>(
        &'a self,
        _request: CloseRunRequest,
    ) -> BoxFuture<'a, Result<ControlAccepted, KernelError>> {
        Box::pin(async { Err(not_ready()) })
    }
}

fn sample_start_request() -> StartRunRequest {
    let digest = Digest::new(DigestAlgorithm::Sha256, "0".repeat(64)).unwrap();
    StartRunRequest {
        schema_version: 1,
        operation_id: "operation".into(),
        turn_id: TurnId::from("turn"),
        input: "hello".to_owned(),
        binding: RunBinding {
            schema_version: 1,
            subject: SubjectRef {
                subject_kind: "user".to_owned(),
                subject_id: SubjectId::from("subject"),
            },
            subject_digest: digest.clone(),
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
            tool_catalog_digest: digest.clone(),
            policy_generation: 1,
            policy_digest: digest.clone(),
            permission_boundary_digest: digest.clone(),
            config_snapshot_digest: digest,
            limits: RunLimits {
                max_turns: Some(8),
                max_total_tokens: Some(1_000),
                total_time_ms: Some(5_000),
            },
        },
    }
}

#[tokio::test]
async fn sdv_agent_kernel_services_are_object_safe_and_versioned() {
    let factory: Box<dyn LoopFactory> = Box::new(ContractProbe);
    let factory_service = AgentKernelLoopFactoryService { api: factory };
    assert_eq!(
        AgentKernelLoopFactoryService::NAME,
        "agent_kernel.loop_factory.v1"
    );
    let error = factory_service
        .api
        .start(sample_start_request())
        .await
        .unwrap_err();
    assert_eq!(error.code, KernelErrorCode::NotReady);

    let runtime: Box<dyn AgentRuntime> = Box::new(ContractProbe);
    let runtime_service = AgentKernelRuntimeService { api: runtime };
    assert_eq!(AgentKernelRuntimeService::NAME, "agent_kernel.runtime.v1");
    let error = runtime_service
        .api
        .snapshot("run".into())
        .await
        .unwrap_err();
    assert_eq!(error.code, KernelErrorCode::NotReady);
    let error = runtime_service
        .api
        .steer(SteerRunRequest {
            turn_id: TurnId::from("turn"),
            operation_id: "steer".into(),
            input: "redirect".to_owned(),
            intent: SteerIntent::Redirect,
        })
        .await
        .unwrap_err();
    assert_eq!(error.code, KernelErrorCode::NotReady);
}

#[test]
fn sdv_agent_kernel_dto_carries_input_terminal_state_and_online_delta() {
    let request = sample_start_request();
    assert_eq!(request.input, "hello");
    let handle = RunHandle {
        schema_version: 1,
        turn_id: request.turn_id.clone(),
        run_id: "run".into(),
        accepted_revision: 1,
    };
    let snapshot = RunSnapshot {
        handle,
        binding: request.binding,
        revision: 1,
        state: RunState::Terminated(RunTerminal::Completed),
    };
    assert!(matches!(
        snapshot.state,
        RunState::Terminated(RunTerminal::Completed)
    ));

    let signal = RuntimeSignal::Delta(RuntimeDelta {
        run_id: "run".into(),
        attempt_id: "attempt".into(),
        segment_id: "segment".into(),
        segment_seq: 7,
        kind: DeltaKind::Text,
        payload: "chunk".to_owned(),
    });
    let encoded = serde_json::to_string(&signal).unwrap();
    let decoded: RuntimeSignal = serde_json::from_str(&encoded).unwrap();
    match decoded {
        RuntimeSignal::Delta(delta) => {
            assert_eq!(delta.run_id.as_str(), "run");
            assert_eq!(delta.attempt_id.as_str(), "attempt");
            assert_eq!(delta.segment_id.as_str(), "segment");
            assert_eq!(delta.segment_seq, 7);
            assert_eq!(delta.kind, DeltaKind::Text);
            assert_eq!(delta.payload, "chunk");
        }
        other => panic!("expected online delta, got {other:?}"),
    }
}
