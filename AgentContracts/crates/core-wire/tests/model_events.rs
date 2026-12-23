use core_wire::events::{SdkEventProperties, event::Event, global::GlobalEvent};
use serde_json::json;

#[test]
fn availability_events_round_trip_through_the_sdk_union() {
    for (kind, fields) in [
        (
            "model.permission.lost",
            json!({"model":"m","reason":"permission_lost","message":"denied"}),
        ),
        (
            "model.permission.lost",
            json!({"model":"m","reason":"model_not_in_catalog","message":"missing"}),
        ),
        ("model.permission.restored", json!({"model":"m"})),
        (
            "model.catalog.empty",
            json!({"reason":"catalog_fetch_failed","message":"offline"}),
        ),
    ] {
        let mut value = json!({"type":kind,"id":"e","properties":fields});
        value["properties"]["session_id"] = json!("s");
        let event: Event = serde_json::from_value(value.clone()).unwrap();
        let sdk_type = match &event {
            Event::EventModelPermissionLost(e) => json!(e.properties.event_type()),
            Event::EventModelPermissionRestored(e) => json!(e.properties.event_type()),
            Event::EventModelCatalogEmpty(e) => json!(e.properties.event_type()),
            _ => panic!("unexpected SDK event for {kind}"),
        };
        assert_eq!(sdk_type, kind);
        let global: GlobalEvent = serde_json::from_value(json!({
            "directory": "D:/project", "payload": value
        }))
        .unwrap();
        assert_eq!(global.payload, event);
        assert_eq!(serde_json::to_value(event).unwrap(), value);
        if kind != "model.permission.restored" {
            let mut bad = value.clone();
            bad["properties"]["reason"] = json!("unknown");
            assert!(serde_json::from_value::<Event>(bad).is_err());
        }
        value["properties"]["sessionID"] = json!("other");
        assert!(serde_json::from_value::<Event>(value.clone()).is_err());
        value["properties"]
            .as_object_mut()
            .unwrap()
            .remove("session_id");
        assert!(serde_json::from_value::<Event>(value).is_err());
    }
}

#[test]
fn availability_schemas_keep_the_required_session_id_and_event_names() {
    let schema = serde_json::to_value(schemars::schema_for!(Event)).unwrap();
    let branches = schema["oneOf"].as_array().unwrap();
    for (name, kind) in [
        ("EventModelPermissionLost", "model.permission.lost"),
        ("EventModelPermissionRestored", "model.permission.restored"),
        ("EventModelCatalogEmpty", "model.catalog.empty"),
    ] {
        let reference = format!("#/$defs/{name}");
        assert!(branches.iter().any(|branch| branch["$ref"] == reference));
        let fields = &schema["$defs"][name]["properties"];
        assert_eq!(fields["type"]["const"], kind);
        let required = fields["properties"]["required"].as_array().unwrap();
        assert!(required.contains(&json!("session_id")));
    }
}
