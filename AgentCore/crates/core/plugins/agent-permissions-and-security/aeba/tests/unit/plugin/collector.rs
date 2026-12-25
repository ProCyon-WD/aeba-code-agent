use super::*;
use crate::store::Store;
use permission_contracts::events::PermissionRequestOutcome::{
    Approved, Cancelled, Expired, Rejected,
};
use permission_contracts::events::{
    PermissionRequestAsked, PermissionRequestResolved, PublicEvent,
};

fn identity() -> AgentIdentity {
    AgentIdentity {
        agent_id: "main".into(),
        main_agent_id: "main".into(),
        session_id: "s".into(),
        main_session_id: "s".into(),
        ..Default::default()
    }
}

fn key() -> Key {
    Key {
        subject: "agent_runtime".into(),
        workspace: "/work".into(),
        operation: "edit".into(),
        path: "/work/notes.md".into(),
    }
}

fn track(state: &mut Pending, call: &str) {
    track_with_epoch(state, call, Some(0));
}

fn track_with_epoch(state: &mut Pending, call: &str, epoch: Option<i64>) {
    let request = RuleFallbackRequest {
        subject_id: key().subject,
        workspace_id: None,
        session_id: "s".into(),
        agent_id: "main".into(),
        run_id: None,
        turn_id: "turn".into(),
        call_id: call.into(),
        mode_id: "default".into(),
        tool_name: "Edit".into(),
        tool_source: "codeagent/tool/edit".into(),
        target_path: key().path.into(),
        working_directory: "/work".into(),
        is_read_only: false,
        overwrite: None,
        is_recheck: false,
    };
    state.track(
        &request,
        key(),
        epoch,
        Some(CapturedQuery::new(1, "user query".into())),
    );
}

fn ask(id: &str) -> Asked {
    Asked::from_event(&ask_event(id)).unwrap()
}

fn ask_event(id: &str) -> EventEnvelope<PermissionRequestAskedProperties> {
    PermissionRequestAsked::envelope(
        format!("ask-{id}"),
        "2026-01-01T00:00:00Z".into(),
        Some("s"),
        None,
        PermissionRequestAskedProperties {
            request_id: id.into(),
            tool: "Edit".into(),
            input: serde_json::from_value(serde_json::json!({"file_path": key().path})).unwrap(),
            extras: Default::default(),
            patterns: vec![],
            always: vec![],
            call_id: Some("c".into()),
            message_id: None,
            identity: Some(identity()),
        },
    )
}

fn terminal(id: &str, outcome: PermissionRequestOutcome) -> Terminal {
    Terminal::from_event(&terminal_event(id, outcome)).unwrap()
}

fn terminal_event(
    id: &str,
    outcome: PermissionRequestOutcome,
) -> EventEnvelope<PermissionRequestResolvedProperties> {
    PermissionRequestResolved::envelope(
        format!("resolved-{id}"),
        "2026-01-01T00:31:00Z".into(),
        Some("s"),
        None,
        PermissionRequestResolvedProperties {
            request_id: id.into(),
            outcome,
            reply: match outcome {
                Approved => Some(PermissionReply::Once),
                Rejected => Some(PermissionReply::Reject),
                Cancelled | Expired => None,
            },
            extras: Default::default(),
            revision: 1,
            identity: Some(identity()),
        },
    )
}

#[test]
fn late_explicit_rejection_revokes_an_active_grant_even_after_another_preflight() {
    for another_preflight in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut db = Store::open(&root.path().join("aeba")).unwrap();
        db.command("on").unwrap();
        db.record(&key(), "s", "initial", true).unwrap();
        db.command("learn").unwrap();
        db.command("activate 1").unwrap();
        assert_eq!(db.lookup(&key()).unwrap(), Some(1));

        let mut state = Pending::default();
        track(&mut state, "c");
        assert!(state.asked(ask("r")).unwrap().is_none());
        state.requests.values_mut().next().unwrap().time -= PREFLIGHT_TTL + Duration::from_secs(60);
        if another_preflight {
            track(&mut state, "other");
        }
        let evidence = state.resolved(terminal("r", Rejected)).unwrap().unwrap();
        assert!(!evidence.approved);
        db.record_reply(&evidence).unwrap();
        assert_eq!(db.peek(&key()).unwrap(), None);
        assert!(state.resolved(terminal("r", Rejected)).unwrap().is_none());
    }
}

#[test]
fn stale_preflights_are_not_joined_to_new_requests() {
    let mut state = Pending::default();
    track(&mut state, "c");
    state.calls.values_mut().next().unwrap().time -= PREFLIGHT_TTL;
    assert!(state.asked(ask("stale")).unwrap().is_none());
    assert!(state.requests.is_empty());
    assert!(
        state
            .resolved(terminal("stale", Rejected))
            .unwrap()
            .is_none()
    );
    assert!(state.early.is_empty());
}

#[test]
fn full_capacity_reports_only_new_valid_requests_and_preserves_existing_ones() {
    let mut state = Pending::default();
    for n in 0..LIMIT {
        track(&mut state, "c");
        assert!(state.asked(ask(&n.to_string())).unwrap().is_none());
    }
    assert!(state.asked(ask("untracked")).unwrap().is_none());
    track(&mut state, "c");
    assert!(state.asked(ask("0")).unwrap().is_none());
    track(&mut state, "c");
    let mut malformed = ask_event("invalid");
    malformed.properties.input.clear();
    assert!(Asked::from_event(&malformed).is_none());
    assert!(state.asked(ask("overflow")).is_err());
    assert_eq!(state.requests.len(), LIMIT);

    let mut wrong_workspace = terminal("0", Rejected);
    wrong_workspace.workspace = Some("other".into());
    assert!(state.resolved(wrong_workspace).unwrap().is_none());
    let rejection = state.resolved(terminal("0", Rejected)).unwrap().unwrap();
    assert!(!rejection.approved);
    assert_eq!(state.requests.len(), LIMIT - 1);
}

// Deliver both messages twice. Only the first complete, trusted pair may emit evidence.
fn deliver_pair(
    state: &mut Pending,
    outcome: PermissionRequestOutcome,
    terminal_first: bool,
) -> Option<Evidence> {
    let evidence = if terminal_first {
        for _ in 0..2 {
            assert!(state.resolved(terminal("r", outcome)).unwrap().is_none());
        }
        assert_eq!(state.early.len(), 1);
        state.asked(ask("r")).unwrap()
    } else {
        for _ in 0..2 {
            assert!(state.asked(ask("r")).unwrap().is_none());
        }
        assert_eq!(state.requests.len(), 1);
        state.resolved(terminal("r", outcome)).unwrap()
    };
    assert!(state.asked(ask("r")).unwrap().is_none());
    assert!(state.resolved(terminal("r", outcome)).unwrap().is_none());
    assert!(state.calls.is_empty());
    assert!(state.early.is_empty());
    assert!(state.requests.is_empty());
    evidence
}

#[test]
fn either_publication_order_revokes_once_and_releases_the_request() {
    for terminal_first in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let mut db = Store::open(&root.path().join("aeba")).unwrap();
        db.command("on").unwrap();
        db.record(&key(), "s", "initial", true).unwrap();
        db.command("learn").unwrap();
        db.command("activate 1").unwrap();
        assert_eq!(db.peek(&key()).unwrap(), Some(1));

        let mut state = Pending::default();
        track(&mut state, "c");
        let rejection = deliver_pair(&mut state, Rejected, terminal_first).unwrap();
        assert!(!rejection.approved);
        assert!(rejection.query.is_none());
        db.record_reply(&rejection).unwrap();
        assert_eq!(db.peek(&key()).unwrap(), None);
        assert!(db.command("stats").unwrap().contains("拒绝 1"));
    }
}

#[test]
fn only_a_learning_preflight_can_credit_an_approval_in_either_order() {
    for terminal_first in [false, true] {
        let mut state = Pending::default();
        track_with_epoch(&mut state, "c", Some(7));
        let approval = deliver_pair(&mut state, Approved, terminal_first).unwrap();
        assert!(approval.approved);
        assert_eq!(approval.epoch, 7);
        assert_eq!(
            approval
                .query
                .as_ref()
                .unwrap()
                .text
                .lock()
                .unwrap()
                .as_deref(),
            Some("user query")
        );
        assert_eq!(approval.key, key());
        for outcome in [Approved, Rejected, Cancelled, Expired] {
            let mut state = Pending::default();
            track_with_epoch(&mut state, "c", None);
            let evidence = deliver_pair(&mut state, outcome, terminal_first);
            assert_eq!(
                evidence.map(|e| e.approved),
                (outcome == Rejected).then_some(false)
            );
        }
    }
}

#[test]
fn cancelled_and_expired_requests_release_their_binding_in_either_order() {
    for terminal_first in [false, true] {
        for outcome in [Cancelled, Expired] {
            let mut state = Pending::default();
            track(&mut state, "c");
            assert!(deliver_pair(&mut state, outcome, terminal_first).is_none());
        }
    }
}

#[test]
fn untrusted_or_mismatched_events_cannot_consume_a_valid_pair() {
    let mut malformed = terminal_event("r", Rejected);
    malformed
        .properties
        .identity
        .as_mut()
        .unwrap()
        .parent_agent_id = Some("parent".into());
    assert!(Terminal::from_event(&malformed).is_none());
    let mut malformed = ask_event("r");
    malformed.session_id = Some("different".into());
    assert!(Asked::from_event(&malformed).is_none());

    for terminal_first in [false, true] {
        let mut state = Pending::default();
        assert!(state.asked(ask("r")).unwrap().is_none());
        assert!(state.resolved(terminal("r", Rejected)).unwrap().is_none());
        assert!(state.early.is_empty());
        track(&mut state, "c");
        for field in 0..5 {
            let mut invalid = ask("r");
            match field {
                0 => invalid.agent = "other".into(),
                1 => invalid.id.0 = "other".into(),
                2 => invalid.workspace = Some("other".into()),
                3 => invalid.target = "/work/other.md".into(),
                _ => invalid.call = "other".into(),
            }
            assert!(state.asked(invalid).unwrap().is_none());
        }
        if !terminal_first {
            assert!(state.asked(ask("r")).unwrap().is_none());
        }
        for field in 0..4 {
            let mut invalid = terminal("r", Rejected);
            match field {
                0 => invalid.agent = "other".into(),
                1 => invalid.id.0 = "other".into(),
                2 => invalid.workspace = Some("other".into()),
                _ => invalid.id.1 = "other".into(),
            }
            assert!(state.resolved(invalid).unwrap().is_none());
        }
        let result = state.resolved(terminal("r", Approved)).unwrap();
        let approval = if terminal_first {
            assert!(result.is_none());
            state.asked(ask("r")).unwrap()
        } else {
            result
        };
        assert!(approval.unwrap().approved);
        assert!(state.requests.is_empty());
    }
}

#[test]
fn early_terminals_are_bounded_and_cleaned_up_before_new_preflights() {
    let mut state = Pending::default();
    track(&mut state, "c");
    for n in 0..LIMIT {
        assert!(
            state
                .resolved(terminal(&n.to_string(), Rejected))
                .unwrap()
                .is_none()
        );
    }
    assert_eq!(state.early.len(), LIMIT);
    assert!(state.resolved(terminal("0", Rejected)).unwrap().is_none());
    assert!(state.resolved(terminal("overflow", Rejected)).is_err());
    assert_eq!(state.early.len(), LIMIT);
    for (at, _) in state.early.values_mut() {
        *at -= PREFLIGHT_TTL;
    }
    track(&mut state, "c");
    assert!(state.early.is_empty());
    assert!(state.asked(ask("0")).unwrap().is_none());
    assert_eq!(state.requests.len(), 1);
    assert!(state.resolved(terminal("0", Cancelled)).unwrap().is_none());
    assert!(state.requests.is_empty());
}

#[test]
fn duplicate_terminal_cannot_fill_early_slots_while_other_calls_are_pending() {
    let mut state = Pending::default();
    track(&mut state, "c");
    track(&mut state, "other");
    state.asked(ask("closed")).unwrap();
    assert!(
        state
            .resolved(terminal("closed", Rejected))
            .unwrap()
            .is_some()
    );
    assert!(
        state
            .resolved(terminal("closed", Rejected))
            .unwrap()
            .is_none()
    );
    assert!(state.early.is_empty());
    assert_eq!(state.calls.len(), 1);
}

#[test]
fn reused_pending_call_id_has_no_unambiguous_query() {
    let mut state = Pending::default();
    track(&mut state, "c");
    track(&mut state, "c");
    let evidence = deliver_pair(&mut state, Approved, false).unwrap();
    assert!(evidence.query.is_none());
}
