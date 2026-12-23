use core_wire::{events, requests, responses};
use serde_json::{from_value, json, to_value};

#[test]
fn sse_queries_accept_directory_alias_and_reject_ambiguous_routing() {
    use requests::event::{EventSubscribeQuery, GlobalEventQuery};
    let query =
        from_value::<EventSubscribeQuery>(json!({"workspace":"C:/work", "cursor":"opaque"}))
            .unwrap();
    assert_eq!(query.workspace.as_deref(), Some("C:/work"));
    let alias = from_value::<EventSubscribeQuery>(json!({"directory":"C:/work"})).unwrap();
    assert_eq!(alias.directory.as_deref(), Some("C:/work"));
    assert!(alias.workspace.is_none());
    assert_eq!(query.cursor.as_deref(), Some("opaque"));
    for invalid in [
        json!({}),
        json!({"directory":"C:/work", "workspace":"C:/work"}),
        json!({"workspace":"C:/work", "session_id":"s"}),
        json!({"workspace":"C:/work", "cursor":null}),
    ] {
        assert!(from_value::<EventSubscribeQuery>(invalid).is_err());
    }
    assert_eq!(
        to_value(from_value::<GlobalEventQuery>(json!({})).unwrap()).unwrap(),
        json!({})
    );
    assert!(from_value::<GlobalEventQuery>(json!({"workspace":null})).is_err());
    assert!(from_value::<GlobalEventQuery>(json!({"directory":"C:/work"})).is_err());
}

#[test]
fn global_sse_directory_is_a_required_nullable_key() {
    use events::global::GlobalEvent;
    let payload = json!({"id":"journal:1", "type":"session.idle", "properties":{"sessionID":"s", "runningSubagents":0.0}});
    for workspace in [json!(null), json!("C:/work")] {
        let wire = json!({"directory":workspace, "payload":payload});
        assert_eq!(
            to_value(from_value::<GlobalEvent>(wire.clone()).unwrap()).unwrap(),
            wire
        );
    }
    assert!(from_value::<GlobalEvent>(json!({"payload":payload})).is_err());
    assert!(
        from_value::<GlobalEvent>(
            json!({"directory":null,"payload":payload,"workspace":"C:/work"})
        )
        .is_err()
    );
    assert!(
        from_value::<GlobalEvent>(json!({"directory":null,"payload":payload,"project":"p"}))
            .is_err()
    );
    let schema = to_value(schemars::schema_for!(GlobalEvent)).unwrap();
    assert!(
        schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("directory"))
    );
    assert_eq!(
        schema["properties"]["directory"]["type"],
        json!(["string", "null"])
    );
}

#[test]
fn published_sse_query_schemas_match_the_rust_wire_shapes() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .find(|directory| directory.join("contracts/schemas").is_dir())
        .unwrap();
    for (name, generated) in [
        (
            "EventSubscribeQuery",
            to_value(schemars::schema_for!(requests::event::EventSubscribeQuery)).unwrap(),
        ),
        (
            "GlobalEventQuery",
            to_value(schemars::schema_for!(requests::event::GlobalEventQuery)).unwrap(),
        ),
    ] {
        let source = std::fs::read_to_string(root.join(format!(
            "contracts/schemas/codeagent/v1/sse/{name}.schema.json"
        )))
        .unwrap();
        let published: serde_json::Value = serde_json::from_str(&source).unwrap();
        for key in [
            "type",
            "properties",
            "required",
            "additionalProperties",
            "oneOf",
        ] {
            assert_eq!(published[key], generated[key], "schema drift in {key}");
        }
    }
}

#[test]
fn published_sse_response_schemas_match_outer_keys_and_directory_nullability() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .find(|directory| directory.join("contracts/schemas").is_dir())
        .unwrap();
    let source = std::fs::read_to_string(
        root.join("contracts/schemas/codeagent/v1/sse/GlobalEvent.schema.json"),
    )
    .unwrap();
    let published: serde_json::Value = serde_json::from_str(&source).unwrap();
    let generated = to_value(schemars::schema_for!(events::global::GlobalEvent)).unwrap();
    let keys = |schema: &serde_json::Value| {
        schema["properties"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
    };
    let required = |schema: &serde_json::Value| {
        from_value::<std::collections::BTreeSet<String>>(schema["required"].clone()).unwrap()
    };
    assert_eq!(keys(&published), keys(&generated));
    assert_eq!(required(&published), required(&generated));
    assert_eq!(
        published["properties"]["directory"],
        generated["properties"]["directory"]
    );
    assert_eq!(
        published["additionalProperties"],
        generated["additionalProperties"]
    );
}

#[test]
fn negotiated_sse_data_preserves_legacy_events_and_replayed_context() {
    use events::sse::{GlobalSseDataFrame, SseDataFrame};

    let mut data = json!({
        "id":"journal:9", "type":"session.completed",
        "properties":{"sessionID":"sess-1", "promptID":"prompt-1", "reason":"completed"}
    });
    let legacy = from_value::<SseDataFrame>(data.clone()).unwrap();
    assert!(legacy.metadata.is_none());
    assert_eq!(to_value(&legacy).unwrap(), data);
    let global = json!({"directory":null,"payload":data});
    assert_eq!(
        to_value(from_value::<GlobalSseDataFrame>(global.clone()).unwrap()).unwrap(),
        global
    );

    data["metadata"] = json!({
        "traceparent":"00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
        "tracestate":"vendor=state", "session_id":"sess-1", "turn_id":"turn-1",
        "operation_id":"op-1", "agent_id":"agent-1"
    });
    let frame = from_value::<SseDataFrame>(data.clone()).unwrap();
    assert_eq!(frame.event, legacy.event);
    assert_eq!(to_value(&frame).unwrap(), data);
    let global = json!({"directory":"C:/work", "payload":data});
    let replay = from_value::<GlobalSseDataFrame>(global.clone()).unwrap();
    assert_eq!(replay.payload, frame);
    assert_eq!(to_value(replay).unwrap(), global);
}

#[test]
fn sse_context_is_optional_but_has_a_closed_wire_shape() {
    use events::sse::{GlobalSseDataFrame, SseDataFrame};

    let mut data = json!({"id":"journal:1", "type":"session.idle",
        "properties":{"sessionID":"s", "runningSubagents":0.0}});
    for invalid in [
        json!(null),
        json!({}),
        json!({"traceparent":false}),
        json!({"traceparent":"parent","turn_id":null}),
        json!({"traceparent":"parent","journey_id":"foreign"}),
    ] {
        data["metadata"] = invalid;
        assert!(from_value::<SseDataFrame>(data.clone()).is_err());
    }
    // A malformed W3C value must still allow processing the typed business event.
    data["metadata"] = json!({"traceparent":"invalid"});
    let frame = from_value::<SseDataFrame>(data.clone()).unwrap();
    assert_eq!(to_value(frame).unwrap(), data);
    assert!(from_value::<GlobalSseDataFrame>(json!({"payload":data})).is_err());
    assert!(
        from_value::<GlobalSseDataFrame>(json!({"directory":null,"payload":data,"metadata":{}}))
            .is_err()
    );
    data["extra"] = json!(true);
    assert!(from_value::<SseDataFrame>(data).is_err());
    for control in [
        json!({"interval_ms":1000}),
        json!({"cursor":"cursor","replayComplete":true}),
    ] {
        assert!(from_value::<SseDataFrame>(control).is_err());
    }
}

#[test]
fn received_sse_metadata_is_best_effort_for_ordinary_and_global_events() {
    use events::sse::{GlobalSseDataFrame, SseDataFrame};

    let mut data = json!({"id":"journal:1", "type":"session.idle",
        "properties":{"sessionID":"s", "runningSubagents":0.0}});
    let legacy = SseDataFrame::decode_received(&data.to_string()).unwrap();
    assert!(legacy.metadata.is_none());
    let global =
        GlobalSseDataFrame::decode_received(&json!({"directory":null,"payload":data}).to_string())
            .unwrap();
    assert_eq!(global.payload, legacy);

    for invalid in [
        json!(null),
        json!(false),
        json!([]),
        json!(["parent"]),
        json!("metadata"),
        json!(42),
        json!({}),
        json!({"traceparent":false}),
        json!({"traceparent":"parent","turn_id":null}),
        json!({"traceparent":"parent","session_id":[]}),
    ] {
        data["metadata"] = invalid;
        assert_eq!(
            SseDataFrame::decode_received(&data.to_string()).unwrap(),
            legacy
        );
        assert_eq!(
            GlobalSseDataFrame::decode_received(
                &json!({"directory":"C:/work","payload":data}).to_string()
            )
            .unwrap()
            .payload,
            legacy
        );
        assert!(from_value::<SseDataFrame>(data.clone()).is_err());
    }

    data["metadata"] = json!({
        "traceparent":"00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01",
        "tracestate":"vendor=state", "session_id":"s", "turn_id":"t", "agent_id":"a",
        "operation_id":"o", "future_extension":{"nested":[null,true]}
    });
    let frame = SseDataFrame::decode_received(&data.to_string()).unwrap();
    assert_eq!(frame.event, legacy.event);
    assert_eq!(
        frame.metadata.as_ref().unwrap().tracestate.as_deref(),
        Some("vendor=state")
    );
    let global = GlobalSseDataFrame::decode_received(
        &json!({"directory":"C:/work","payload":data}).to_string(),
    )
    .unwrap();
    assert_eq!(global.workspace.as_deref(), Some("C:/work"));
    assert_eq!(global.payload, frame);
    assert_eq!(
        GlobalSseDataFrame::decode_received_metadata(
            &json!({"directory":"C:/work","payload":data}).to_string()
        ),
        frame.metadata
    );
    let mut future = data.clone();
    future["type"] = json!("future.event");
    assert!(SseDataFrame::decode_received(&future.to_string()).is_err());
    assert_eq!(
        SseDataFrame::decode_received_metadata(&future.to_string()),
        frame.metadata
    );
    assert!(from_value::<SseDataFrame>(data.clone()).is_err());
    data["metadata"]
        .as_object_mut()
        .unwrap()
        .remove("future_extension");
    assert_eq!(to_value(&frame).unwrap(), data);
    assert_eq!(from_value::<SseDataFrame>(data).unwrap(), frame);
}

#[test]
fn received_sse_data_preserves_business_validation_and_discards_duplicate_metadata() {
    use events::sse::{GlobalSseDataFrame, SseDataFrame};

    let business = r#""id":"journal:1","type":"session.idle","properties":{"sessionID":"s","runningSubagents":0}"#;
    let legacy = SseDataFrame::decode_received(&format!("{{{business}}}")).unwrap();
    for metadata in [
        r#""metadata":{"traceparent":"a"},"metadata":{"traceparent":"b"}"#,
        r#""metadata":{"traceparent":"a","traceparent":"b"}"#,
        r#""metadata":{"traceparent":"a","turn_id":"t","turn_id":"t"}"#,
    ] {
        let data = format!("{{{business},{metadata}}}");
        assert_eq!(SseDataFrame::decode_received(&data).unwrap(), legacy);
        assert!(SseDataFrame::decode_received_metadata(&data).is_none());
        assert_eq!(
            GlobalSseDataFrame::decode_received(&format!(
                r#"{{"directory":null,"payload":{data}}}"#
            ))
            .unwrap()
            .payload,
            legacy
        );
    }

    for data in [
        r#"{"id":"a","id":"b","type":"session.idle","properties":{"sessionID":"s","runningSubagents":0}}"#.to_owned(),
        r#"{"id":"a","type":"session.idle","properties":{"sessionID":"s","sessionID":"t","runningSubagents":0}}"#.to_owned(),
        r#"{"id":"a","type":"session.idle","properties":{"sessionID":"s","runningSubagents":false}}"#.to_owned(),
        r#"{"id":"a","type":"session.idle","properties":{"sessionID":"s","runningSubagents":0,"future_business_field":true}}"#.to_owned(),
        r#"{"interval_ms":1000,"metadata":{"traceparent":"a"}}"#.to_owned(),
        r#"{"cursor":"cursor","replayComplete":true,"metadata":null}"#.to_owned(),
        format!(r#"{{{business},"extra":true,"metadata":null}}"#),
    ] {
        assert!(SseDataFrame::decode_received(&data).is_err(), "{data}");
        assert!(GlobalSseDataFrame::decode_received(&format!(r#"{{"directory":null,"payload":{data}}}"#)).is_err(), "{data}");
    }
    for directory in [
        r#""directory":true,"#,
        r#""directory":null,"directory":"other","#,
        r#""#,
    ] {
        assert!(
            GlobalSseDataFrame::decode_received(&format!(
                r#"{{{directory}"payload":{{{business}}}}}"#
            ))
            .is_err()
        );
    }
    assert!(
        GlobalSseDataFrame::decode_received(&format!(
            r#"{{"directory":null,"payload":{{{business}}},"metadata":null}}"#
        ))
        .is_err()
    );
    assert!(GlobalSseDataFrame::decode_received(&format!(r#"[null,{{{business}}}]"#)).is_err());
    assert!(SseDataFrame::decode_received(&format!("{{{business}}}{{}} ")).is_err());
}

#[test]
fn prompt_status_parameters_and_response_use_the_openapi_wire_names() {
    let path: requests::prompt::SessionPromptStatusPath =
        from_value(json!({"sessionID": "session-1", "promptID": "prompt-1"})).unwrap();
    assert_eq!(path.session_id, "session-1");
    assert_eq!(path.prompt_id, "prompt-1");

    let query: requests::prompt::SessionPromptStatusQuery =
        from_value(json!({"workspace": "workspace-1"})).unwrap();
    assert_eq!(query.workspace.as_deref(), Some("workspace-1"));
    assert!(query.directory.is_none());

    let response: responses::prompt::SessionPromptStatusResponse200 =
        from_value(json!({"status": "running"})).unwrap();
    assert_eq!(
        response.status,
        responses::prompt::PromptStatusResponseStatus::Running
    );
    assert_eq!(to_value(response).unwrap(), json!({"status": "running"}));
}

#[test]
fn workspace_trust_by_directory_uses_the_wire_names() {
    let query: requests::workspace::WorkspacesTrustQuery =
        from_value(json!({"directory": "/projects/a"})).unwrap();
    assert_eq!(query.directory, "/projects/a");
    assert_eq!(
        to_value(query).unwrap(),
        json!({"directory": "/projects/a"})
    );
    assert!(
        from_value::<requests::workspace::WorkspacesTrustQuery>(json!({"path": "/projects/a"}))
            .is_err()
    );

    let update: requests::workspace::WorkspacesTrustUpdateBody =
        from_value(json!({"directory": "/projects/a", "trusted": true})).unwrap();
    assert!(update.trusted);
    assert_eq!(
        to_value(update).unwrap(),
        json!({"directory": "/projects/a", "trusted": true})
    );
    assert!(
        from_value::<requests::workspace::WorkspacesTrustUpdateBody>(
            json!({"directory": "/projects/a"})
        )
        .is_err()
    );

    let state: responses::workspace::WorkspacesTrustQueryResponse200 = from_value(json!({
        "trusted": true,
        "directory": "/projects/a",
        "risks": [{"key": "hooks", "title": "Hooks", "detected": true, "sources": ["/projects/a/.cac/settings.json"]}]
    }))
    .unwrap();
    assert!(state.trusted);
    assert_eq!(state.risks.len(), 1);
}
#[test]
fn optional_nullable_fields_distinguish_null_from_missing() {
    use requests::session::SessionUpdateRequest;

    let missing = from_value::<SessionUpdateRequest>(json!({})).unwrap();
    let clear = from_value::<SessionUpdateRequest>(json!({"tag": null})).unwrap();
    assert_eq!(missing.tag, None);
    assert_eq!(clear.tag, Some(None));
    assert_eq!(to_value(missing).unwrap(), json!({}));
    assert_eq!(to_value(clear).unwrap(), json!({"tag": null}));
    assert!(from_value::<SessionUpdateRequest>(json!({"title": null})).is_err());
}

#[test]
fn shared_sse_event_decodes_by_its_wire_discriminator() {
    let wire = json!({
        "id": "event-1",
        "type": "session.idle",
        "properties": {"sessionID": "session-1", "runningSubagents": 0.0}
    });

    let event = from_value::<events::event::Event>(wire.clone()).unwrap();
    assert!(matches!(event, events::event::Event::EventSessionIdle(_)));
    assert_eq!(to_value(event).unwrap(), wire);
}

#[test]
fn session_goal_updated_decodes_by_its_wire_discriminator_and_keeps_an_empty_goal() {
    use events::session::EventSessionGoalUpdated;

    // 目标被清除时 `goal` 为 null；输出时这个键始终存在，不会因为取值为空而省略。
    let cleared = json!({
        "id": "event-1",
        "type": "session.goal.updated",
        "properties": {"sessionID": "session-1", "goal": null}
    });
    let event = from_value::<events::event::Event>(cleared.clone()).unwrap();
    assert!(matches!(
        event,
        events::event::Event::EventSessionGoalUpdated(_)
    ));
    assert_eq!(to_value(event).unwrap(), cleared);

    let goal = json!({
        "threadId": "session-1",
        "goalId": "goal-1",
        "objective": "完成迁移",
        "status": "active",
        "tokenBudget": null,
        "tokensUsed": 0.0,
        "timeUsedSeconds": 0.0,
        "turnsEvaluated": 0.0,
        "createdAt": 1.0,
        "updatedAt": 1.0
    });
    let mut set = cleared.clone();
    set["properties"]["goal"] = goal;
    let event = from_value::<EventSessionGoalUpdated>(set).unwrap();
    assert_eq!(event.properties.session_id, "session-1");
    assert_eq!(
        event.properties.goal.as_ref().unwrap().objective,
        "完成迁移"
    );
    // 目标对象的序列化形状沿用 ThreadGoalValue：旧数据没有的 revision 输出时补成 0。
    let encoded = to_value(event).unwrap();
    assert_eq!(encoded["type"], "session.goal.updated");
    assert_eq!(encoded["properties"]["sessionID"], "session-1");
    assert_eq!(encoded["properties"]["goal"]["revision"], json!(0.0));
}

#[test]
fn internal_agent_add_preserves_optional_fields_and_rejects_unknown_scopes() {
    use core_wire::requests::agent::AgentAddRequest;
    let minimal = json!({"agentId": "reviewer"});
    let request: AgentAddRequest = from_value(minimal.clone()).unwrap();
    assert_eq!(request.agent_id, "reviewer");
    assert!(request.scope.is_none());
    assert_eq!(to_value(request).unwrap(), minimal);
    assert!(
        from_value::<AgentAddRequest>(json!({"agentId": "reviewer", "scope": "invalid"})).is_err()
    );
}

#[test]
fn subagent_recovery_error_type_includes_process_crashed() {
    use responses::session::{RecoveryCandidateErrorType, RecoveryStatusEntryErrorType};

    assert_eq!(
        to_value(RecoveryCandidateErrorType::ProcessCrashed).unwrap(),
        json!("process_crashed")
    );
    assert_eq!(
        from_value::<RecoveryStatusEntryErrorType>(json!("process_crashed")).unwrap(),
        RecoveryStatusEntryErrorType::ProcessCrashed
    );
}

#[test]
fn update_prepare_frames_round_trip_without_a_download_path() {
    use events::update::UpdatePrepareEvent;

    for frame in [
        json!({"type":"progress", "percent":50.0, "downloaded":128.0, "total":256.0}),
        json!({"type":"complete", "success":true, "message":"ready", "should_exit":true}),
    ] {
        let event = from_value::<UpdatePrepareEvent>(frame.clone()).unwrap();
        assert_eq!(to_value(event).unwrap(), frame);
    }
    let download_complete = json!({
        "type":"complete", "success":true, "message":"ready", "local_path":"update.zip"
    });
    assert!(from_value::<UpdatePrepareEvent>(download_complete).is_err());
}

#[test]
fn session_queries_accept_the_parent_and_sub_session_switches() {
    use requests::session::{
        SessionGetQuery, SessionListQuery, SessionListQueryWithSubSession,
        SessionListQueryWithSubSessionVariant2,
    };

    let get: SessionGetQuery = from_value(json!({"parentSessionId": "parent-1"})).unwrap();
    assert_eq!(get.parent_session_id.as_deref(), Some("parent-1"));
    assert!(get.directory.is_none());
    assert_eq!(
        to_value(get).unwrap(),
        json!({"parentSessionId": "parent-1"})
    );
    assert!(from_value::<SessionGetQuery>(json!({"parent_session_id": "parent-1"})).is_err());

    let listed: SessionListQuery = from_value(json!({"withSubSession": true})).unwrap();
    assert_eq!(
        listed.with_sub_session,
        Some(SessionListQueryWithSubSession::Variant1(true))
    );
    let spelled: SessionListQuery = from_value(json!({"withSubSession": "true"})).unwrap();
    assert_eq!(
        spelled.with_sub_session,
        Some(SessionListQueryWithSubSession::Variant2(
            SessionListQueryWithSubSessionVariant2::True
        ))
    );
    // 缺省省略：不带开关时序列化结果不含该键，行为与未加该参数时一致。
    let default: SessionListQuery = from_value(json!({})).unwrap();
    assert!(default.with_sub_session.is_none());
    assert_eq!(to_value(default).unwrap(), json!({}));
}

/// 消息端点的父会话断言：线上名 `parentSessionId`，可选，缺省不出现。
#[test]
fn session_messages_query_accepts_the_parent_assertion() {
    use requests::session::SessionMessagesQuery;

    let query: SessionMessagesQuery = from_value(json!({"parentSessionId": "parent-1"})).unwrap();
    assert_eq!(query.parent_session_id.as_deref(), Some("parent-1"));
    assert!(query.limit.is_none());
    assert_eq!(
        to_value(query).unwrap(),
        json!({"parentSessionId": "parent-1"})
    );
    // 线上名是 camelCase：snake_case 形状必须被拒绝（与同组既有参数一致）。
    assert!(from_value::<SessionMessagesQuery>(json!({"parent_session_id": "parent-1"})).is_err());
    // 缺省省略：不带断言时序列化结果不含该键。
    let default: SessionMessagesQuery = from_value(json!({})).unwrap();
    assert!(default.parent_session_id.is_none());
    assert_eq!(to_value(default).unwrap(), json!({}));
}

#[test]
fn session_response_carries_the_parent_type_only_when_recorded() {
    use responses::session::{Session, SessionParentType};

    let base = json!({
        "id": "child-1",
        "slug": "child-1",
        "projectID": "default",
        "directory": "C:/work",
        "title": "child",
        "version": "1.0.0",
        "time": {"created": 1.0},
        "parentID": "parent-1",
        "parentType": "parent"
    });
    let session: Session = from_value(base.clone()).unwrap();
    assert_eq!(session.parent_type, Some(SessionParentType::Parent));
    assert_eq!(to_value(session).unwrap(), base);

    let with_fork_root = json!({
        "id": "fork-1",
        "slug": "fork-1",
        "projectID": "default",
        "directory": "C:/work",
        "title": "fork",
        "version": "1.0.0",
        "time": {"created": 1.0},
        "parentID": "source-1",
        "parentType": "fork_root"
    });
    let forked: Session = from_value(with_fork_root).unwrap();
    assert_eq!(forked.parent_type, Some(SessionParentType::ForkRoot));

    // 旧数据没有 parentType：键必须省略，不能输出 null（可选字段用 present 解析）。
    let legacy = json!({
        "id": "root-1",
        "slug": "root-1",
        "projectID": "default",
        "directory": "C:/work",
        "title": "root",
        "version": "1.0.0",
        "time": {"created": 1.0}
    });
    let root: Session = from_value(legacy.clone()).unwrap();
    assert_eq!(root.parent_type, None);
    assert_eq!(to_value(root).unwrap(), legacy);
    assert!(from_value::<Session>(json!({"parentType": null})).is_err());
}

#[test]
fn providers_catalog_preserves_open_source_fields() {
    use responses::config::ProviderConfigProvidersResult;
    for value in [
        json!({"providers":[],"default":{}}),
        json!({"providers":[],"default":{},"catalog_status":{"load":2}}),
    ] {
        let decoded = from_value::<ProviderConfigProvidersResult>(value.clone()).unwrap();
        assert_eq!(to_value(decoded).unwrap(), value);
    }
    let mut result =
        from_value::<ProviderConfigProvidersResult>(json!({"providers":[],"default":{}})).unwrap();
    result
        .source_fields
        .insert("providers".into(), json!("reserved"));
    result
        .source_fields
        .insert("default".into(), json!("reserved"));
    assert!(to_value(result).is_err());
    assert_eq!(
        json!(schemars::schema_for!(ProviderConfigProvidersResult))["additionalProperties"],
        json!({})
    );
}
