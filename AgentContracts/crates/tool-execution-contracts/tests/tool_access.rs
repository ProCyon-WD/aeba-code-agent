use std::collections::BTreeSet;
use tool_execution_contracts::*;

use core_contracts::CallContext;
#[test]
fn independent_authorities_cannot_mix_routes_callers_or_capabilities() {
    let first = ToolAuthority::new();
    let second = ToolAuthority::new();
    let capability = first.capability();
    assert_eq!(
        second
            .caller("same".into(), "same".into(), vec![capability])
            .unwrap_err(),
        ToolAccessError::ForeignAuthority
    );
    assert_eq!(
        first.child_scope(&second.root_scope()).unwrap_err(),
        ToolAccessError::ForeignAuthority
    );
    let caller = first
        .caller("same".into(), "same".into(), Vec::new())
        .unwrap();
    assert_eq!(
        ToolAccessPolicy::new(caller, second.root_scope(), None, BTreeSet::new()).unwrap_err(),
        ToolAccessError::ForeignAuthority
    );
}

#[test]
fn routing_inherits_only_ancestors_and_never_grants_a_capability() {
    let authority = ToolAuthority::new();
    let root = authority.root_scope();
    let left = authority.child_scope(&root).unwrap();
    let right = authority.child_scope(&root).unwrap();
    let grandchild = authority.child_scope(&left).unwrap();
    let caller = authority
        .caller("any-label".into(), "session".into(), Vec::new())
        .unwrap();
    let policy = ToolAccessPolicy::new(caller, grandchild, None, BTreeSet::new()).unwrap();
    assert!(policy.inherits(&root));
    assert!(policy.inherits(&left));
    assert!(!policy.inherits(&right));
    assert!(!policy.permits(
        &ToolName::new("arbitrary.name").unwrap(),
        &[authority.capability()]
    ));
}

#[test]
fn filter_snapshot_distinguishes_unrestricted_empty_and_deny_precedence() {
    let authority = ToolAuthority::new();
    let caller = authority
        .caller("any-label".into(), "session".into(), Vec::new())
        .unwrap();
    let name = ToolName::new("arbitrary.name").unwrap();
    let unrestricted = ToolAccessPolicy::new(
        caller.clone(),
        authority.root_scope(),
        None,
        BTreeSet::new(),
    )
    .unwrap();
    let empty = ToolAccessPolicy::new(
        caller.clone(),
        authority.root_scope(),
        Some(BTreeSet::new()),
        BTreeSet::new(),
    )
    .unwrap();
    let denied = ToolAccessPolicy::new(
        caller,
        authority.root_scope(),
        Some(BTreeSet::from([name.clone()])),
        BTreeSet::from([name.clone()]),
    )
    .unwrap();
    assert!(unrestricted.permits_name(&name));
    assert!(!empty.permits_name(&name));
    assert!(!denied.permits_name(&name));
}

#[test]
fn reissued_labels_are_distinct_owners_and_request_session_must_match() {
    let authority = ToolAuthority::new();
    let first = authority
        .caller("agent".into(), "session".into(), Vec::new())
        .unwrap();
    let second = authority
        .caller("agent".into(), "session".into(), Vec::new())
        .unwrap();
    assert_ne!(first, second);
    assert_eq!(first, first.clone());
    let access =
        ToolAccessPolicy::new(first, authority.root_scope(), None, BTreeSet::new()).unwrap();
    let mut context = CallContext::new(
        "request".into(),
        "trace".into(),
        std::time::Instant::now(),
        "subject".into(),
    );
    context.session_id = Some("another-session".into());
    assert!(matches!(
        ToolCallContext::new(context, access),
        Err(ToolRuntimeError::Access(ToolAccessError::SessionMismatch))
    ));
}

#[test]
fn a_call_origin_carries_run_id_without_changing_access() {
    let mut request = CallContext::new(
        "request".into(),
        "trace".into(),
        std::time::Instant::now(),
        "subject".into(),
    );
    request.session_id = Some("session".into());
    let origin = ToolCallOrigin::from_context(&request);
    assert_eq!(origin.run_id(), None);
    request.run_id = Some("runtime-1-i1-r1".into());
    assert_eq!(
        ToolCallOrigin::from_context(&request).run_id(),
        Some("runtime-1-i1-r1")
    );
}

#[test]
fn tool_names_accept_registered_spellings_and_reject_invalid_input() {
    assert!(ToolName::new("Read").is_ok());
    assert!(ToolName::new("mcp__server__tool").is_ok());
    assert!(ToolName::new("bad name").is_err());
}
