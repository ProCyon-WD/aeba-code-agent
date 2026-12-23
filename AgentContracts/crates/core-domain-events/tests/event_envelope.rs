//! 事件外层：字段、默认值、生成规则和序列化结果。

use core_domain_events::{ENVELOPE_VERSION, EventEnvelope, EventVisibility};
use std::collections::BTreeMap;

const UUID: &str = "0192f0a1-7c3b-7cc8-9d2e-5a4f1b0c8e21";
const TIMESTAMP: &str = "2026-12-08T02:08:00.407Z";

#[test]
fn envelope_keeps_the_given_identity_and_fixed_fields() {
    let envelope = EventEnvelope::new(UUID, "demo/thing_completed", TIMESTAMP, 42_u32)
        .with_source("demo")
        .with_session_id("session-1")
        .with_tags(BTreeMap::from([(
            "channel".to_owned(),
            "primary".to_owned(),
        )]));
    assert_eq!(envelope.uuid, UUID);
    assert_eq!(envelope.timestamp, TIMESTAMP);
    assert_eq!(envelope.r#type, "demo/thing_completed");
    assert_eq!(envelope.source.as_deref(), Some("demo"));
    assert_eq!(envelope.version, ENVELOPE_VERSION);
    assert_eq!(envelope.version, "v1");
    assert_eq!(envelope.properties, 42);

    let value = serde_json::to_value(&envelope).unwrap();
    let mut keys = value
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect::<Vec<_>>();
    keys.sort();
    assert_eq!(
        keys,
        [
            "meta",
            "properties",
            "session_id",
            "source",
            "timestamp",
            "type",
            "uuid",
            "version",
            "visibility"
        ]
    );
    assert_eq!(value["uuid"], UUID);
    assert_eq!(value["timestamp"], TIMESTAMP);
    assert_eq!(value["type"], "demo/thing_completed");
    assert_eq!(value["source"], "demo");
    assert_eq!(value["version"], "v1");
    assert_eq!(value["meta"]["tags"]["channel"], "primary");
    assert_eq!(value["properties"], 42);
    let decoded: EventEnvelope<u32> = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, envelope);
}

#[test]
fn optional_fields_are_omitted_and_version_defaults_when_decoding() {
    let value = serde_json::to_value(EventEnvelope::new(
        UUID,
        "demo/thing_created",
        TIMESTAMP,
        (),
    ))
    .unwrap();
    let object = value.as_object().unwrap();
    for absent in ["meta", "source", "session_id", "workspace"] {
        assert!(
            object.get(absent).is_none(),
            "{absent} is not serialized when unset"
        );
    }

    let minimal = serde_json::json!({
        "uuid": UUID,
        "type": "demo/thing_created",
        "timestamp": TIMESTAMP,
        "properties": ()
    });
    let decoded: EventEnvelope<()> = serde_json::from_value(minimal).unwrap();
    assert_eq!(decoded.version, "v1");
    assert!(decoded.source.is_none());
    assert!(decoded.session_id.is_none() && decoded.workspace.is_none());
    assert!(decoded.meta.is_empty());
}

#[test]
fn workspace_is_serialized_only_when_set() {
    let value = serde_json::to_value(
        EventEnvelope::new(UUID, "demo/thing_created", TIMESTAMP, ()).with_workspace("/work/demo"),
    )
    .unwrap();
    assert_eq!(value["workspace"], "/work/demo");
    assert!(value.get("session_id").is_none());
}

#[test]
fn visibility_is_internal_unless_the_event_definition_says_otherwise() {
    let internal = EventEnvelope::new(UUID, "demo/thing_created", TIMESTAMP, ());
    assert_eq!(internal.visibility, EventVisibility::Internal);

    let public = EventEnvelope::new(UUID, "demo/thing_completed", TIMESTAMP, ())
        .with_visibility(EventVisibility::Public);
    assert_eq!(public.visibility, EventVisibility::Public);

    let value = serde_json::to_value(&public).unwrap();
    assert_eq!(value["visibility"], "public");
    let decoded: EventEnvelope<()> = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, public);

    let value = serde_json::to_value(&internal).unwrap();
    assert_eq!(value["visibility"], "internal");
    let decoded: EventEnvelope<()> = serde_json::from_value(value).unwrap();
    assert_eq!(decoded, internal);
}

#[test]
fn new_generates_a_time_ordered_id_and_current_timestamp() {
    let first = EventEnvelope::now("demo/thing_created", ());
    let second = EventEnvelope::now("demo/thing_completed", ());
    assert_eq!(first.r#type, "demo/thing_created");
    assert_eq!(first.uuid.len(), 36);
    assert_eq!(&first.uuid[14..15], "7");
    assert!(second.uuid > first.uuid);
    assert_eq!(first.timestamp.len(), 24);
    assert!(first.timestamp.ends_with('Z'));
}

#[test]
fn timestamp_helpers_use_rfc3339_milliseconds() {
    use core_domain_events::{format_rfc3339_ms, now_event_id, now_rfc3339};

    let first = now_event_id();
    let second = now_event_id();
    assert!(second > first);
    assert_eq!(format_rfc3339_ms(0), "1970-01-01T00:00:00.000Z");
    assert_eq!(format_rfc3339_ms(86_399_999), "1970-01-01T23:59:59.999Z");
    assert_eq!(
        format_rfc3339_ms(951_782_400_000),
        "2000-02-29T00:00:00.000Z"
    );
    assert_eq!(
        format_rfc3339_ms(1_709_164_800_000),
        "2024-02-29T00:00:00.000Z"
    );
    assert_eq!(
        format_rfc3339_ms(1_796_695_680_407),
        "2026-12-08T02:08:00.407Z"
    );
    assert_eq!(now_rfc3339().len(), 24);
}

#[test]
fn visibility_defaults_to_internal_when_decoding_without_the_field() {
    let legacy = serde_json::json!({
        "uuid": UUID,
        "type": "demo/thing_created",
        "timestamp": TIMESTAMP,
        "properties": ()
    });
    let decoded: EventEnvelope<()> = serde_json::from_value(legacy).unwrap();
    assert_eq!(decoded.visibility, EventVisibility::Internal);
}

#[test]
fn unknown_visibility_is_rejected_when_decoding() {
    let unknown = serde_json::json!({
        "uuid": UUID,
        "type": "demo/thing_created",
        "timestamp": TIMESTAMP,
        "visibility": "external",
        "properties": ()
    });
    assert!(serde_json::from_value::<EventEnvelope<()>>(unknown).is_err());

    let wrong_type = serde_json::json!({
        "uuid": UUID,
        "type": "demo/thing_created",
        "timestamp": TIMESTAMP,
        "visibility": true,
        "properties": ()
    });
    assert!(serde_json::from_value::<EventEnvelope<()>>(wrong_type).is_err());
}

#[test]
fn visibility_strings_are_stable() {
    assert_eq!(EventVisibility::Internal.as_str(), "internal");
    assert_eq!(EventVisibility::Public.as_str(), "public");
    assert_eq!(EventVisibility::default(), EventVisibility::Internal);
}
