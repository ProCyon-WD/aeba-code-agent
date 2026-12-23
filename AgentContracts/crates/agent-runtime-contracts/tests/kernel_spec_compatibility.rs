//! Compatibility exports preserve Rust type identity and serialized values.

use agent_core_spec::agent_kernel as spec;
use agent_runtime_contracts::agent_kernel as legacy;

#[test]
fn compatibility_exports_are_the_same_rust_types() {
    let id = spec::RunId::new("run-identity");
    let old: core_contracts::agent_kernel::RunId = id.clone();
    let state: legacy::RunState = spec::RunState::WaitingExternal;
    let token: core_contracts::CancellationToken = agent_core_spec::CancellationToken::new();
    token.cancel();
    assert!(token.is_cancelled());
    assert_eq!(old, id);
    assert_eq!(state, spec::RunState::WaitingExternal);
}

#[test]
fn compatibility_exports_preserve_json_representation() {
    let id = spec::RunId::new("run-json");
    let encoded = serde_json::to_string(&id).expect("serialize identity");
    assert_eq!(encoded, "\"run-json\"");
    let old: core_contracts::agent_kernel::RunId =
        serde_json::from_str(&encoded).expect("old identity");
    assert_eq!(old, id);
    let state = spec::RunState::WaitingExternal;
    let encoded = serde_json::to_value(state).expect("serialize state");
    assert_eq!(encoded, serde_json::json!("WaitingExternal"));
    let old: legacy::RunState = serde_json::from_value(encoded).expect("old state");
    assert_eq!(old, state);
}

#[test]
fn pure_spec_has_no_framework_database_or_product_dependencies() {
    let manifest = include_str!("../../agent-core-spec/Cargo.toml");
    for forbidden in [
        "cordis",
        "rusqlite",
        "sqlx",
        "core-contracts",
        "agent-runtime-contracts",
        "axum",
    ] {
        assert!(
            !manifest.contains(forbidden),
            "pure protocol depends on {forbidden}"
        );
    }
}
