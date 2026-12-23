use core_wire::{requests::config::ConfigPatch, responses::config::ConfigInfo};
use serde_json::{from_value, json, to_value};

#[test]
fn server_entries_and_policy_rules_round_trip_without_exposing_credentials_in_debug() {
    let document = json!({
        "mcpServers": {
            "market.server": {
                "type": "streamableHttp", "url": "https://example.test/mcp",
                "marketName": "memory", "metadata": {"nested": [1, false, "x"]},
                "headers": {"X-Test": "credential-marker", "X-Count": 1},
                "timeout": 15000, "disabled": false, "oauth": {}
            },
            "local": {"command": "example", "env": {"MARKER": "env-marker"}}
        },
        "allowedMcpServers": ["pattern-marker", {"serverName": "local", "extra": true}],
        "deniedMcpServers": [{"serverUrl": "https://blocked.test/*"}, "blocked"],
        "autoMemoryEnabled": true
    });
    let info: ConfigInfo = from_value(document.clone()).unwrap();
    let patch: ConfigPatch = from_value(document.clone()).unwrap();
    assert_eq!(info.auto_memory_enabled, Some(true));
    assert_eq!(to_value(&info).unwrap(), document);
    assert_eq!(to_value(&patch).unwrap(), document);
    for debug in [format!("{info:?}"), format!("{patch:?}")] {
        assert!(!debug.contains("credential-marker"));
        assert!(!debug.contains("env-marker"));
        assert!(!debug.contains("pattern-marker"));
    }
}

#[test]
fn patch_accepts_partial_server_edits_but_still_checks_the_container_and_policy() {
    let partial = json!({"mcpServers": {"existing": {"timeout": 30000}, "old": null}});
    let patch: ConfigPatch = from_value(partial.clone()).unwrap();
    assert_eq!(to_value(patch).unwrap(), partial);
    for invalid in [
        json!({"mcpServers": []}),
        json!({"autoMemoryEnabled": "true"}),
        json!({"allowedMcpServers": [42]}),
        json!({"deniedMcpServers": [{"serverName": false}]}),
    ] {
        assert!(from_value::<ConfigPatch>(invalid).is_err());
    }
}

#[test]
fn public_schemas_describe_open_server_entries_and_both_policy_shapes() {
    for schema in [
        schemars::schema_for!(ConfigInfo),
        schemars::schema_for!(ConfigPatch),
    ] {
        let schema = to_value(schema).unwrap();
        let fields = &schema["properties"];
        let servers = &fields["mcpServers"];
        assert_eq!(servers["type"], "object");
        if let Some(entry) = servers.get("additionalProperties") {
            assert!(entry == true || entry == &json!({}));
        }
        for property in ["allowedMcpServers", "deniedMcpServers"] {
            let variants = fields[property]["items"]["anyOf"].as_array().unwrap();
            assert!(variants.iter().any(|rule| rule["type"] == "string"));
            assert!(variants.iter().any(|rule| rule["type"] == "object"));
        }
    }
}

#[test]
fn incompatible_local_policies_neither_block_settings_nor_return_partial_rules() {
    for (invalid, valid) in [
        ("allowedMcpServers", "deniedMcpServers"),
        ("deniedMcpServers", "allowedMcpServers"),
    ] {
        let document = json!({
            (invalid): ["first", {"serverName": false}, "last"],
            (valid): ["working"],
            "autoMemoryEnabled": true
        });
        let info: ConfigInfo = from_value(document.clone()).unwrap();
        assert_eq!(
            to_value(info).unwrap(),
            json!({(valid): ["working"], "autoMemoryEnabled": true})
        );
        assert!(from_value::<ConfigPatch>(document).is_err());
    }
}
