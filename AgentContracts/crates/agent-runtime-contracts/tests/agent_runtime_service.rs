//! 验证 Runtime 服务槽能把接口作为 trait 对象发布，并转发到实现方。

use agent_runtime_contracts::execution_and_scheduling::{
    AbortReceipt, AgentError, AgentId, AgentOptions, AgentSnapshot, Prompt, RunAgentReceipt,
    RunAgentRequest, RuntimeLifecycle, ShutdownMode, SubmissionId, SubmissionOutcome,
    SubmissionReport,
};
use agent_runtime_contracts::services::execution_and_scheduling::{
    AgentRuntimeApi, AgentRuntimeService,
};
use core_contracts::SessionId;

struct RecordingRuntime;

impl AgentRuntimeApi for RecordingRuntime {
    fn run_agent<'a>(
        &'a self,
        _request: RunAgentRequest,
    ) -> futures_util::future::BoxFuture<'a, Result<RunAgentReceipt, AgentError>> {
        Box::pin(async { Err(AgentError::SessionNotFound) })
    }
    fn wait_submission<'a>(
        &'a self,
        _session_id: &'a SessionId,
        submission_id: &'a SubmissionId,
    ) -> futures_util::future::BoxFuture<'a, Result<SubmissionReport, AgentError>> {
        Box::pin(async move {
            Ok(SubmissionReport {
                submission_id: submission_id.clone(),
                run_id: None,
                outcome: SubmissionOutcome::CancelledBeforeStart,
                abort_requested: false,
                errors: Vec::new(),
            })
        })
    }
    fn status(&self, _session_id: &SessionId) -> Result<AgentSnapshot, AgentError> {
        Err(AgentError::NotFound)
    }
    fn list(&self) -> Result<Vec<AgentSnapshot>, AgentError> {
        Ok(Vec::new())
    }
    fn abort<'a>(
        &'a self,
        _session_id: &'a SessionId,
    ) -> futures_util::future::BoxFuture<'a, Result<AbortReceipt, AgentError>> {
        Box::pin(async { Err(AgentError::NotFound) })
    }
    fn dispose<'a>(
        &'a self,
        _session_id: &'a SessionId,
    ) -> futures_util::future::BoxFuture<'a, Result<(), AgentError>> {
        Box::pin(async { Ok(()) })
    }
    fn shutdown<'a>(
        &'a self,
        _mode: ShutdownMode,
    ) -> futures_util::future::BoxFuture<'a, Result<(), AgentError>> {
        Box::pin(async { Ok(()) })
    }
    fn lifecycle(&self) -> RuntimeLifecycle {
        RuntimeLifecycle::Open
    }
}

#[tokio::test]
async fn service_slot_holds_the_api_as_a_trait_object() {
    let service = AgentRuntimeService {
        api: Box::new(RecordingRuntime),
    };
    assert_eq!(service.api.lifecycle(), RuntimeLifecycle::Open);
    assert!(service.api.list().unwrap().is_empty());
    let session = SessionId::from("missing");
    let request = RunAgentRequest::new(
        session.clone(),
        Prompt::text("hello"),
        AgentOptions::new(AgentId::from("agent"), "assistant"),
    );
    assert_eq!(
        service.api.run_agent(request).await,
        Err(AgentError::SessionNotFound)
    );
    assert_eq!(service.api.abort(&session).await, Err(AgentError::NotFound));
    let submission = SubmissionId::from("submission-1");
    let report = service.api.wait_submission(&session, &submission).await;
    assert_eq!(
        report,
        Ok(SubmissionReport {
            submission_id: submission,
            run_id: None,
            outcome: SubmissionOutcome::CancelledBeforeStart,
            abort_requested: false,
            errors: Vec::new(),
        })
    );
}

#[test]
fn service_slot_keeps_its_stable_directory_name() {
    use cordis_rs::Service;
    assert_eq!(AgentRuntimeService::NAME, "agent_runtime");
}
