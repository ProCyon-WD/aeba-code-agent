use core_contracts::agent_kernel::{
    ContractDescriptor, Digest, DigestAlgorithm, KernelErrorCode, ModelBinding, RunBinding, RunId,
    RunLimits, SchemaSupport, SubjectRef, validate_kernel_id,
};
use core_contracts::{ModelRef, SubjectId};
use std::collections::BTreeSet;

fn descriptor(service_name: &str, min_minor: u32, max_minor: u32) -> ContractDescriptor {
    ContractDescriptor {
        schema_version: 1,
        service_name: service_name.to_owned(),
        contract_major: 1,
        min_minor,
        max_minor,
        supported_schemas: vec![SchemaSupport {
            schema_name: "kernel.run".to_owned(),
            schema_versions: vec![1, 2],
        }],
    }
}

#[test]
fn sdv_kernel_id_validation_rejects_invalid_values() {
    let run_id = RunId::from("run-01");
    assert!(validate_kernel_id(run_id.as_str()).is_ok());
    assert_eq!(run_id.as_str(), "run-01");
    for invalid in [
        "".to_owned(),
        "a".repeat(129),
        "run
01"
        .to_owned(),
    ] {
        let error = validate_kernel_id(&invalid).unwrap_err();
        assert_eq!(error.code, KernelErrorCode::InvalidInput);
    }
}

#[test]
fn sdv_digest_uses_lowercase_sha256_hex() {
    let valid = "0".repeat(64);
    let digest = Digest::new(DigestAlgorithm::Sha256Rfc8785, valid.clone()).unwrap();
    assert_eq!(digest.value, valid);
    let wire = serde_json::to_value(digest).unwrap();
    assert_eq!(wire["algorithm"], "sha256-rfc8785");
    assert_eq!(wire["value"], valid);

    for invalid in ["A".repeat(64), "0".repeat(63), "g".repeat(64)] {
        let error = Digest::new(DigestAlgorithm::Sha256Rfc8785, invalid).unwrap_err();
        assert_eq!(error.code, KernelErrorCode::InvalidInput);
    }
}

#[test]
fn sdv_run_limits_require_a_finite_bound() {
    let by_turns = RunLimits {
        max_turns: Some(8),
        max_total_tokens: None,
        total_time_ms: None,
    };
    let by_time = RunLimits {
        max_turns: None,
        max_total_tokens: None,
        total_time_ms: Some(5_000),
    };
    assert!(by_turns.validate().is_ok());
    assert!(by_time.validate().is_ok());

    let unlimited = RunLimits {
        max_turns: None,
        max_total_tokens: Some(1_000),
        total_time_ms: None,
    };
    assert_eq!(
        unlimited.validate().unwrap_err().code,
        KernelErrorCode::InvalidRunLimits
    );
    for zero in [
        RunLimits {
            max_turns: Some(0),
            max_total_tokens: None,
            total_time_ms: Some(5_000),
        },
        RunLimits {
            max_turns: Some(8),
            max_total_tokens: Some(0),
            total_time_ms: None,
        },
        RunLimits {
            max_turns: None,
            max_total_tokens: None,
            total_time_ms: Some(0),
        },
    ] {
        assert_eq!(
            zero.validate().unwrap_err().code,
            KernelErrorCode::InvalidRunLimits
        );
    }
}

#[test]
fn sdv_contract_negotiation_selects_highest_common_closure() {
    let mut provider = descriptor("agent_kernel.run_store.v1", 1, 3);
    provider.supported_schemas[0].schema_versions = vec![2, 3, 4];
    let mut consumer = descriptor("agent_kernel.run_store.v1", 2, 4);
    consumer.supported_schemas[0].schema_versions = vec![3, 2, 1];
    let negotiated = consumer.negotiate(&provider).unwrap();
    assert_eq!(negotiated.contract_minor, 3);
    assert_eq!(negotiated.selected_schemas.len(), 1);
    let schema = negotiated.selected_schemas.first().unwrap();
    assert_eq!(schema.schema_name, "kernel.run");
    assert_eq!(schema.schema_versions, vec![3]);
}

#[test]
fn sdv_contract_negotiation_rejects_identity_mismatch() {
    let provider = descriptor("agent_kernel.run_store.v1", 1, 3);
    let wrong_name = descriptor("agent_kernel.other.v1", 1, 3);
    assert_eq!(
        wrong_name.negotiate(&provider).unwrap_err().code,
        KernelErrorCode::IncompatibleService
    );

    let mut wrong_major = descriptor("agent_kernel.run_store.v2", 1, 3);
    wrong_major.contract_major = 2;
    assert_eq!(
        wrong_major.negotiate(&provider).unwrap_err().code,
        KernelErrorCode::IncompatibleService
    );
}

#[test]
fn sdv_contract_negotiation_rejects_empty_minor_or_schema() {
    let provider = descriptor("agent_kernel.run_store.v1", 1, 1);
    let no_minor = descriptor("agent_kernel.run_store.v1", 2, 4);
    assert_eq!(
        no_minor.negotiate(&provider).unwrap_err().code,
        KernelErrorCode::NoCompatibleMinor
    );

    let provider = descriptor("agent_kernel.run_store.v1", 1, 3);
    let mut no_schema = descriptor("agent_kernel.run_store.v1", 1, 3);
    no_schema.supported_schemas[0].schema_versions = vec![3];
    assert_eq!(
        no_schema.negotiate(&provider).unwrap_err().code,
        KernelErrorCode::NoCompatibleSchema
    );
}

#[test]
fn sdv_service_suffix_must_match_declared_major() {
    let malformed = descriptor("agent_kernel.run_store.v2", 1, 3);
    assert_eq!(
        malformed.validate().unwrap_err().code,
        KernelErrorCode::InvalidInput
    );
}

fn digest() -> Digest {
    Digest::new(DigestAlgorithm::Sha256, "0".repeat(64)).unwrap()
}

fn valid_binding() -> RunBinding {
    RunBinding {
        schema_version: 1,
        subject: SubjectRef {
            subject_kind: "user".to_owned(),
            subject_id: SubjectId::from("subject"),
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
        policy_generation: 1,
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

#[test]
fn sdv_run_binding_rejects_bad_schema_subject_model_and_each_digest() {
    assert!(valid_binding().validate().is_ok());

    let mut bad_schema = valid_binding();
    bad_schema.schema_version = 0;
    assert_eq!(
        bad_schema.validate().unwrap_err().code,
        KernelErrorCode::InvalidInput
    );

    let mut bad_subject = valid_binding();
    bad_subject.subject.subject_id = SubjectId::from("");
    assert_eq!(
        bad_subject.validate().unwrap_err().code,
        KernelErrorCode::InvalidInput
    );

    let mut bad_model = valid_binding();
    bad_model.model.logical.model_id.clear();
    assert_eq!(
        bad_model.validate().unwrap_err().code,
        KernelErrorCode::InvalidInput
    );

    let mut nested_cases = Vec::new();
    let mut bad_subject_kind = valid_binding();
    bad_subject_kind.subject.subject_kind.clear();
    nested_cases.push(bad_subject_kind);
    let mut bad_resolved_model = valid_binding();
    bad_resolved_model.model.resolved.model_id.clear();
    nested_cases.push(bad_resolved_model);
    let mut bad_logical_provider = valid_binding();
    bad_logical_provider.model.logical.provider_id = Some(String::new());
    nested_cases.push(bad_logical_provider);
    let mut bad_resolved_provider = valid_binding();
    bad_resolved_provider.model.resolved.provider_id = Some(String::new());
    nested_cases.push(bad_resolved_provider);
    for binding in nested_cases {
        assert_eq!(
            binding.validate().unwrap_err().code,
            KernelErrorCode::InvalidInput
        );
    }

    let mut bad_limits = valid_binding();
    bad_limits.limits.max_turns = None;
    bad_limits.limits.total_time_ms = None;
    assert_eq!(
        bad_limits.validate().unwrap_err().code,
        KernelErrorCode::InvalidRunLimits
    );

    let invalid = Digest {
        algorithm: DigestAlgorithm::Sha256,
        value: "not-hex".to_owned(),
    };
    let mut cases = Vec::new();
    let mut subject = valid_binding();
    subject.subject_digest = invalid.clone();
    cases.push(subject);
    let mut tools = valid_binding();
    tools.tool_catalog_digest = invalid.clone();
    cases.push(tools);
    let mut policy = valid_binding();
    policy.policy_digest = invalid.clone();
    cases.push(policy);
    let mut permission = valid_binding();
    permission.permission_boundary_digest = invalid.clone();
    cases.push(permission);
    let mut config = valid_binding();
    config.config_snapshot_digest = invalid;
    cases.push(config);

    for binding in cases {
        assert_eq!(
            binding.validate().unwrap_err().code,
            KernelErrorCode::InvalidInput
        );
    }
}

fn expected_error_wire(code: KernelErrorCode) -> &'static str {
    match code {
        KernelErrorCode::InvalidInput => "invalid_input",
        KernelErrorCode::InvalidRunLimits => "invalid_run_limits",
        KernelErrorCode::IncompatibleService => "incompatible_service",
        KernelErrorCode::NoCompatibleMinor => "no_compatible_minor",
        KernelErrorCode::NoCompatibleSchema => "no_compatible_schema",
        KernelErrorCode::SchemaUnsupported => "schema_unsupported",
        KernelErrorCode::NotReady => "not_ready",
        KernelErrorCode::StaleRun => "stale_run",
        KernelErrorCode::RevisionConflict => "revision_conflict",
        KernelErrorCode::IdempotencyConflict => "idempotency_conflict",
        KernelErrorCode::CommitUnknown => "commit_unknown",
        KernelErrorCode::CallAlreadyDispatched => "call_already_dispatched",
        KernelErrorCode::ArgumentsChanged => "arguments_changed",
        KernelErrorCode::BindingChanged => "binding_changed",
        KernelErrorCode::RunBindingChanged => "run_binding_changed",
        KernelErrorCode::SubjectChanged => "subject_changed",
        KernelErrorCode::CallNotApproved => "call_not_approved",
        KernelErrorCode::GrantNotFound => "grant_not_found",
        KernelErrorCode::GrantNotEligible => "grant_not_eligible",
        KernelErrorCode::GrantExpired => "grant_expired",
        KernelErrorCode::GrantRevoked => "grant_revoked",
        KernelErrorCode::GrantConsumed => "grant_consumed",
        KernelErrorCode::PermitInvalid => "permit_invalid",
        KernelErrorCode::PermitConsumed => "permit_consumed",
        KernelErrorCode::ApprovalPending => "approval_pending",
        KernelErrorCode::ApprovalDenied => "approval_denied",
        KernelErrorCode::ApprovalUnavailable => "approval_unavailable",
        KernelErrorCode::PolicyUnavailable => "policy_unavailable",
        KernelErrorCode::ModelRequestChanged => "model_request_changed",
        KernelErrorCode::BarrierUnsatisfied => "barrier_unsatisfied",
        KernelErrorCode::BarrierNeedsReconciliation => "barrier_needs_reconciliation",
        KernelErrorCode::ContextContractViolation => "context_contract_violation",
        KernelErrorCode::ReceiptUnavailable => "receipt_unavailable",
        KernelErrorCode::JournalUnavailable => "journal_unavailable",
        KernelErrorCode::AuditUnavailable => "audit_unavailable",
        KernelErrorCode::PublishKeyConflict => "publish_key_conflict",
        KernelErrorCode::PublishWindowExpired => "publish_window_expired",
        KernelErrorCode::PublicationFiltered => "publication_filtered",
        KernelErrorCode::RunNotFound => "run_not_found",
        KernelErrorCode::RunTerminated => "run_terminated",
        KernelErrorCode::Unavailable => "unavailable",
        KernelErrorCode::ResourceExhausted => "resource_exhausted",
        KernelErrorCode::BudgetExceeded => "budget_exceeded",
        KernelErrorCode::QueueFull => "queue_full",
        KernelErrorCode::DeadlineExceeded => "deadline_exceeded",
        KernelErrorCode::Cancelled => "cancelled",
        KernelErrorCode::Internal => "internal",
    }
}

#[test]
fn sdv_every_kernel_error_code_has_a_unique_stable_serialization() {
    assert_eq!(KernelErrorCode::ALL.len(), 47);
    let mut encoded = BTreeSet::new();
    for code in KernelErrorCode::ALL {
        let expected = format!("\"{}\"", expected_error_wire(*code));
        let wire = serde_json::to_string(code).unwrap();
        assert_eq!(wire, expected);
        assert!(encoded.insert(wire.clone()));
        let decoded: KernelErrorCode = serde_json::from_str(&wire).unwrap();
        assert_eq!(*code, decoded);
    }
    assert_eq!(encoded.len(), 47);
}
