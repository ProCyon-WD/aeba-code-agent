use core_wire::{
    CreateSessionRequest, ErrorResponse, EventEnvelope, ProviderConfigModel,
    SelectSessionModelRequest, SessionModelSelection, SubmitTurnRequest,
};
use serde_json::{Value, json};
use std::path::Path;

#[test]
fn trace_request_headers_match_the_public_protocol() {
    use core_wire::requests::headers;

    assert_eq!(headers::TRACEPARENT, "traceparent");
    assert_eq!(headers::TRACESTATE, "tracestate");
    assert_eq!(headers::JOURNEY_ID, "x-codeagent-journey-id");
    assert_eq!(headers::SSE_TRACE_CONTEXT, "x-codeagent-trace-context");
    assert_eq!(headers::SSE_TRACE_CONTEXT_V1, "1");
}

#[test]
fn tui_observations_match_the_versioned_payloads() {
    use core_wire::client_observability::{Request, Response, VERSION};

    let request_schema = protocol_schema("observability/TuiObservationsRequest");
    let response_schema = protocol_schema("observability/TuiObservationsResponse");
    assert_eq!(request_schema["properties"]["version"]["const"], VERSION);
    assert_eq!(response_schema["properties"]["version"]["const"], VERSION);
    let registration = json!({
        "version": VERSION,
        "journey_id": "10000000000000000000000000000000",
        "monotonic_us": 1
    });
    let batch = json!({
        "version": VERSION,
        "journey_id": registration["journey_id"],
        "monotonic_us": 3,
        "activation_epoch": "epoch",
        "ack": 0,
        "dropped_through": 1,
        "records": [{
            "seq": 2, "monotonic_us": 2, "trace_id": "trace", "span_id": "span",
            "parent_span_id": "parent", "name": "GET /api/v2/event", "phase": "end",
            "outcome": "completed", "duration_us": 1, "status": 200, "result_kind": "assistant_text",
            "count": 1
        }],
        "close": true
    });
    let response = json!({
        "version": VERSION, "activation_epoch": "epoch", "ack": 2, "rejected": 0,
        "grants": [{
            "sampled": true, "trace_id": "trace", "root_span_id": "root",
            "client_span_id": "client"
        }]
    });

    assert_keys_match(&batch, &request_schema);
    assert_keys_match(&batch["records"][0], &request_schema["$defs"]["record"]);
    assert_keys_match(&response, &response_schema);
    assert_keys_match(&response["grants"][0], &response_schema["$defs"]["grant"]);
    for value in [registration, batch] {
        let request: Request = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(request).unwrap(), value);
    }
    let decoded: Response = serde_json::from_value(response.clone()).unwrap();
    assert_eq!(serde_json::to_value(decoded).unwrap(), response);
}

fn assert_keys_match(value: &Value, schema: &Value) {
    let keys = |object: &Value| {
        object
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(keys(value), keys(&schema["properties"]));
}

#[test]
fn commands_omit_absent_fields_and_reject_unknown_inputs() {
    let command: CreateSessionRequest = serde_json::from_value(json!({
        "request_id": "r", "idempotency_key": "k", "title": "session"
    }))
    .unwrap();
    let encoded = serde_json::to_value(command).unwrap();
    assert!(encoded.get("session_id").is_none());
    assert_eq!(encoded["request_id"], "r");
    assert!(
        serde_json::from_value::<SubmitTurnRequest>(json!({
            "request_id": "r", "idempotency_key": "k", "input": "hello", "unexpected": true
        }))
        .is_err()
    );
}

#[test]
fn a_turn_omits_its_model_until_explicitly_selected() {
    let mut request = json!({"request_id":"r", "idempotency_key":"k", "input":"hello"});
    let command: SubmitTurnRequest = serde_json::from_value(request.clone()).unwrap();
    assert!(
        serde_json::to_value(command)
            .unwrap()
            .get("model")
            .is_none()
    );

    let model = json!({"provider_id":"gateway", "model_id":"vendor/chat"});
    request["model"] = model.clone();
    let command: SubmitTurnRequest = serde_json::from_value(request).unwrap();
    assert_eq!(serde_json::to_value(command).unwrap()["model"], model);
    let submit_schema = protocol_schema("client/SubmitTurnRequest");
    assert!(
        !submit_schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("model"))
    );
    let model_schema = &submit_schema["$defs"]["model_reference"];
    assert!(
        model
            .as_object()
            .unwrap()
            .keys()
            .all(|key| model_schema["properties"].get(key).is_some())
    );
    let restore: SelectSessionModelRequest =
        serde_json::from_value(json!({"selection":{"kind":"default"}})).unwrap();
    assert!(matches!(restore.selection, SessionModelSelection::Default));
    let restore_schema = protocol_schema("client/SelectSessionModelRequest");
    assert!(
        restore_schema["properties"]["selection"]["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .any(|choice| choice["properties"]["kind"]["const"] == "default")
    );
}

fn protocol_schema(name: &str) -> Value {
    let relative = Path::new("contracts/schemas/codeagent/v1").join(format!("{name}.schema.json"));
    let schema = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|root| root.join(&relative))
        .find(|file| file.is_file())
        .unwrap_or_else(|| panic!("missing protocol schema {name}"));
    serde_json::from_slice(&std::fs::read(schema).unwrap()).unwrap()
}

#[test]
fn provider_model_metadata_is_additive() {
    let active: ProviderConfigModel = serde_json::from_value(json!({})).unwrap();
    assert_eq!(serde_json::to_value(active).unwrap(), json!({}));
    let disabled = json!({"disabled":true, "disabled_reason":"provider_disabled"});
    let model: ProviderConfigModel = serde_json::from_value(disabled.clone()).unwrap();
    assert_eq!(serde_json::to_value(model).unwrap(), disabled);
}

#[test]
fn event_payload_distinguishes_json_null_from_an_absent_field() {
    let mut value = json!({
        "event_id": "e", "event_type": "TurnCompleted", "event_version": 1,
        "durability": "durable", "session_id": "s", "sequence": 1,
        "cursor": "s:1", "occurred_at": "2026-11-26T00:00:00Z"
    });
    let absent: EventEnvelope = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(absent.payload, None);
    assert!(
        serde_json::to_value(absent)
            .unwrap()
            .get("payload")
            .is_none()
    );
    value["payload"] = Value::Null;
    let explicit: EventEnvelope = serde_json::from_value(value).unwrap();
    assert_eq!(explicit.payload, Some(Value::Null));
    assert_eq!(
        serde_json::to_value(explicit).unwrap()["payload"],
        Value::Null
    );
}

#[test]
fn error_status_overrides_keep_the_same_public_identity_and_retry_fields() {
    let value = serde_json::to_value(
        ErrorResponse::new("permission_denied", "denied", false)
            .with_status(401_u16)
            .with_request_id("r"),
    )
    .unwrap();
    assert_eq!(value["type"], "https://codeagent/errors/permission_denied");
    assert_eq!(value["status"], 401);
    assert_eq!(value["request_id"], "r");
    assert_eq!(value["retryable"], false);
    assert!(value["retry_after"].is_null());
}

#[test]
fn serialized_durable_and_transient_envelopes_match_their_schema_fields() {
    let cases = [
        (
            "durable",
            "sequence",
            "cursor",
            include_str!("../../../contracts/schemas/codeagent/v1/common/DurableEvent.schema.json"),
        ),
        (
            "transient",
            "stream_sequence",
            "unused",
            include_str!(
                "../../../contracts/schemas/codeagent/v1/common/TransientSignal.schema.json"
            ),
        ),
    ];
    for (durability, sequence, cursor, schema) in cases {
        let mut value = json!({"event_id":"e", "event_type":"TurnCompleted", "event_version":1,
            "durability":durability, "session_id":"s", "occurred_at":"2026-11-27T00:00:00Z", "payload":null});
        value[sequence] = json!(1);
        if cursor == "cursor" {
            value[cursor] = json!("s:1");
        }
        let event: EventEnvelope = serde_json::from_value(value.clone()).unwrap();
        let encoded = serde_json::to_value(event).unwrap();
        let schema: Value = serde_json::from_str(schema).unwrap();
        for key in encoded.as_object().unwrap().keys() {
            assert!(
                schema["properties"].get(key).is_some(),
                "additional field {key}"
            );
        }
        for required in schema["required"].as_array().unwrap() {
            assert!(encoded.get(required.as_str().unwrap()).is_some());
        }
        assert_eq!(
            encoded["durability"],
            schema["properties"]["durability"]["const"]
        );
        assert_eq!(encoded["payload"], Value::Null);
        assert_eq!(encoded[sequence], 1);
        assert!(encoded.get("payload_json").is_none());
        assert!(encoded.get("payload_digest").is_none());
        if durability == "durable" {
            assert!(encoded.get("stream_sequence").is_none());
        } else {
            assert!(encoded.get("sequence").is_none());
            assert!(encoded.get("cursor").is_none());
        }
    }
}

#[test]
fn legacy_projection_payload_is_normalized_when_encoded_for_public_transport() {
    let event: EventEnvelope = serde_json::from_value(json!({
        "event_id":"e", "event_type":"x", "event_version":1, "durability":"durable",
        "session_id":"s", "sequence":1, "cursor":"s:1", "occurred_at":"2026-11-27T00:00:00Z",
        "payload_json":"{\"answer\":42}", "payload_digest":"legacy-only"
    }))
    .unwrap();
    let encoded = serde_json::to_value(event).unwrap();
    assert_eq!(encoded["payload"], json!({"answer":42}));
    assert!(encoded.get("payload_json").is_none());
    assert!(encoded.get("payload_digest").is_none());
}

#[test]
fn both_sse_subscriptions_share_the_published_trace_metadata_schema() {
    let global = protocol_schema("sse/GlobalEvent");
    assert_eq!(
        global["properties"]["payload"]["$ref"],
        "SseDataFrame.schema.json"
    );
    let frame = protocol_schema("sse/SseDataFrame");
    assert_eq!(frame["required"], json!(["id", "type", "properties"]));
    assert_eq!(frame["additionalProperties"], false);
    let metadata = &frame["properties"]["metadata"];
    let generated = json!(schemars::schema_for!(
        core_wire::events::sse::SseTraceMetadata
    ));
    for key in ["type", "properties", "required", "additionalProperties"] {
        assert_eq!(generated[key], metadata[key], "SSE metadata drift in {key}");
    }
}
