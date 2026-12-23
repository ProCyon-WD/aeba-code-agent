use core_contracts::{
    ModelFailure, ModelFailureCause, ModelFailureDetail, ModelFailureDiagnostics,
    ModelFailureStage, structured_model::CallFailure,
};

#[test]
fn truncation_codes_survive_conversion_without_disclosing_provider_data() {
    use ModelFailureCause::*;
    for (cause, code) in [
        (ConnectionReset, "connection_reset"),
        (ConnectionAborted, "connection_aborted"),
        (BrokenPipe, "broken_pipe"),
        (UnexpectedEof, "unexpected_eof"),
        (TlsMissingCloseNotify, "tls_missing_close_notify"),
        (BodyReadFailed, "response_body_read_failed"),
        (MissingSseTerminal, "missing_sse_terminal"),
        (MissingFinishReason, "missing_finish_reason"),
        (MissingUsage, "missing_usage"),
        (MissingBody, "missing_body"),
        (InternalStreamEnded, "internal_stream_ended"),
    ] {
        let d = ModelFailureDiagnostics {
            cause: Some(cause),
            request_id: Some(123),
            attempt: std::num::NonZeroU32::new(2),
            ..Default::default()
        };
        let failure = ModelFailure::from_detail(ModelFailureDetail::Truncated)
            .with_upstream_status(200)
            .with_diagnostics(d);
        let mut call = CallFailure::from(failure);
        call.raw_error = Some("private".into());
        call.upstream_error_code = Some("private".into());
        assert_eq!(call.error_code.as_deref(), Some(code));
        assert_eq!(call.public_http_status(), 502);
        let public = call.to_public_error();
        assert_ne!(public.message, "模型调用失败");
        assert!(!public.message.contains("private"));
        assert_eq!(
            serde_json::to_value(&public).unwrap(),
            serde_json::json!({"code":code,"status":200,"message":public.message})
        );
        let kernel = call.into_kernel_failure();
        assert_eq!(kernel.public_code(), code);
        assert_eq!(kernel.diagnostics(), Some(&d));
        assert_eq!(kernel.public_http_status(), 502);
        assert_eq!(kernel.detail(), Some(ModelFailureDetail::Truncated));
        assert_eq!(kernel.category, core_contracts::ErrorCategory::Unavailable);
    }
}

#[test]
fn missing_or_unrelated_evidence_does_not_change_classification() {
    let truncated = ModelFailure::from_detail(ModelFailureDetail::Truncated);
    assert_eq!(truncated.public_code(), "truncated");
    assert_eq!(
        truncated
            .with_diagnostics(ModelFailureDiagnostics::default())
            .public_code(),
        "truncated"
    );
    let d = ModelFailureDiagnostics {
        stage: Some(ModelFailureStage::ResponseBody),
        cause: Some(ModelFailureCause::ConnectionReset),
        ..Default::default()
    };
    for (detail, code) in [
        (
            ModelFailureDetail::ContextWindowExceeded,
            "context_window_exceeded",
        ),
        (
            ModelFailureDetail::RequestPayloadTooLarge,
            "request_payload_too_large",
        ),
    ] {
        let f = ModelFailure::from_detail(detail)
            .with_diagnostics(d)
            .with_upstream_status(500);
        assert_eq!(f.public_code(), code);
        assert_eq!(
            (f.to_public_error().status, f.public_http_status()),
            (Some(500), 413)
        );
    }
}
