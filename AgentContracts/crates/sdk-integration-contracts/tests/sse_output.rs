use core_contracts::sse_event::{EnvelopeVisibility, EventAppendInput, PublicEventEnvelope};
use serde_json::json;

#[test]
fn normalized_public_envelope_retains_identity_and_business_fields() {
    let value = json!({
        "uuid": "0192f0a1-7c3b-7cc8-9d2e-5a4f1b0c8e21",
        "type": "agent-runtime/loop.tool_call_completed",
        "visibility": "public", "timestamp": "2026-12-08T02:08:00.407Z",
        "source": "agent-runtime", "session_id": "s",
        "properties": {"session_id": "s", "call_id": "call-1", "extra": [1, 2]},
        "meta": {"tags": {"channel": "primary"}}, "version": "v1"
    });
    let envelope: PublicEventEnvelope = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(envelope.visibility, EnvelopeVisibility::Public);
    let input = EventAppendInput::from_envelope(envelope);
    assert_eq!(input.event_type, "agent-runtime/loop.tool_call_completed");
    assert_eq!(input.session_id.as_deref(), Some("s"));
    assert_eq!(input.payload, value["properties"]);
    assert_eq!(
        serde_json::to_value(input.envelope.unwrap()).unwrap(),
        value
    );
}
