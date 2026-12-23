//! Merge order of tool environment contributions.
use cordis_rs::Event;
use tool_execution_contracts::{
    ToolEnvironmentContribution, ToolEnvironmentEvent, ToolEnvironmentRequest,
};

/// The waterfall hands a listener the contributions of the listeners after
/// it; the listener returns its own contribution applied over them.
fn contribute(
    later: &ToolEnvironmentContribution,
    earlier: ToolEnvironmentContribution,
) -> ToolEnvironmentContribution {
    earlier.over(later)
}

#[test]
fn the_earlier_listener_wins_a_conflict() {
    let later = ToolEnvironmentContribution::new()
        .set("KEY", "later")
        .set("ONLY_LATER", "1");
    let earlier = ToolEnvironmentContribution::new().set("KEY", "earlier");
    let merged = contribute(&later, earlier);
    assert_eq!(
        merged.entries().get("KEY"),
        Some(&Some("earlier".to_owned()))
    );
    assert_eq!(
        merged.entries().get("ONLY_LATER"),
        Some(&Some("1".to_owned())),
        "a non-conflicting later contribution is kept"
    );
}

#[test]
fn a_removal_in_the_earlier_listener_deletes_a_later_value() {
    let later = ToolEnvironmentContribution::new().set("KEY", "later");
    let earlier = ToolEnvironmentContribution::new().remove("KEY");
    assert!(contribute(&later, earlier).entries().get("KEY").is_none());
}

#[test]
fn a_later_removal_does_not_reach_an_earlier_value() {
    let later = ToolEnvironmentContribution::new().remove("KEY");
    let earlier = ToolEnvironmentContribution::new().set("KEY", "earlier");
    let merged = contribute(&later, earlier);
    assert_eq!(
        merged.entries().get("KEY"),
        Some(&Some("earlier".to_owned()))
    );
}

#[test]
fn the_last_listener_sees_no_prior_contribution() {
    // The terminal returns an empty contribution, so the innermost listener
    // starts from nothing and a removal there has nothing to delete.
    let innermost = ToolEnvironmentContribution::new().remove("ABSENT");
    assert!(
        innermost
            .over(&ToolEnvironmentContribution::new())
            .is_empty()
    );
}

#[test]
fn an_empty_contribution_changes_nothing() {
    let later = ToolEnvironmentContribution::new().set("KEY", "later");
    let merged = contribute(&later, ToolEnvironmentContribution::new());
    assert_eq!(merged, later);
}

#[test]
fn the_event_binds_its_request_and_contribution() {
    fn assert_event<E: cordis_rs::Event>() {}
    assert_event::<ToolEnvironmentEvent>();
    assert_eq!(ToolEnvironmentEvent::NAME, "tool.environment");
    // The request type is nameable by a contributor without the Runtime.
    fn _nameable(_: ToolEnvironmentRequest) {}
}

fn call_context() -> tool_execution_contracts::ToolCallContext {
    use tool_execution_contracts::{ToolAccessPolicy, ToolAuthority};
    let authority = ToolAuthority::new();
    let capability = authority.capability();
    let access = ToolAccessPolicy::new(
        authority
            .caller("env-caller".into(), "session".into(), vec![capability])
            .unwrap(),
        authority.root_scope(),
        None,
        Default::default(),
    )
    .unwrap();
    let mut request = core_contracts::CallContext::new(
        "request".into(),
        "trace".into(),
        std::time::Instant::now() + std::time::Duration::from_secs(5),
        "subject".into(),
    );
    request.session_id = Some("session".into());
    tool_execution_contracts::ToolCallContext::new(request, access).unwrap()
}

#[test]
fn a_call_starts_with_an_empty_contribution() {
    assert!(call_context().environment().is_empty());
}

#[test]
fn the_runtime_attaches_the_collected_contribution() {
    let collected = ToolEnvironmentContribution::new().set("KEY", "value");
    let context = call_context().with_environment(collected.clone());
    assert_eq!(context.environment(), &collected);
}
