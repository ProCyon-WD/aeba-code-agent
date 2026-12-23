use cordis_rs::{Event, Service};
use core_contracts::{ErrorCategory, ModelUsage, structured_model::StopReason};
use core_domain_events::{EventEnvelope, EventVisibility};
use model_access_contracts::{events::*, services::ThinkingNotifications};

// Construct each payload without a session field and check its exact Cordis signature.
fn check<E: Event<Args = EventEnvelope<P>, Output = ()>, P>(name: &str, _: P) {
    assert_eq!(E::NAME, name);
}

#[test]
fn model_notifications_use_the_envelope_for_session_identity() {
    check::<SessionRetryScheduledEvent, _>(
        "cac-llm/session.retry_scheduled",
        SessionRetryScheduled {
            model_request_id: "r1".into(),
            retry_number: 1,
            max_retries: 2,
            delay_ms: 500,
            error_category: ErrorCategory::RateLimited,
        },
    );
    check::<StreamingFallbackEvent, _>(
        "cac-llm/retry.streaming_fallback",
        StreamingFallback {
            model_request_id: "r1".into(),
            attempt_id: 2,
            recovery_mode: RecoveryMode::NonStreaming,
            reason: "gateway_returned_json".into(),
        },
    );
    check::<SessionModelResultReadyEvent, _>(
        "cac-llm/session.model_result_ready",
        SessionModelResultReady {
            model_request_id: "r1".into(),
            model_id: "m".into(),
            result: ModelCallResult::Succeeded {
                message_id: None,
                content: vec![],
                usage: ModelUsage::default(),
                stop_reason: StopReason::EndTurn,
            },
        },
    );
    check::<SessionModelRequestFailedEvent, _>(
        "cac-llm/session.request_failed",
        SessionModelRequestFailed {
            model_request_id: "r2".into(),
            attempt_count: 2,
            error_category: ErrorCategory::Timeout,
            error_message: "timeout".into(),
        },
    );
    check::<ThinkingChangedEvent, _>(
        "cac-llm/settings.thinking_changed",
        ThinkingChanged {
            thinking_enabled: true,
        },
    );
    assert_eq!(
        ThinkingNotifications::NAME,
        "codeagent.model.thinking-notifications"
    );
}

#[test]
fn queue_notifications_can_belong_to_a_workspace_without_a_session() {
    let status = QueueStatusChanged {
        model_request_id: "r3".into(),
        queue_count: 3,
        estimated_wait_seconds: 20,
    };
    check::<QueueStatusChangedEvent, _>("cac-llm-enterprise/queue.status_changed", status.clone());
    let event = EventEnvelope::new(
        "e",
        QueueStatusChangedEvent::NAME,
        "2026-12-16T00:00:00.000Z",
        status,
    )
    .with_workspace("D:/project");
    assert_eq!(event.workspace.as_deref(), Some("D:/project"));
    assert_eq!(event.session_id, None);
}

#[test]
fn only_model_notifications_with_sdk_projections_are_public() {
    use EventVisibility::{Internal, Public};
    assert_eq!(SessionRetryScheduledEvent::VISIBILITY, Public);
    assert_eq!(StreamingFallbackEvent::VISIBILITY, Public);
    assert_eq!(SessionModelResultReadyEvent::VISIBILITY, Public);
    assert_eq!(SessionModelRequestFailedEvent::VISIBILITY, Internal);
    assert_eq!(QueueStatusChangedEvent::VISIBILITY, Internal);
    assert_eq!(ThinkingChangedEvent::VISIBILITY, Internal);
}
