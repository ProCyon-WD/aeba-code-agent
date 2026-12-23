use cordis_rs::Event;
use session_controller_contracts::{
    OptionValue, SessionReadyDecision, SessionReadyInput, SessionReadyWaterfall,
    SessionStartSource, StartupContext, UserPromptSubmitWaterfall,
};

#[test]
fn event_names_are_stable() {
    assert_eq!(
        UserPromptSubmitWaterfall::NAME,
        "session-controller/user_prompt.submit"
    );
    assert_eq!(
        SessionReadyWaterfall::NAME,
        "session-controller/session.ready"
    );
}

#[test]
fn session_ready_carries_startup_facts_without_a_session() {
    let input = SessionReadyInput {
        session_id: None,
        cwd: std::path::PathBuf::from(r"D:\workspace"),
        source: SessionStartSource::Startup,
        model: Some("provider/model".into()),
        agent_type: Some("assistant".into()),
        startup: StartupContext::default(),
    };
    let mut startup_options = std::collections::BTreeMap::new();
    startup_options.insert("init-only".to_owned(), OptionValue::Present);
    startup_options.insert("cwd".to_owned(), OptionValue::Text(r"D:\workspace".into()));
    let input = SessionReadyInput {
        startup: StartupContext {
            command_id: "hook.init-only".into(),
            options: startup_options,
        },
        ..input
    };

    assert!(input.session_id.is_none());
    assert_eq!(input.source, SessionStartSource::Startup);
    assert_eq!(input.startup.command_id, "hook.init-only");
    assert!(matches!(
        input.startup.options.get("init-only"),
        Some(OptionValue::Present)
    ));
    assert_eq!(
        SessionReadyDecision::Continue,
        SessionReadyDecision::Continue
    );
}
