use super::*;
use crate::store::Store;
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
    state.track(&request, key(), 0);
}

fn ask(id: &str) -> EventEnvelope<PermissionRequestAskedProperties> {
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

fn terminal(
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
            reply: (outcome == PermissionRequestOutcome::Rejected)
                .then_some(PermissionReply::Reject),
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
        state.asked(&ask("r")).unwrap();
        state.requests.values_mut().next().unwrap().time -= PREFLIGHT_TTL + Duration::from_secs(60);
        if another_preflight {
            track(&mut state, "other");
        }
        let rejected = terminal("r", PermissionRequestOutcome::Rejected);
        let evidence = state.resolved(&rejected).unwrap();
        assert!(!evidence.approved);
        db.record_reply(&evidence).unwrap();
        assert_eq!(db.peek(&key()).unwrap(), None);
        assert!(state.resolved(&rejected).is_none());
    }
}

#[test]
fn only_unasked_calls_expire_locally_and_cancelled_or_expired_requests_emit_no_evidence() {
    let mut state = Pending::default();
    track(&mut state, "c");
    state.calls.values_mut().next().unwrap().time -= PREFLIGHT_TTL;
    state.asked(&ask("stale")).unwrap();
    assert!(state.requests.is_empty());
    for outcome in [
        PermissionRequestOutcome::Cancelled,
        PermissionRequestOutcome::Expired,
    ] {
        track(&mut state, "c");
        state.asked(&ask("r")).unwrap();
        assert_eq!(state.requests.len(), 1);
        assert!(state.resolved(&terminal("r", outcome)).is_none());
        assert!(state.requests.is_empty());
    }
}

#[test]
fn full_capacity_reports_only_new_valid_requests_and_preserves_existing_ones() {
    let mut state = Pending::default();
    for n in 0..LIMIT {
        track(&mut state, "c");
        state.asked(&ask(&n.to_string())).unwrap();
    }
    state.asked(&ask("untracked")).unwrap();
    track(&mut state, "c");
    state.asked(&ask("0")).unwrap();
    track(&mut state, "c");
    let mut malformed = ask("invalid");
    malformed.properties.input.clear();
    state.asked(&malformed).unwrap();
    assert!(state.asked(&ask("overflow")).is_err());
    assert_eq!(state.requests.len(), LIMIT);

    let mut wrong_workspace = terminal("0", PermissionRequestOutcome::Rejected);
    wrong_workspace.workspace = Some("other".into());
    assert!(state.resolved(&wrong_workspace).is_none());
    let rejection = state
        .resolved(&terminal("0", PermissionRequestOutcome::Rejected))
        .unwrap();
    assert!(!rejection.approved);
    assert_eq!(state.requests.len(), LIMIT - 1);
}
