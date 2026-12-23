//! 注册表生成器的逐字节核对与拒绝规则。

mod support;

use observability_service_contracts::registry::{
    AttributeId, InstrumentKind, MetricId, NumberType, OTHER_DIMENSION_VALUE, REGISTRY_VERSION,
};
use std::fs;
use support::{registry_codegen, repo_path};

const GENERATED: &str = "crates/observability-service-contracts/src/registry/generated.rs";
const NO_ATTRIBUTES: &str = r#"{"version":"1.0","attributes":[]}"#;

fn registry() -> registry_codegen::Registry {
    registry_codegen::load(&repo_path("contracts/registry")).unwrap()
}

fn fixture(metrics: &str) -> registry_codegen::Registry {
    registry_codegen::load_files(metrics, NO_ATTRIBUTES).unwrap()
}

fn metric(name: &str, kind: &str, number: &str) -> String {
    format!(
        r#"{{"name":"{name}","kind":"{kind}","number":"{number}","unit":"{{unit}}","description":"Fixture metric.","dimensions":[],"source":"test fixture"}}"#
    )
}

fn document(entries: &[String]) -> String {
    format!(r#"{{"version":"1.0","metrics":[{}]}}"#, entries.join(","))
}

/// SDV for the registered memory gauges
/// # Brief
/// Read `contracts/registry/metrics.json`, check the two counters and compare the seven memory gauges.
#[test]
fn sdv_registry_registers_seven_memory_gauges() {
    let registry = registry();
    assert_eq!("1.1", registry.version);
    assert_eq!(9, registry.metrics.len());
    let subscriber = &registry.metrics[0];
    assert_eq!("obs.subscriber.error", subscriber.name);
    assert_eq!("counter", subscriber.kind);
    assert_eq!("u64", subscriber.number);
    assert_eq!("{error}", subscriber.unit);
    assert!(subscriber.dimensions.is_empty());
    let violation = &registry.metrics[1];
    assert_eq!("obs.schema.violation", violation.name);
    assert_eq!("counter", violation.kind);
    assert_eq!("u64", violation.number);
    assert_eq!("{violation}", violation.unit);
    assert!(violation.dimensions.is_empty());
    let expected: [(&str, &str, &str, &[&str]); 7] = [
        (
            "codeagent.process.memory.bytes",
            "u64",
            "By",
            &["memory_type", "runtime", "role"],
        ),
        (
            "codeagent.process.sessions.active",
            "u64",
            "{session}",
            &["runtime", "role"],
        ),
        (
            "codeagent.process.memory.page_faults",
            "u64",
            "{fault}",
            &["runtime", "role"],
        ),
        (
            "codeagent.process.memory.lifecycle.bytes",
            "u64",
            "By",
            &["memory_type", "runtime", "role", "trigger"],
        ),
        (
            "codeagent.process.sessions.lifecycle.active",
            "u64",
            "{session}",
            &["runtime", "role", "trigger"],
        ),
        (
            "codeagent.process.memory.lifecycle.page_faults",
            "u64",
            "{fault}",
            &["runtime", "role", "trigger"],
        ),
        (
            "codeagent.process.uptime.seconds",
            "f64",
            "s",
            &["runtime", "role", "trigger"],
        ),
    ];
    for (index, (name, number, unit, dimensions)) in expected.into_iter().enumerate() {
        let metric = &registry.metrics[index + 2];
        assert_eq!(name, metric.name, "{name}");
        assert_eq!("observable_gauge", metric.kind, "{name}");
        assert_eq!(number, metric.number, "{name}");
        assert_eq!(unit, metric.unit, "{name}");
        assert_eq!(dimensions, metric.dimensions.as_slice(), "{name}");
    }
}

/// SDV for the registered dimension attributes
/// # Brief
/// Read `contracts/registry/attributes.json` and compare the four enum attributes.
#[test]
fn sdv_registry_registers_four_dimension_attributes() {
    let registry = registry();
    assert_eq!("1.1", registry.attributes_version);
    let expected: [(&str, &[&str]); 4] = [
        ("memory_type", &["rss", "peak_rss", "virtual"]),
        ("runtime", &["rust"]),
        ("role", &["server", "headless"]),
        ("trigger", &["startup", "shutdown"]),
    ];
    assert_eq!(expected.len(), registry.attributes.len());
    for (attribute, (name, values)) in registry.attributes.iter().zip(expected) {
        assert_eq!(name, attribute.name);
        assert_eq!("dimension", attribute.usage, "{name}");
        assert_eq!(values, attribute.values.as_slice(), "{name}");
    }
}

/// SDV for the byte-for-byte gate
/// # Brief
/// Regenerate the expected text and compare it with the committed generated file.
#[test]
fn sdv_generated_code_matches_registry() {
    let expected = registry_codegen::generate(&registry()).unwrap();
    let target = repo_path(GENERATED);
    if std::env::var_os("OBSERVABILITY_REGISTRY_WRITE").is_some() {
        fs::write(&target, &expected).unwrap();
    }
    let actual = fs::read_to_string(&target).unwrap();
    registry_codegen::check_generated(&actual, &expected).unwrap();
}

/// SDV for the stale-generated-file report
/// # Brief
/// Feed two different texts to the comparison and read the failure message.
#[test]
fn sdv_stale_generated_code_is_reported() {
    let error = registry_codegen::check_generated("old", "new").unwrap_err();
    assert!(error.contains("OBSERVABILITY_REGISTRY_WRITE=1"), "{error}");
}

/// SDV for duplicate metric names
/// # Brief
/// Register two metrics with the same name and generate.
#[test]
fn sdv_generator_rejects_duplicate_metric_names() {
    let entry = metric("obs.dropped", "counter", "u64");
    let error =
        registry_codegen::generate(&fixture(&document(&[entry.clone(), entry]))).unwrap_err();
    assert!(error.contains("obs.dropped"), "{error}");
}

/// SDV for the metric naming rule
/// # Brief
/// Register a metric whose name has an uppercase segment and generate.
#[test]
fn sdv_generator_rejects_metric_name_outside_naming_rule() {
    let error = registry_codegen::generate(&fixture(&document(&[metric(
        "Obs.Dropped",
        "counter",
        "u64",
    )])))
    .unwrap_err();
    assert!(error.contains("Obs.Dropped"), "{error}");
}

/// SDV for invalid kind and number combinations
/// # Brief
/// Generate each of the four rejected combinations and find the entry name in every error.
#[test]
fn sdv_generator_rejects_invalid_kind_number_combinations() {
    for (kind, number) in [
        ("counter", "i64"),
        ("counter", "f64"),
        ("observable_up_down_counter", "u64"),
        ("observable_up_down_counter", "f64"),
    ] {
        let name = format!("codeagent.test.{kind}.{number}");
        let error = registry_codegen::generate(&fixture(&document(&[metric(&name, kind, number)])))
            .unwrap_err();
        assert!(error.contains(&name), "{kind} × {number}: {error}");
    }
}

/// SDV for valid kind and number combinations
/// # Brief
/// Generate each of the five accepted combinations and expect success.
#[test]
fn sdv_generator_accepts_valid_kind_number_combinations() {
    for (kind, number) in [
        ("counter", "u64"),
        ("observable_gauge", "u64"),
        ("observable_gauge", "i64"),
        ("observable_gauge", "f64"),
        ("observable_up_down_counter", "i64"),
    ] {
        let name = format!("codeagent.test.{kind}.{number}");
        registry_codegen::generate(&fixture(&document(&[metric(&name, kind, number)])))
            .unwrap_or_else(|error| panic!("{kind} × {number}: {error}"));
    }
}

fn dimensioned(name: &str) -> String {
    format!(
        r#"{{"name":"{name}","kind":"observable_gauge","number":"u64","unit":"{{unit}}","description":"Fixture metric.","dimensions":["transport"],"source":"test fixture"}}"#
    )
}

/// SDV for a dimension that is not registered
/// # Brief
/// Reference attribute `transport` from a metric while the attribute registry is empty.
#[test]
fn sdv_generator_rejects_unknown_dimension_attribute() {
    let error =
        registry_codegen::generate(&fixture(&document(&[dimensioned("codeagent.test.queue")])))
            .unwrap_err();
    assert!(error.contains("transport"), "{error}");
}

/// SDV for a dimension that is registered for another usage
/// # Brief
/// Reference attribute `transport` while it is registered with usage `detail`.
#[test]
fn sdv_generator_rejects_non_dimension_attribute_in_dimensions() {
    let attributes = r#"{"version":"1.0","attributes":[{"name":"transport","usage":"detail","type":"enum","values":["sse"],"description":"Fixture attribute."}]}"#;
    let registry = registry_codegen::load_files(
        &document(&[dimensioned("codeagent.test.queue")]),
        attributes,
    )
    .unwrap();
    let error = registry_codegen::generate(&registry).unwrap_err();
    assert!(error.contains("transport"), "{error}");
}

/// SDV for invalid enum values
/// # Brief
/// Register attribute `transport` with an empty list, a duplicated value and the reserved value.
#[test]
fn sdv_generator_rejects_invalid_enum_values() {
    for values in ["", r#""sse","sse""#, r#""sse","other""#] {
        let attributes = format!(
            r#"{{"version":"1.0","attributes":[{{"name":"transport","usage":"dimension","type":"enum","values":[{values}],"description":"Fixture attribute."}}]}}"#
        );
        let registry = registry_codegen::load_files(
            &document(&[dimensioned("codeagent.test.queue")]),
            &attributes,
        )
        .unwrap();
        let error = registry_codegen::generate(&registry).unwrap_err();
        assert!(error.contains("transport"), "{values}: {error}");
    }
}

/// SDV for `MetricId::ObsSubscriberError`
/// # Brief
/// Resolve the identifier and compare every definition field.
#[test]
fn sdv_metric_id_resolves_subscriber_error_definition() {
    let definition = MetricId::ObsSubscriberError.definition();
    assert_eq!("obs.subscriber.error", definition.name);
    assert_eq!(InstrumentKind::Counter, definition.kind);
    assert_eq!(NumberType::U64, definition.number);
    assert_eq!("{error}", definition.unit);
    assert!(definition.dimensions.is_empty());
}

/// SDV for `MetricId::ObsSchemaViolation`
/// # Brief
/// Resolve the identifier and compare every definition field.
#[test]
fn sdv_metric_id_resolves_schema_violation_definition() {
    let definition = MetricId::ObsSchemaViolation.definition();
    assert_eq!("obs.schema.violation", definition.name);
    assert_eq!(InstrumentKind::Counter, definition.kind);
    assert_eq!(NumberType::U64, definition.number);
    assert_eq!("{violation}", definition.unit);
    assert!(definition.dimensions.is_empty());
}

/// SDV for the generated version and reserved value
/// # Brief
/// Read both constants from the generated module.
#[test]
fn sdv_generated_version_and_other_value() {
    assert_eq!("1.1", REGISTRY_VERSION);
    assert_eq!("other", OTHER_DIMENSION_VALUE);
}

/// SDV for `MetricId::CodeagentProcessUptimeSeconds`
/// # Brief
/// Resolve the identifier and compare every definition field.
#[test]
fn sdv_metric_id_resolves_memory_definitions() {
    let definition = MetricId::CodeagentProcessUptimeSeconds.definition();
    assert_eq!("codeagent.process.uptime.seconds", definition.name);
    assert_eq!(InstrumentKind::ObservableGauge, definition.kind);
    assert_eq!(NumberType::F64, definition.number);
    assert_eq!("s", definition.unit);
    let names: Vec<&str> = definition
        .dimensions
        .iter()
        .map(|attribute| attribute.name)
        .collect();
    assert_eq!(["runtime", "role", "trigger"].as_slice(), names.as_slice());
}

/// SDV for the generated attribute identifiers
/// # Brief
/// Enumerate every attribute identifier and compare the four registered names.
#[test]
fn sdv_attribute_id_covers_four_attributes() {
    let names: Vec<&str> = AttributeId::ALL.iter().map(|id| id.name()).collect();
    assert_eq!(
        ["memory_type", "runtime", "role", "trigger"],
        names.as_slice()
    );
}
