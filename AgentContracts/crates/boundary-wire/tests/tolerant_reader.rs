//! KT-2 第 8 条宽容读者在 Rust 一侧的五种未知项：信封多出的字段解码失败，上游 payload
//! 的未知字段原样保留，开放枚举的未知值取回退值，缺可选字段按缺省处理且编码时不写 `null`，
//! 未知方法与事件查不到登记。另有两侧一致的读法：可选字段显式 `null` 对不可空类型是错误、对不限类型是值，
//! 对象不接受位置数组，整数按取值读（`1.0` 即 `1`），帧按字段组合与方法登记检查，无法配对的错误回复 `id` 为 `null`。

use boundary_wire::*;
use serde_json::{Value, json};

fn hook_request(extra: Value) -> Value {
    let mut request = json!({
        "batch": ["p"],
        "hooks": ["tool.execute.before"],
        "event": "tools/call",
        "phase": "before",
        "callId": "c1",
        "data": {"args": {"path": "a"}, "upstreamOnly": {"nested": [1, 2]}},
        "undef": [],
        "pinned": [],
        "ctx": {"sessionID": "s1"},
        "budgetMs": 1000
    });
    request
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    request
}

#[test]
fn envelope_rejects_unknown_fields() {
    let error = serde_json::from_value::<HookInvokeRequest>(hook_request(json!({"extra": 1})))
        .unwrap_err()
        .to_string();
    assert!(error.contains("unknown field `extra`"), "{error}");
    let nested = json!({"ctx": {"sessionID": "s1", "extra": true}});
    assert!(serde_json::from_value::<HookInvokeRequest>(hook_request(nested)).is_err());
}

#[test]
fn upstream_payload_keeps_unknown_fields() {
    let raw = r#"{"jsonrpc":"2.0","id":1e0,"method":"hook/invoke","params":{
        "batch":["p"],"hooks":["tool.execute.before"],"event":"tools/call","phase":"before",
        "callId":"c1","data":{"upstreamOnly":[-0.0,1.0,[{"budgetMs":1.0},[-0.0]]]},
        "undef":[],"pinned":[],"ctx":{"sessionID":"s1"},"budgetMs":1e3}}"#;
    let frame = ParsedFrame::parse(raw.as_bytes())
        .unwrap()
        .validate(Direction::KernelToUnit)
        .unwrap();
    assert_eq!(frame.id, Some(Some(1)));
    let params = frame.params.unwrap();
    assert!(params["budgetMs"].is_f64());
    let request: HookInvokeRequest = serde_json::from_value(params.clone()).unwrap();
    assert_eq!(request.budget_ms, 1000);
    let encoded = serde_json::to_string(&request).unwrap();
    assert!(
        encoded.contains(r#""upstreamOnly":[-0.0,1.0,[{"budgetMs":1.0},[-0.0]]]"#),
        "{encoded}"
    );
    assert_eq!(
        serde_json::to_value(request).unwrap()["data"],
        params["data"]
    );

    let reply: JsonRpcFrame =
        serde_json::from_str(r#"{"jsonrpc":"2.0","id":1,"result":[-0.0,1.0]}"#).unwrap();
    assert_eq!(
        serde_json::to_string(&reply.result.unwrap()).unwrap(),
        "[-0.0,1.0]"
    );
}

#[test]
fn open_enums_fall_back_to_the_declared_value() {
    let decide = |value: &str| serde_json::from_value::<DecisionKind>(json!(value)).unwrap();
    assert_eq!(decide("allow"), DecisionKind::Allow);
    assert_eq!(decide("deny"), DecisionKind::Deny);
    assert_eq!(decide("maybe"), DecisionKind::Deny);
    let outcome = serde_json::from_value::<OutcomeKind>(json!("cancelled")).unwrap();
    assert_eq!(outcome, OutcomeKind::Infrastructure);
    assert_eq!(
        serde_json::to_value(OutcomeKind::NotRun).unwrap(),
        json!("not_run")
    );
    let status = serde_json::from_value::<AdapterStatusKind>(json!("experimental")).unwrap();
    assert_eq!(status, AdapterStatusKind::Unsupported);
}

#[test]
fn closed_enums_reject_unknown_values() {
    assert!(serde_json::from_value::<HookPhase>(json!("around")).is_err());
    assert!(serde_json::from_value::<PatchOp>(json!("move")).is_err());
}

#[test]
fn missing_optional_fields_take_defaults_and_are_not_written_as_null() {
    let ctx: HookContext = serde_json::from_value(json!({"sessionID": "s1"})).unwrap();
    assert_eq!(ctx.agent_id, None);
    assert_eq!(
        serde_json::to_value(&ctx).unwrap(),
        json!({"sessionID": "s1"})
    );
}

#[test]
fn unknown_methods_and_events_have_no_registration() {
    assert!(method(HOOK_INVOKE).is_some());
    assert!(method("instance/create").is_none());
    assert!(event(HOOK_INVOKE, "tools/call").is_some());
    assert!(event(EVENT_NOTIFY, "session.created").is_some());
    assert!(event(EVENT_NOTIFY, "tools/call").is_none());
    assert!(event(EVENT_NOTIFY, "session.deleted").is_some());
    assert!(event(EVENT_NOTIFY, "session.unknown").is_none());
}

#[test]
fn explicit_null_is_a_value_only_where_the_type_allows_it() {
    assert!(
        serde_json::from_value::<HookContext>(json!({"sessionID": "s1", "agentID": null})).is_err()
    );
    let patch: HookPatch =
        serde_json::from_value(json!({"op": "replace", "path": "/x", "value": null})).unwrap();
    assert_eq!(patch.value, Some(Value::Null));
    assert_eq!(serde_json::to_value(&patch).unwrap()["value"], Value::Null);
    let reply: JsonRpcFrame =
        serde_json::from_value(json!({"jsonrpc": "2.0", "id": 1, "result": null})).unwrap();
    assert_eq!(reply.shape(), Ok(Frame::Reply { id: 1 }));
}

#[test]
fn objects_are_not_read_from_positional_arrays() {
    assert!(serde_json::from_value::<HookContext>(json!(["s1"])).is_err());
    assert!(serde_json::from_value::<HookInvokeRequest>(hook_request(json!({"data": 1}))).is_err());
}

fn frame(value: Value) -> JsonRpcFrame {
    serde_json::from_value(value).unwrap()
}

#[test]
fn frames_are_checked_by_shape_and_registration() {
    let request = frame(json!({"jsonrpc": "2.0", "id": 3, "method": "unit/shutdown"}));
    assert_eq!(
        request.inbound(Direction::KernelToUnit),
        Ok(Frame::Request {
            id: 3,
            method: "unit/shutdown"
        })
    );
    assert_eq!(
        request.inbound(Direction::UnitToKernel),
        Err(FrameViolation::Misrouted)
    );
    let old = JsonRpcFrame {
        jsonrpc: "1.0".to_owned(),
        ..request.clone()
    };
    assert!(matches!(old.shape(), Err(FrameViolation::Invalid(_))));
    let mixed = frame(json!({"jsonrpc": "2.0", "id": 3, "method": "unit/shutdown", "result": {}}));
    assert!(matches!(mixed.shape(), Err(FrameViolation::Invalid(_))));
    let bare = frame(json!({"jsonrpc": "2.0", "id": 3}));
    assert!(matches!(bare.shape(), Err(FrameViolation::Invalid(_))));
    let big = JsonRpcFrame {
        id: Some(Some(MAX_FRAME_ID + 1)),
        ..request
    };
    assert!(matches!(big.shape(), Err(FrameViolation::Invalid(_))));
    let parse_error = json!({"code": -32700, "message": "bad", "data": {"code": "protocol.parse"}});
    let unpaired = frame(json!({"jsonrpc": "2.0", "id": null, "error": parse_error}));
    assert_eq!(unpaired.shape(), Ok(Frame::UnpairedError));
    // 无法配对的错误回复写 `id: null`；省略 `id` 的回复、`id` 为 null 的请求与成功回复都不合法。
    let missing = frame(json!({"jsonrpc": "2.0", "error": parse_error}));
    assert!(matches!(missing.shape(), Err(FrameViolation::Invalid(_))));
    let null_request = frame(json!({"jsonrpc": "2.0", "id": null, "method": "unit/shutdown"}));
    assert!(matches!(
        null_request.shape(),
        Err(FrameViolation::Invalid(_))
    ));
    let null_result = frame(json!({"jsonrpc": "2.0", "id": null, "result": {}}));
    assert!(matches!(
        null_result.shape(),
        Err(FrameViolation::Invalid(_))
    ));
    let unknown = frame(json!({"jsonrpc": "2.0", "method": "instance/create"}));
    assert_eq!(
        unknown.inbound(Direction::UnitToKernel),
        Err(FrameViolation::UnknownMethod)
    );
    let as_request =
        frame(json!({"jsonrpc": "2.0", "id": 4, "method": "signal/abort", "params": {}}));
    assert_eq!(
        as_request.inbound(Direction::KernelToUnit),
        Err(FrameViolation::Misrouted)
    );
}

#[derive(Debug, serde::Deserialize)]
#[serde(untagged)]
enum FixtureInput {
    Line { line: String },
    Hex { hex: String },
}

impl FixtureInput {
    fn bytes(&self) -> Vec<u8> {
        match self {
            Self::Line { line } => line.as_bytes().to_vec(),
            Self::Hex { hex } => {
                assert!(hex.len().is_multiple_of(2));
                (0..hex.len())
                    .step_by(2)
                    .map(|offset| u8::from_str_radix(&hex[offset..offset + 2], 16).unwrap())
                    .collect()
            }
        }
    }
}

fn fixture_kind(kind: &str) -> FrameKind {
    match kind {
        "request" => FrameKind::Request,
        "notification" => FrameKind::Notification,
        "reply" => FrameKind::Reply,
        "unknown" => FrameKind::Unknown,
        other => panic!("无法识别的用例类别 {other}"),
    }
}

#[test]
fn frame_decode_preserves_safe_routing_hints_on_failure() {
    #[derive(serde::Deserialize)]
    struct Case {
        #[serde(flatten)]
        input: FixtureInput,
        kind: String,
        id: Option<u64>,
        code: i32,
        reason: String,
    }

    let cases: Vec<Case> =
        serde_json::from_str(include_str!("fixtures/invalid_frames.json")).unwrap();
    for case in cases {
        let parsed = ParsedFrame::parse(&case.input.bytes());
        if case.kind == "parse" {
            let reply = parsed.unwrap_err().error_reply();
            assert_eq!(reply.shape(), Ok(Frame::UnpairedError));
            assert_eq!(reply.id, Some(case.id));
            let error = reply.error.unwrap();
            assert_eq!((error.code, error.data.code), (case.code, case.reason));
            continue;
        }
        let error = parsed
            .unwrap()
            .validate(Direction::KernelToUnit)
            .unwrap_err();
        let kind = fixture_kind(&case.kind);
        assert_eq!(
            (error.kind, error.id, error.code, error.reason),
            (kind, case.id, case.code, case.reason.as_str()),
            "{:?}",
            case.input
        );
        let reply = error.request_error_reply();
        if matches!(kind, FrameKind::Request | FrameKind::Unknown) {
            let reply = reply.unwrap_or_else(|| panic!("应回复错误：{:?}", case.input));
            let shape = case
                .id
                .map_or(Frame::UnpairedError, |id| Frame::Reply { id });
            assert_eq!(reply.shape(), Ok(shape), "{:?}", case.input);
            assert_eq!(
                serde_json::to_value(reply).unwrap(),
                json!({
                    "jsonrpc": "2.0",
                    "id": case.id,
                    "error": {
                        "code": case.code,
                        "message": error.message,
                        "data": {"code": case.reason}
                    }
                }),
                "{:?}",
                case.input
            );
        } else {
            assert!(reply.is_none(), "{:?}", case.input);
        }
    }
}

#[test]
fn oversized_frame_prefixes_use_ordinary_routing_hints() {
    #[derive(serde::Deserialize)]
    struct Case {
        #[serde(flatten)]
        input: FixtureInput,
        kind: String,
        id: Option<u64>,
    }

    let cases: Vec<Case> =
        serde_json::from_str(include_str!("fixtures/oversized_frames.json")).unwrap();
    for case in cases {
        assert_eq!(
            parse_frame_header(&case.input.bytes()),
            (fixture_kind(&case.kind), case.id),
            "{:?}",
            case.input
        );
    }
    let mut bytes = vec![b' '; MAX_FRAME_HEADER_BYTES];
    bytes.extend_from_slice(br#"{"jsonrpc":"2.0","id":7,"result":null}"#);
    assert_eq!(parse_frame_header(&bytes), (FrameKind::Unknown, None));
}

#[test]
fn error_data_uses_the_registered_code_and_preserves_details() {
    let fixture = include_str!("fixtures/error_reply.json");
    let reply = ParsedFrame::parse(fixture.as_bytes())
        .unwrap()
        .validate(Direction::UnitToKernel)
        .unwrap();
    let outbound = JsonRpcFrame::frame_too_large_reply(Some(7), 16_777_216, 16_777_217);
    assert_eq!(outbound, reply);
    assert_eq!(
        serde_json::to_value(outbound).unwrap(),
        serde_json::from_str::<Value>(fixture).unwrap()
    );

    for (data, valid) in [
        (json!({"code":"future.reason", "path":"/output"}), true),
        (json!({"code":""}), false),
        (json!({"reason":"frame.stale"}), false),
    ] {
        let error = json!({"code": -32004, "data": data, "message": "已过期"});
        let decoded = serde_json::from_value::<JsonRpcError>(error.clone());
        assert_eq!(decoded.is_ok(), valid);
        if let Ok(decoded) = decoded {
            assert_eq!(serde_json::to_value(decoded).unwrap(), error);
        }
    }
    assert!(
        serde_json::from_str::<JsonRpcFrame>(r#"{"jsonrpc":"2.0\n","id":1,"result":null}"#)
            .is_err()
    );
}

#[test]
fn integers_follow_json_schema_value_semantics() {
    // 与 TS 一侧 `JSON.parse` 后的读法一致：整数值的浮点写法是同一个整数，带小数的不是整数。
    let parsed: JsonRpcFrame = serde_json::from_str(
        r#"{"jsonrpc":"2.0","id":1.0,"error":{"code":-32602.0,"message":"x","data":{"code":"protocol.invalid_params"}}}"#,
    )
    .unwrap();
    assert_eq!(parsed.shape(), Ok(Frame::Reply { id: 1 }));
    assert_eq!(parsed.error.unwrap().code, -32602);
    let exponent: JsonRpcFrame =
        serde_json::from_str(r#"{"jsonrpc":"2.0","id":1e0,"result":{}}"#).unwrap();
    assert_eq!(exponent.shape(), Ok(Frame::Reply { id: 1 }));
    assert!(
        serde_json::from_str::<JsonRpcFrame>(r#"{"jsonrpc":"2.0","id":1.5,"result":{}}"#).is_err()
    );
    let request: HookInvokeRequest =
        serde_json::from_value(hook_request(json!({"budgetMs": 1000.0}))).unwrap();
    assert_eq!(request.budget_ms, 1000);
    assert!(
        serde_json::from_value::<HookInvokeRequest>(hook_request(json!({"budgetMs": 0.5})))
            .is_err()
    );
}

#[test]
fn every_uint64_has_an_inclusive_safe_integer_limit() {
    fn check<T: serde::de::DeserializeOwned>(template: &str, field: &str) {
        for (number, valid) in [
            ("9007199254740991", true),
            ("9007199254740992", false),
            ("9007199254740993", false),
            ("18446744073709551616", false),
            ("9.007199254740991e15", true),
            ("9.007199254740992e15", false),
            ("1e3", true),
            ("0.5", false),
            ("-1", false),
        ] {
            assert_eq!(
                serde_json::from_str::<T>(&template.replace("NUMBER", number)).is_ok(),
                valid,
                "{field}: {number}"
            );
        }
    }
    check::<JsonRpcFrame>(r#"{"jsonrpc":"2.0","id":NUMBER,"result":null}"#, "id");
    check::<EventTruncated>(
        r#"{"cursor":"e1.1","through":"e1.3","droppedCount":NUMBER,"pluginId":"p","reason":"test"}"#,
        "droppedCount",
    );
    check::<PluginLoadResponse>(r#"{"loadSeq":NUMBER,"pluginId":"p"}"#, "loadSeq");
    check::<ToolExecuteRequest>(
        r#"{"args":{},"budgetMs":NUMBER,"context":{"callId":"c","directory":"/","sessionID":"s","worktree":"/"},"pluginId":"p","tool":"t"}"#,
        "tool/execute budgetMs",
    );
    let hook = hook_request(json!({"budgetMs": "NUMBER"}))
        .to_string()
        .replace("\"NUMBER\"", "NUMBER");
    check::<HookInvokeRequest>(&hook, "hook/invoke budgetMs");
    for (number, valid) in [
        ("-2147483648", true),
        ("2147483647", true),
        ("-2147483649", false),
        ("2147483648", false),
    ] {
        let raw = format!(r#"{{"code":{number},"message":"失败","data":{{"code":"test.error"}}}}"#);
        assert_eq!(
            serde_json::from_str::<JsonRpcError>(&raw).is_ok(),
            valid,
            "error.code: {number}"
        );
    }
}

#[test]
fn unknown_enum_values_are_reported_with_their_field_path() {
    let response = json!({"plugins": [
        {"pluginId": "a", "outcome": "ok"},
        {"pluginId": "b", "outcome": "cancelled", "decision": {"kind": "maybe"}},
        {"pluginId": "c", "outcome": "skipped"}
    ]});
    let found = unknown_enum_values("HookInvokeResponse", &response);
    let paths: Vec<(&str, &str)> = found
        .iter()
        .map(|item| (item.path.as_str(), item.value.as_str()))
        .collect();
    assert_eq!(
        paths,
        [
            ("plugins[1].decision.kind", "maybe"),
            ("plugins[1].outcome", "cancelled"),
            ("plugins[2].outcome", "skipped")
        ]
    );
    assert_eq!(found[1].fallback, "infrastructure");
    let decoded: HookInvokeResponse = serde_json::from_value(response).unwrap();
    assert_eq!(decoded.plugins[2].outcome, OutcomeKind::Infrastructure);
}

#[test]
fn abort_pairs_on_the_request_id_even_when_business_ids_match() {
    let first = json!({"scope":"tool","callId":"重复","requestId":7});
    let retry = json!({"scope":"tool","callId":"重复","requestId":8});
    let decode = |value| serde_json::from_value::<AbortRequest>(value).unwrap();
    assert_eq!(decode(first.clone()).request_id, 7);
    assert_eq!(decode(retry).request_id, 8);
    assert_eq!(serde_json::to_value(decode(first.clone())).unwrap(), first);
    for id in [Value::Null, json!(7.5), json!(9_007_199_254_740_992_u64)] {
        let mut invalid = first.clone();
        invalid["requestId"] = id;
        assert!(serde_json::from_value::<AbortRequest>(invalid).is_err());
    }
    assert!(
        serde_json::from_value::<AbortRequest>(json!({"scope":"tool","callId":"重复"})).is_err()
    );
}

#[test]
fn capability_reports_carry_rebuild_disabling_and_stale_rejections() {
    for report in [
        json!({"reason": CAPABILITY_REASON_WORKER_REBUILT}),
        json!({"reason": CAPABILITY_REASON_PLUGIN_DISABLED, "pluginId":"p"}),
        json!({"reason": CAPABILITY_REASON_FRAME_STALE, "pluginId":"p", "count": 3}),
    ] {
        let decoded = serde_json::from_value::<CapabilityReport>(report.clone()).unwrap();
        assert_eq!(serde_json::to_value(decoded).unwrap(), report);
    }
}

#[test]
fn unit_shutdown_takes_an_empty_object() {
    assert_eq!(
        method(UNIT_SHUTDOWN).unwrap().params,
        Some("UnitShutdownParams")
    );
    assert!(serde_json::from_value::<UnitShutdownParams>(json!({})).is_ok());
    assert!(serde_json::from_value::<UnitShutdownParams>(json!({"unexpected": true})).is_err());
    assert!(serde_json::from_value::<UnitShutdownParams>(json!([])).is_err());
}
