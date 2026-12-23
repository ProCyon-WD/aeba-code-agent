//! schema diff 门禁的定级：逐行对照模块设计 2.3.1 的表。

mod support;

use serde_json::{Value, json};
use std::collections::BTreeMap;
use support::codegen::Contract;
use support::schema_diff::{Level, bump, diff, gate};

fn contract(version: &str, types: Value, methods: Value) -> Contract {
    Contract {
        index: json!({
            "x-cordis-protocol-version": version,
            "x-cordis-frame-limit-bytes": 16,
            "x-cordis-methods": methods,
            "x-cordis-events": [{"name": "tools/call", "method": "hook/invoke"}],
            "x-cordis-error-codes": [{"name": "Stale", "code": -32004, "meaning": "过期"}]
        }),
        types: serde_json::from_value::<BTreeMap<String, Value>>(types).unwrap(),
    }
}

fn base_methods() -> Value {
    json!([{"name": "hook/invoke", "direction": "kernel-to-unit", "kind": "request", "required": true, "params": "Req", "result": null}])
}

fn base_types() -> Value {
    json!({
        "Req": {
            "description": "请求。",
            "type": "object",
            "properties": {
                "callId": {"type": "string"},
                "budgetMs": {"type": "integer", "format": "uint64"},
                "data": {"type": "object", "x-cordis-layer": "upstream", "additionalProperties": {}}
            },
            "required": ["callId"],
            "additionalProperties": false
        },
        "Decision": {"type": "string", "enum": ["allow", "deny"], "x-cordis-unknown": "deny"},
        "Phase": {"type": "string", "enum": ["before", "after"]}
    })
}

fn level_after(change: impl FnOnce(&mut Value, &mut Value)) -> Level {
    let (mut types, mut methods) = (base_types(), base_methods());
    change(&mut types, &mut methods);
    let old = contract("1.0", base_types(), base_methods());
    let new = contract("1.0", types, methods);
    diff(&old, &new)
        .iter()
        .map(|change| change.level)
        .max()
        .unwrap_or(Level::None)
}

#[test]
fn fields() {
    assert_eq!(
        level_after(|t, _| t["Req"]["properties"]["note"] = json!({"type": "string"})),
        Level::Minor
    );
    assert_eq!(
        level_after(|t, _| {
            t["Req"]["properties"]["note"] = json!({"type": "string"});
            t["Req"]["required"] = json!(["callId", "note"]);
        }),
        Level::Major
    );
    assert_eq!(
        level_after(|t, _| t["Req"]["required"] = json!(["callId", "budgetMs"])),
        Level::Major
    );
    assert_eq!(
        level_after(|t, _| t["Req"]["required"] = json!([])),
        Level::Major
    );
    assert_eq!(
        level_after(|t, _| {
            t["Req"]["properties"]
                .as_object_mut()
                .unwrap()
                .remove("budgetMs");
        }),
        Level::Major
    );
}

#[test]
fn types_and_constraints() {
    assert_eq!(
        level_after(|t, _| t["Req"]["properties"]["budgetMs"]["format"] = json!("int32")),
        Level::Major
    );
    assert_eq!(
        level_after(|t, _| t["Req"]["properties"]["callId"]["type"] = json!(["string", "null"])),
        Level::Major
    );
    assert_eq!(
        level_after(|t, _| t["Req"]["properties"]["callId"]["pattern"] = json!("^c")),
        Level::Major
    );
    assert_eq!(
        level_after(|t, _| t["Req"]["properties"]["callId"] = json!({"$ref": "#/$defs/Phase"})),
        Level::Major
    );
    assert_eq!(
        level_after(|t, _| {
            t.as_object_mut().unwrap().remove("Phase");
        }),
        Level::Major
    );
}

#[test]
fn enums() {
    assert_eq!(
        level_after(|t, _| t["Decision"]["enum"] = json!(["allow", "deny", "ask"])),
        Level::Minor
    );
    assert_eq!(
        level_after(|t, _| t["Phase"]["enum"] = json!(["before", "after", "around"])),
        Level::Major
    );
    // 旧读端没有回退值时，同一次变化里加值和加回退值，旧读端仍会拒绝新值。
    assert_eq!(
        level_after(|t, _| {
            t["Phase"]["enum"] = json!(["before", "after", "around"]);
            t["Phase"]["x-cordis-unknown"] = json!("before");
        }),
        Level::Major
    );
    assert_eq!(
        level_after(|t, _| t["Decision"]["enum"] = json!(["deny"])),
        Level::Major
    );
    assert_eq!(
        level_after(|t, _| t["Decision"]["x-cordis-unknown"] = json!("allow")),
        Level::Major
    );
    assert_eq!(
        level_after(|t, _| {
            t["Decision"]
                .as_object_mut()
                .unwrap()
                .remove("x-cordis-unknown");
        }),
        Level::Major
    );
}

#[test]
fn openness() {
    assert_eq!(
        level_after(|t, _| t["Req"]["additionalProperties"] = json!({})),
        Level::Minor
    );
    assert_eq!(
        level_after(|t, _| t["Req"]["properties"]["data"]["additionalProperties"] = json!(false)),
        Level::Major
    );
}

#[test]
fn methods_events_and_error_codes() {
    assert_eq!(
        level_after(|_, m| {
            m.as_array_mut().unwrap().push(json!({
            "name": "tool/render", "direction": "kernel-to-unit", "kind": "request", "required": false, "params": "Req", "result": null
        }))
        }),
        Level::Minor
    );
    assert_eq!(
        level_after(|_, m| {
            m.as_array_mut().unwrap().push(json!({
            "name": "tool/render", "direction": "kernel-to-unit", "kind": "request", "required": true, "params": "Req", "result": null
        }))
        }),
        Level::Major
    );
    assert_eq!(
        level_after(|_, m| m[0]["required"] = json!(false)),
        Level::Major
    );
    assert_eq!(
        level_after(|_, m| m[0]["direction"] = json!("both")),
        Level::Major
    );
    assert_eq!(
        level_after(|_, m| m[0]["result"] = json!("Req")),
        Level::Major
    );
    assert_eq!(
        level_after(|_, m| m.as_array_mut().unwrap().clear()),
        Level::Major
    );
    let old = contract("1.0", base_types(), base_methods());
    let mut new = contract("1.0", base_types(), base_methods());
    new.index["x-cordis-events"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "chat/params", "method": "hook/invoke"}));
    new.index["x-cordis-error-codes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "ChainThrown", "code": -32005, "meaning": "链抛错"}));
    assert_eq!(
        diff(&old, &new).iter().map(|c| c.level).max(),
        Some(Level::Minor)
    );
    new.index["x-cordis-events"] = json!([]);
    assert_eq!(
        diff(&old, &new).iter().map(|c| c.level).max(),
        Some(Level::Major)
    );
}

#[test]
fn notes_need_no_bump() {
    assert_eq!(
        level_after(|t, _| {
            t["Req"]["description"] = json!("改过的说明。");
            t["Req"]["properties"]["callId"]["examples"] = json!(["c1"]);
            t["Req"]["title"] = json!("Req");
        }),
        Level::None
    );
}

#[test]
fn gate_compares_against_the_declared_bump() {
    let old = contract("1.0", base_types(), base_methods());
    let mut types = base_types();
    types["Req"]["properties"]["note"] = json!({"type": "string"});
    assert!(gate(&old, &contract("1.0", types.clone(), base_methods())).is_err());
    assert!(gate(&old, &contract("1.1", types.clone(), base_methods())).is_ok());
    types["Req"]["required"] = json!(["callId", "note"]);
    let error = gate(&old, &contract("1.1", types.clone(), base_methods())).unwrap_err();
    assert!(error.contains("Req.note"), "{error}");
    assert!(bump("1.2", "1.1").is_err());
}

#[test]
fn zero_major_obeys_the_same_version_gate() {
    let old = contract("0.2", base_types(), base_methods());
    let mut types = base_types();
    types["Req"]["properties"]["note"] = json!({"type": "string"});
    assert!(gate(&old, &contract("0.3", types.clone(), base_methods())).is_ok());
    types["Req"]["required"] = json!(["callId", "note"]);
    let error = gate(&old, &contract("0.3", types.clone(), base_methods())).unwrap_err();
    assert!(error.contains("Req.note"), "{error}");
    assert!(gate(&old, &contract("1.0", types, base_methods())).is_ok());
    assert_eq!(bump("0.2", "0.3"), Ok(Level::Minor));
    assert_eq!(bump("0.2", "1.0"), Ok(Level::Major));
}

#[test]
fn reason_codes_are_open_but_their_numeric_mapping_is_versioned() {
    let with_reasons = |version, reasons| {
        let mut wire = contract(version, base_types(), base_methods());
        wire.index["x-cordis-error-codes"][0]["reasons"] = reasons;
        wire
    };
    let old = with_reasons("1.0", json!(["frame.stale"]));
    let added = json!(["frame.stale", "object.stale"]);
    assert!(gate(&old, &with_reasons("1.0", added.clone())).is_err());
    assert!(gate(&old, &with_reasons("1.1", added)).is_ok());
    let replaced = json!(["object.stale"]);
    assert!(gate(&old, &with_reasons("1.1", replaced.clone())).is_err());
    assert!(gate(&old, &with_reasons("2.0", replaced)).is_ok());
}

#[test]
fn an_error_code_keeps_its_name() {
    let old = contract("1.0", base_types(), base_methods());
    let level = |codes: Value| {
        let mut new = contract("1.0", base_types(), base_methods());
        new.index["x-cordis-error-codes"] = codes;
        diff(&old, &new)
            .iter()
            .map(|change| change.level)
            .max()
            .unwrap_or(Level::None)
    };
    // 只改说明文字不用升版本。
    assert_eq!(
        level(json!([{"name": "Stale", "code": -32004, "meaning": "请求过期"}])),
        Level::None
    );
    // 同一个码换了名字就是换了含义，旧对端会按旧含义处理。
    assert_eq!(
        level(json!([{"name": "Overloaded", "code": -32004, "meaning": "过载"}])),
        Level::Major
    );
}
