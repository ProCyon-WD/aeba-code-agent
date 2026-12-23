//! ITF-I16 契约的公开行为：服务槽名称、错误的固定句子、登记句柄与数值类型。

use cordis_rs::Service;
use observability_service_contracts::registry::{InstrumentKind, NumberType};
use observability_service_contracts::{
    CurrentValue, CurrentValueRegistrationService, ObserveError, Registration, RegistrationError,
    Revocable,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

struct Counting(Arc<AtomicUsize>);

impl Revocable for Counting {
    fn revoke(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    fn is_active(&self) -> bool {
        self.0.load(Ordering::SeqCst) == 0
    }
}

/// SDV for the service slot name
/// # Brief
/// Read the service name constant and compare it with the registered name.
#[test]
fn sdv_service_slot_uses_the_registered_name() {
    assert_eq!(
        "codeagent.observability.currentvalues",
        CurrentValueRegistrationService::NAME
    );
}

/// SDV for the registration error sentences
/// # Brief
/// Render every registration error and compare the fixed sentence.
#[test]
fn sdv_registration_errors_display_fixed_sentences() {
    let cases = [
        (
            RegistrationError::Closed,
            "current-value registration is closed",
        ),
        (
            RegistrationError::CallerUnavailable,
            "caller context has no fiber to own the registration",
        ),
        (
            RegistrationError::CallerClosing,
            "caller fiber is unloading and cannot own the registration",
        ),
        (
            RegistrationError::KindMismatch {
                metric: "obs.dropped",
                expected: InstrumentKind::Counter,
                requested: InstrumentKind::ObservableGauge,
            },
            "metric obs.dropped is registered as counter, not observable_gauge",
        ),
        (
            RegistrationError::UnknownDimension {
                metric: "obs.dropped",
                attribute: "transport",
            },
            "metric obs.dropped does not register dimension transport",
        ),
        (
            RegistrationError::Capacity,
            "current-value registration capacity is exhausted",
        ),
        (
            RegistrationError::Reentrant,
            "current-value registration is not allowed during collection",
        ),
    ];
    for (error, sentence) in cases {
        assert_eq!(sentence, error.to_string());
    }
}

/// SDV for the observe error sentences
/// # Brief
/// Render every observe error and compare the fixed sentence.
#[test]
fn sdv_observe_errors_display_fixed_sentences() {
    assert_eq!("registration is revoked", ObserveError::Revoked.to_string());
    assert_eq!(
        "metric expects i64 values, got u64",
        ObserveError::NumberTypeMismatch {
            expected: NumberType::I64,
            actual: NumberType::U64
        }
        .to_string()
    );
    assert_eq!(
        "metric expects 1 dimension values, got 0",
        ObserveError::DimensionCount {
            expected: 1,
            actual: 0
        }
        .to_string()
    );
    assert_eq!(
        "callback submitted more data points than allowed",
        ObserveError::TooManyPoints.to_string()
    );
}

/// SDV for the registration handle
/// # Brief
/// Drop a handle and count how often the wrapped registration is revoked.
#[test]
fn sdv_dropped_registration_is_revoked_once() {
    let revoked = Arc::new(AtomicUsize::new(0));
    {
        let registration = Registration::new(Arc::new(Counting(revoked.clone())));
        assert!(registration.is_active());
    }
    assert_eq!(1, revoked.load(Ordering::SeqCst));
}

/// SDV for the number type of a value
/// # Brief
/// Map every value variant to its registered number type.
#[test]
fn sdv_current_value_reports_its_number_type() {
    assert_eq!(NumberType::I64, CurrentValue::I64(1).number_type());
    assert_eq!(NumberType::U64, CurrentValue::U64(1).number_type());
    assert_eq!(NumberType::F64, CurrentValue::F64(1.0).number_type());
}
