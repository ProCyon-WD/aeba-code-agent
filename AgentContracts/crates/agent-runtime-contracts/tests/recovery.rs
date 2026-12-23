use agent_runtime_contracts::execution_and_scheduling::{RecoveryOperation, RecoveryReceipt};
use serde_json::json;

#[test]
fn recovery_round_trips_scoped_operations_and_rejects_unscoped_writes() {
    let key = json!({"session_id":"session", "submission_id":"input", "attempt":1});
    for operation in [
        json!({"op":"checkpoint","key":key,"phase":"queued"}),
        json!({"op":"checkpoint","key":key,"phase":"running","run_id":"run"}),
        json!({"op":"claim","key":key}),
        json!({"op":"reconcile","key":key,"run_id":"run","call_id":"tool","evidence":"unknown"}),
    ] {
        let typed: RecoveryOperation = serde_json::from_value(operation.clone()).unwrap();
        assert_eq!(serde_json::to_value(typed).unwrap(), operation);
    }
    for invalid in [
        json!({"op":"claim","key":{"session_id":"s","submission_id":"i"}}),
        json!({"op":"reconcile","key":key,"call_id":"tool","evidence":"completed"}),
        json!({"op":"checkpoint","key":key,"phase":"queued","prompt":"private"}),
    ] {
        assert!(serde_json::from_value::<RecoveryOperation>(invalid).is_err());
    }
}

#[test]
fn a_receipt_preserves_attempt_and_phase() {
    let receipt = json!({"key":{"session_id":"session","submission_id":"input","attempt":2},"phase":"needs_review"});
    let typed: RecoveryReceipt = serde_json::from_value(receipt.clone()).unwrap();
    assert_eq!(serde_json::to_value(typed).unwrap(), receipt);
}
