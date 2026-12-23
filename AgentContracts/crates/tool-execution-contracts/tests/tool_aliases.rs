use serde_json::json;
use std::sync::Arc;
use tool_execution_contracts::*;

fn name(value: &str) -> ToolName {
    ToolName::new(value).unwrap()
}
fn definition() -> ToolDefinition {
    ToolDefinition::new(
        name("canonical"),
        "canonical schema",
        json!({"type":"object"}),
        vec![],
        None,
        Arc::new(|_| Box::pin(async { unreachable!() })),
        Arc::new(|_| unreachable!()),
    )
    .unwrap()
}
#[test]
fn alias_construction_and_registration_validation_enforce_finite_distinct_names() {
    assert!(definition().aliases.is_empty());
    assert!(definition().with_aliases(vec![name("alias")]).is_ok());
    assert!(definition().with_aliases(vec![name("canonical")]).is_err());
    assert!(
        definition()
            .with_aliases(vec![name("alias"), name("alias")])
            .is_err()
    );
    let aliases: Vec<_> = (0..ToolDefinition::MAX_ALIASES)
        .map(|n| name(&format!("{n:02}{}", "x".repeat(126))))
        .collect();
    assert_eq!(
        aliases
            .iter()
            .map(|alias| alias.as_str().len())
            .sum::<usize>(),
        4096
    );
    let mut valid = definition().with_aliases(aliases).unwrap();
    valid.validate().unwrap();
    valid.aliases.push(name("extra"));
    assert!(valid.validate().is_err());
    assert!(ToolName::new("x".repeat(129)).is_err());
}
