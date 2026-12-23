//! SDV tests for the shared durable fact, gate, permit and outcome contracts
//! of core-contracts::agent_kernel, verified through the public interface.

use core_contracts::agent_kernel::{
    ApprovalRef, ApprovalResolution, BarrierFailure, BarrierReceipt, BarrierRequest,
    CancellationData, CommitFacts, CommitReceipt, CommitSeq, DenialData, DenialFact, DenialReason,
    Digest, DigestAlgorithm, DurableFact, ExecutionGateRecord, ExecutionGrant, ExecutionPermit,
    FactEnvelope, FactId, FactKind, FencingToken, GrantId, GrantKind, GrantState,
    LocalOutcomeEvidence, ModelBlock, NewFact, OpenExecutionGate, OperationId, OutcomeResolved,
    PermitId, PublicationGap, PublicationGapReason, RecoveryDecision, ResolvedToolOutcome,
    Revision, RunBinding, RunId, RunLimits, RunTerminal, SubjectRef, Timestamp, ToolFailureData,
    ToolOutcome, ToolOutcomeFact, ToolResultData, UnknownOutcomeData, UsageSnapshot,
};
use core_contracts::{ApprovalId, ModelRef, SubjectId, TurnId};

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
        model: ModelBindingFixture::binding(),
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

struct ModelBindingFixture;

impl ModelBindingFixture {
    fn binding() -> core_contracts::agent_kernel::ModelBinding {
        core_contracts::agent_kernel::ModelBinding {
            logical: ModelRef {
                provider_id: None,
                model_id: "logical".to_owned(),
            },
            resolved: ModelRef {
                provider_id: Some("provider".to_owned()),
                model_id: "resolved".to_owned(),
            },
        }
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
        kind: GrantKind::Once,
        issued_at: ts(),
        expires_at: Some(Timestamp("2026-12-12T01:00:00.000Z".to_owned())),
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

fn unknown_outcome() -> ToolOutcome {
    ToolOutcome::OutcomeUnknown(UnknownOutcomeData {
        reason: "receipt_unavailable".to_owned(),
        discovered_at: ts(),
        receipt_queryable: true,
    })
}

/// SDV for ToolOutcome's five durable states.
/// # Brief
/// Build each variant, lock the five wire discriminants as literals and
/// round-trip every variant through JSON.
#[test]
fn sdv_tool_outcome_covers_exactly_five_durable_states() {
    let outcomes = [
        ToolOutcome::Succeeded(ToolResultData {
            content: serde_json::json!({"ok": true}),
        }),
        ToolOutcome::Failed(ToolFailureData {
            error_kind: "io".to_owned(),
            message: "disk full".to_owned(),
        }),
        ToolOutcome::Denied(DenialData {
            reason: DenialReason::Rejected,
            message: "policy".to_owned(),
        }),
        ToolOutcome::Cancelled(CancellationData {
            reason: "user_abort".to_owned(),
        }),
        unknown_outcome(),
    ];
    let mut tags = Vec::new();
    for outcome in &outcomes {
        let wire = serde_json::to_value(outcome).unwrap();
        let object = wire.as_object().unwrap();
        assert_eq!(object.len(), 1);
        tags.push(object.keys().next().unwrap().clone());
        roundtrip(outcome);
    }
    assert_eq!(
        tags,
        vec![
            "succeeded",
            "failed",
            "denied",
            "cancelled",
            "outcome_unknown"
        ]
    );
}

/// SDV for ExecutionGrant/ExecutionPermit durable binding.
/// # Brief
/// Round-trip both records and assert the gate revision, commit sequence,
/// fence and once-only kind survive with literal values.
#[test]
fn sdv_grant_and_permit_roundtrip_keep_gate_binding() {
    let grant_back = roundtrip(&grant());
    assert_eq!(grant_back.kind, GrantKind::Once);
    assert_eq!(grant_back.policy_generation, 3);
    let wire = serde_json::to_value(&grant_back).unwrap();
    assert_eq!(wire["kind"], "once");
    assert_eq!(wire["schema_version"], 1);

    let permit_back = roundtrip(&permit());
    assert_eq!(permit_back.gate_revision, Revision(7));
    assert_eq!(permit_back.gate_commit_seq, CommitSeq(12));
    assert_eq!(permit_back.fencing_token, FencingToken(4));
    assert_eq!(permit_back.grant_id.as_str(), "grant-1");
    assert_eq!(permit_back.args_digest, digest_a());
}

/// SDV for BarrierRequest carrying per-call result_digest evidence.
/// # Brief
/// Submit two locally returned results with distinct digests and optional
/// permit/receipt evidence; assert the wire keeps each result_digest and the
/// receipt returns per-call commit sequences and digests.
#[test]
fn sdv_barrier_request_carries_result_digest_per_call() {
    let request = BarrierRequest {
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        fencing_token: FencingToken(4),
        expected_revision: Revision(7),
        binding_digest: digest(),
        reply_fact_id: Some(FactId::from("fact-reply")),
        locally_returned: vec![
            LocalOutcomeEvidence {
                call_id: "call-1".into(),
                result_digest: digest_a(),
                permit_id: Some(PermitId::from("permit-1")),
                receipt_digest: Some(digest()),
            },
            LocalOutcomeEvidence {
                call_id: "call-2".into(),
                result_digest: digest(),
                permit_id: None,
                receipt_digest: None,
            },
        ],
    };
    let back = roundtrip(&request);
    assert_eq!(back.locally_returned.len(), 2);
    let wire = serde_json::to_value(&back).unwrap();
    assert_eq!(
        wire["locally_returned"][0]["result_digest"]["value"],
        "a".repeat(64)
    );
    assert_eq!(
        wire["locally_returned"][1]["result_digest"]["value"],
        "0".repeat(64)
    );
    assert!(wire["locally_returned"][1]["permit_id"].is_null());

    let receipt = BarrierReceipt {
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        reply_fact_id: Some(FactId::from("fact-reply")),
        revision: Revision(7),
        binding_digest: digest(),
        outcome_commit_seqs: vec![
            ("call-1".into(), CommitSeq(11)),
            ("call-2".into(), CommitSeq(12)),
        ],
        outcome_digests: vec![("call-1".into(), digest_a()), ("call-2".into(), digest())],
    };
    let receipt_back = roundtrip(&receipt);
    assert_eq!(receipt_back.outcome_commit_seqs[1].1, CommitSeq(12));
    assert_eq!(receipt_back.outcome_digests[0].1, digest_a());
}

/// SDV for OpenExecutionGate and ExecutionGateRecord.
/// # Brief
/// Round-trip the gate request and the durable gate record, keeping the
/// permit, operation identity and request digest intact.
#[test]
fn sdv_gate_request_and_record_roundtrip() {
    let request = OpenExecutionGate {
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
    };
    let back = roundtrip(&request);
    assert_eq!(back.expected_revision, Revision(7));
    assert_eq!(back.operation_id.as_str(), "gate-op-1");

    let record = ExecutionGateRecord {
        schema_version: 1,
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        call_id: "call-1".into(),
        grant_id: GrantId::from("grant-1"),
        permit: permit(),
        operation_id: OperationId::from("gate-op-1"),
        request_digest: digest(),
        revision: Revision(8),
        commit_seq: CommitSeq(12),
    };
    let record_back = roundtrip(&record);
    assert_eq!(record_back.permit.permit_id.as_str(), "permit-1");
    assert_eq!(record_back.revision, Revision(8));
}

/// SDV for OutcomeResolved append-only reconciliation.
/// # Brief
/// Round-trip the resolution fact with each evidence-backed resolved variant
/// and assert the source fact reference is preserved.
#[test]
fn sdv_outcome_resolved_appends_with_evidence() {
    let resolved_variants = [
        ResolvedToolOutcome::Succeeded(ToolResultData {
            content: serde_json::json!({"ok": true}),
        }),
        ResolvedToolOutcome::Failed(ToolFailureData {
            error_kind: "io".to_owned(),
            message: "disk".to_owned(),
        }),
        ResolvedToolOutcome::Cancelled(CancellationData {
            reason: "proven_not_executed".to_owned(),
        }),
    ];
    for resolved in resolved_variants {
        let fact = OutcomeResolved {
            schema_version: 1,
            source_fact_id: FactId::from("fact-unknown"),
            turn_id: TurnId::from("turn-1"),
            run_id: RunId::from("run-1"),
            call_id: "call-1".into(),
            permit_id: PermitId::from("permit-1"),
            resolved_outcome: resolved,
            receipt_id: "receipt-1".to_owned(),
            receipt_digest: digest(),
            resolution_operation_id: OperationId::from("resolve-op-1"),
        };
        let back = roundtrip(&fact);
        assert_eq!(back.source_fact_id.as_str(), "fact-unknown");
        assert_eq!(back.resolution_operation_id.as_str(), "resolve-op-1");
    }
}

/// SDV for PublicationGap reasons and RecoveryDecision classification.
/// # Brief
/// Round-trip all four gap reasons and all nine recovery decisions, locking
/// the wire discriminants as literals.
#[test]
fn sdv_publication_gap_reasons_and_recovery_decisions() {
    let reasons = [
        PublicationGapReason::DedupWindowExpired,
        PublicationGapReason::SameKeyDifferentPayload,
        PublicationGapReason::JournalIdentityChanged,
        PublicationGapReason::PublicationRejected,
    ];
    let mut reason_tags = Vec::new();
    for reason in reasons {
        let gap = PublicationGap {
            publish_key: "agent_kernel:turn-1:fact-1".to_owned(),
            source_fact_id: FactId::from("fact-1"),
            turn_id: TurnId::from("turn-1"),
            commit_seq: CommitSeq(5),
            payload_digest: digest(),
            reason,
            detected_at: ts(),
        };
        roundtrip(&gap);
        reason_tags.push(serde_json::to_value(reason).unwrap());
    }
    assert_eq!(
        reason_tags,
        vec![
            serde_json::json!("dedup_window_expired"),
            serde_json::json!("same_key_different_payload"),
            serde_json::json!("journal_identity_changed"),
            serde_json::json!("publication_rejected"),
        ]
    );

    let decisions = [
        RecoveryDecision::WaitForApproval {
            approval_id: ApprovalId::from("approval-1"),
        },
        RecoveryDecision::RetryGateAfterValidation {
            call_id: "call-1".into(),
        },
        RecoveryDecision::QueryReceipt {
            call_id: "call-1".into(),
            permit_id: PermitId::from("permit-1"),
        },
        RecoveryDecision::ReplayCommit {
            operation_id: OperationId::from("op-1"),
        },
        RecoveryDecision::PersistOutcomeUnknown {
            call_id: "call-1".into(),
        },
        RecoveryDecision::AppendOutcomeResolved {
            source_fact_id: FactId::from("fact-unknown"),
        },
        RecoveryDecision::StartExplicitNewRun,
        RecoveryDecision::ReturnExistingTerminal,
        RecoveryDecision::RebuildClientView,
    ];
    let mut decision_tags = Vec::new();
    for decision in &decisions {
        roundtrip(decision);
        let wire = serde_json::to_value(decision).unwrap();
        decision_tags.push(
            wire.as_object()
                .map(|object| object.keys().next().unwrap().clone())
                .unwrap_or_else(|| wire.as_str().unwrap().to_owned()),
        );
    }
    assert_eq!(
        decision_tags,
        vec![
            "wait_for_approval",
            "retry_gate_after_validation",
            "query_receipt",
            "replay_commit",
            "persist_outcome_unknown",
            "append_outcome_resolved",
            "start_explicit_new_run",
            "return_existing_terminal",
            "rebuild_client_view",
        ]
    );
}

/// SDV for GrantState and GrantKind stable wire forms.
/// # Brief
/// Lock the five grant states and the two grant kinds as literal wire values
/// and round-trip each.
#[test]
fn sdv_grant_state_and_kind_wire() {
    let states = [
        GrantState::Active,
        GrantState::Consumed,
        GrantState::Revoked,
        GrantState::Expired,
        GrantState::Superseded,
    ];
    let mut tags = Vec::new();
    for state in states {
        roundtrip(&state);
        tags.push(serde_json::to_value(state).unwrap());
    }
    assert_eq!(
        tags,
        vec![
            serde_json::json!("active"),
            serde_json::json!("consumed"),
            serde_json::json!("revoked"),
            serde_json::json!("expired"),
            serde_json::json!("superseded"),
        ]
    );
    assert_eq!(
        serde_json::to_value(GrantKind::Once).unwrap(),
        serde_json::json!("once")
    );
    assert_eq!(
        serde_json::to_value(GrantKind::Always).unwrap(),
        serde_json::json!("always")
    );
    roundtrip(&GrantKind::Once);
    roundtrip(&GrantKind::Always);
}

/// SDV for Turn-scoped counters and timestamp representation.
/// # Brief
/// Assert counters serialize as transparent u64 numbers, keep ordering, and
/// the timestamp keeps its RFC 3339 string form.
#[test]
fn sdv_counters_and_timestamp_are_transparent() {
    assert_eq!(serde_json::to_string(&Revision(9)).unwrap(), "9");
    assert_eq!(serde_json::to_string(&CommitSeq(12)).unwrap(), "12");
    assert_eq!(serde_json::to_string(&FencingToken(4)).unwrap(), "4");
    assert!(Revision(1) < Revision(2));
    assert!(CommitSeq(11) < CommitSeq(12));
    assert!(FencingToken(3) < FencingToken(4));
    assert_eq!(roundtrip(&Revision(u64::MAX)), Revision(u64::MAX));
    assert_eq!(roundtrip(&CommitSeq(0)), CommitSeq(0));
    assert_eq!(roundtrip(&FencingToken(1)), FencingToken(1));
    assert_eq!(
        serde_json::to_string(&ts()).unwrap(),
        "\"2026-12-12T00:00:00.000Z\""
    );
    roundtrip(&ts());
}

/// SDV for BarrierFailure categories.
/// # Brief
/// Round-trip all seven failure variants and assert the missing/unknown call
/// lists survive; none of them is a success receipt.
#[test]
fn sdv_barrier_failure_variants_roundtrip() {
    let failures = [
        BarrierFailure::Unsatisfied {
            missing_or_uncommitted: vec!["call-1".into(), "call-2".into()],
        },
        BarrierFailure::NeedsReconciliation {
            unknown: vec!["call-3".into()],
        },
        BarrierFailure::RevisionConflict,
        BarrierFailure::StaleRun,
        BarrierFailure::BindingChanged,
        BarrierFailure::SubjectChanged,
        BarrierFailure::BudgetExceeded,
    ];
    for failure in &failures {
        roundtrip(failure);
    }
    let wire = serde_json::to_value(&failures[0]).unwrap();
    assert_eq!(wire["unsatisfied"]["missing_or_uncommitted"][1], "call-2");
    let wire = serde_json::to_value(&failures[1]).unwrap();
    assert_eq!(wire["needs_reconciliation"]["unknown"][0], "call-3");
}

fn envelope(seq: u64, fact: DurableFact) -> FactEnvelope {
    FactEnvelope {
        schema_version: 1,
        fact_id: FactId::from(format!("fact-{seq}")),
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        call_id: None,
        commit_seq: CommitSeq(seq),
        operation_id: OperationId::from("op-1"),
        occurred_at: ts(),
        payload_digest: digest(),
        fact,
    }
}

fn all_facts() -> Vec<(DurableFact, FactKind)> {
    vec![
        (
            DurableFact::RunAdmitted {
                binding: binding(),
                input: "hello".to_owned(),
            },
            FactKind::RunAdmitted,
        ),
        (
            DurableFact::RunResumed {
                fencing_token: FencingToken(5),
                source_revision: Revision(7),
            },
            FactKind::RunResumed,
        ),
        (
            DurableFact::ModelResponseCommitted {
                model_request_id: "req-1".to_owned(),
                attempt_id: "attempt-1".into(),
                content: vec![ModelBlock::Text("hello".to_owned())],
                calls: vec!["call-1".into()],
                tool_calls: vec![core_contracts::agent_kernel::ToolCallIntent {
                    call_id: "call-1".into(),
                    tool_name: "read_file".to_owned(),
                    arguments: serde_json::json!({"path": "a.txt"}),
                }],
                usage: UsageSnapshot {
                    input_tokens: 10,
                    output_tokens: 20,
                    total_tokens: 30,
                },
            },
            FactKind::ModelResponseCommitted,
        ),
        (
            DurableFact::CallPrepared {
                call_id: "call-1".into(),
                tool_name: "read_file".to_owned(),
                final_args: serde_json::json!({"path": "a.txt"}),
                args_digest: digest_a(),
                tool_binding_digest: digest(),
            },
            FactKind::CallPrepared,
        ),
        (
            DurableFact::ApprovalPending {
                approval: ApprovalRef {
                    approval_id: ApprovalId::from("approval-1"),
                    turn_id: TurnId::from("turn-1"),
                    run_id: RunId::from("run-1"),
                    call_id: "call-1".into(),
                    args_digest: digest_a(),
                    tool_binding_digest: digest(),
                    requested_at: ts(),
                },
            },
            FactKind::ApprovalPending,
        ),
        (
            DurableFact::ApprovalResolved {
                approval_id: ApprovalId::from("approval-1"),
                resolution: ApprovalResolution::Approved(Box::new(grant())),
            },
            FactKind::ApprovalResolved,
        ),
        (
            DurableFact::WaitingExternal {
                approval_id: ApprovalId::from("approval-1"),
            },
            FactKind::WaitingExternal,
        ),
        (
            DurableFact::ExecutionPermitted { permit: permit() },
            FactKind::ExecutionPermitted,
        ),
        (
            DurableFact::GrantConsumed {
                grant_id: GrantId::from("grant-1"),
                permit_id: PermitId::from("permit-1"),
            },
            FactKind::GrantConsumed,
        ),
        (
            DurableFact::ToolOutcomeCommitted {
                call_id: "call-1".into(),
                permit_id: Some(PermitId::from("permit-1")),
                outcome: unknown_outcome(),
                result_digest: digest_a(),
            },
            FactKind::ToolOutcomeCommitted,
        ),
        (
            DurableFact::OutcomeResolved(OutcomeResolved {
                schema_version: 1,
                source_fact_id: FactId::from("fact-unknown"),
                turn_id: TurnId::from("turn-1"),
                run_id: RunId::from("run-1"),
                call_id: "call-1".into(),
                permit_id: PermitId::from("permit-1"),
                resolved_outcome: ResolvedToolOutcome::Succeeded(ToolResultData {
                    content: serde_json::json!({"ok": true}),
                }),
                receipt_id: "receipt-1".to_owned(),
                receipt_digest: digest(),
                resolution_operation_id: OperationId::from("resolve-op-1"),
            }),
            FactKind::OutcomeResolved,
        ),
        (
            DurableFact::CancelRequested {
                operation_id: OperationId::from("cancel-op-1"),
                reason: "user_abort".to_owned(),
            },
            FactKind::CancelRequested,
        ),
        (
            DurableFact::RunSuperseded {
                successor_run_id: RunId::from("run-2"),
            },
            FactKind::RunSuperseded,
        ),
        (
            DurableFact::RunTerminal {
                terminal: RunTerminal::Completed,
            },
            FactKind::RunTerminal,
        ),
    ]
}

/// SDV for the durable fact catalog and FactEnvelope.
/// # Brief
/// Round-trip every catalog variant inside an envelope, assert kind() matches
/// the locked FactKind list and the envelope keeps its Turn commit sequence.
#[test]
fn sdv_durable_fact_catalog_roundtrip_and_kind() {
    let facts = all_facts();
    assert_eq!(facts.len(), 14);
    for (index, (fact, kind)) in facts.iter().enumerate() {
        assert_eq!(fact.kind(), *kind);
        let env = envelope(index as u64 + 1, fact.clone());
        let back = roundtrip(&env);
        assert_eq!(back.commit_seq, CommitSeq(index as u64 + 1));
        assert_eq!(back.fact.kind(), *kind);
        assert_eq!(back.turn_id.as_str(), "turn-1");
    }
    let wire = serde_json::to_value(FactKind::ToolOutcomeCommitted).unwrap();
    assert_eq!(wire, serde_json::json!("tool_outcome_committed"));
}

/// SDV for CommitFacts/NewFact/CommitReceipt batch semantics.
/// # Brief
/// Round-trip a two-fact batch and its receipt; assert kind/payload pairing,
/// contiguous commit sequences and a single revision advance.
#[test]
fn sdv_commit_facts_and_receipt_roundtrip() {
    let facts = all_facts();
    let new_facts: Vec<NewFact> = facts
        .iter()
        .take(2)
        .enumerate()
        .map(|(index, (payload, kind))| NewFact {
            fact_id: FactId::from(format!("fact-{}", index + 1)),
            kind: *kind,
            payload: payload.clone(),
            payload_digest: digest(),
            occurred_at: ts(),
        })
        .collect();
    let request = CommitFacts {
        schema_version: 1,
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        expected_revision: Revision(7),
        fencing_token: FencingToken(4),
        binding_digest: digest(),
        operation_id: OperationId::from("commit-op-1"),
        request_digest: digest(),
        facts: new_facts,
    };
    let back = roundtrip(&request);
    assert_eq!(back.facts.len(), 2);
    assert_eq!(back.facts[0].kind, back.facts[0].payload.kind());
    assert_eq!(back.expected_revision, Revision(7));

    let receipt = CommitReceipt {
        operation_id: OperationId::from("commit-op-1"),
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        committed_revision: Revision(8),
        first_commit_seq: CommitSeq(11),
        last_commit_seq: CommitSeq(12),
        fact_ids: vec![FactId::from("fact-1"), FactId::from("fact-2")],
    };
    let receipt_back = roundtrip(&receipt);
    assert_eq!(receipt_back.committed_revision, Revision(8));
    assert_eq!(receipt_back.first_commit_seq, CommitSeq(11));
    assert_eq!(receipt_back.last_commit_seq, CommitSeq(12));
    assert_eq!(receipt_back.fact_ids.len(), 2);
}

/// SDV for RunTerminal wire preservation after the move to core-contracts.
/// # Brief
/// Assert the merged !89 PascalCase wire form is unchanged and the terminal
/// fact embeds it without reclassification.
#[test]
fn sdv_run_terminal_wire_is_preserved_after_move() {
    assert_eq!(
        serde_json::to_string(&RunTerminal::Completed).unwrap(),
        "\"Completed\""
    );
    assert_eq!(
        serde_json::to_string(&RunTerminal::BudgetExceeded).unwrap(),
        "\"BudgetExceeded\""
    );
    roundtrip(&RunTerminal::Cancelled);
    let fact = DurableFact::RunTerminal {
        terminal: RunTerminal::Failed,
    };
    let wire = serde_json::to_value(&fact).unwrap();
    assert_eq!(wire["run_terminal"]["terminal"], "Failed");
    roundtrip(&fact);
}

/// SDV for ToolOutcomeFact and DenialFact records.
/// # Brief
/// Round-trip the durable base result record and the policy denial fact,
/// keeping result digest and stable denial reasons.
#[test]
fn sdv_tool_outcome_fact_and_denial_fact_roundtrip() {
    let fact = ToolOutcomeFact {
        fact_id: FactId::from("fact-outcome"),
        turn_id: TurnId::from("turn-1"),
        run_id: RunId::from("run-1"),
        call_id: "call-1".into(),
        permit_id: Some(PermitId::from("permit-1")),
        outcome: unknown_outcome(),
        operation_id: OperationId::from("op-1"),
        result_digest: digest_a(),
        commit_seq: CommitSeq(12),
    };
    let back = roundtrip(&fact);
    assert_eq!(back.result_digest, digest_a());
    assert_eq!(back.commit_seq, CommitSeq(12));

    for reason in [
        DenialReason::Rejected,
        DenialReason::GrantRevoked,
        DenialReason::ApprovalExpired,
        DenialReason::GrantExpired,
    ] {
        let denial = DenialFact {
            reason,
            message: "denied".to_owned(),
        };
        roundtrip(&denial);
        let outcome = ToolOutcome::Denied(DenialData {
            reason,
            message: "denied".to_owned(),
        });
        roundtrip(&outcome);
    }
    assert_eq!(
        serde_json::to_value(DenialReason::ApprovalExpired).unwrap(),
        serde_json::json!("approval_expired")
    );
}
