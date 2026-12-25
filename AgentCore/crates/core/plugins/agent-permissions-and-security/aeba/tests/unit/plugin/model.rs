use super::*;
use crate::{
    learning::SYSTEM,
    store::{Key, Store},
};
use codeagent_plugin_cac_llm::{
    CatalogConfig, CatalogPlugin, LlmRuntimePlugin, ProviderRegistration,
};
use codeagent_plugin_model_providers::LoopbackModelProvider;
use cordis_plugin_sdk::{InjectSpec, Runtime};
use core_contracts::{ModelRef, ModelRouteScope};
use model_access_contracts::{ModelSelectionError, SessionModelChoice};
use serde_json::{Value, json};
use std::sync::Arc;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
};

struct Selector;

impl ModelSelectionBackend for Selector {
    fn current(
        &self,
        _: &str,
        _: TurnAdmissionScope<'_>,
    ) -> Result<SessionModelChoice, ModelSelectionError> {
        Err(ModelSelectionError::Unavailable)
    }

    fn select_for_session(
        &self,
        _: &str,
        _: TurnAdmissionScope<'_>,
        _: &ModelRef,
    ) -> Result<(), ModelSelectionError> {
        Err(ModelSelectionError::Unavailable)
    }

    fn restore_default(
        &self,
        _: &str,
        _: TurnAdmissionScope<'_>,
    ) -> Result<ModelRef, ModelSelectionError> {
        Err(ModelSelectionError::Unavailable)
    }

    fn resolve_role(
        &self,
        role: ModelRole,
        session_id: Option<&str>,
        _: Option<TurnAdmissionScope<'_>>,
    ) -> Result<ModelRef, ModelSelectionError> {
        assert_eq!(role, ModelRole::Small);
        assert_eq!(session_id, None);
        Ok(ModelRef {
            provider_id: Some("local".into()),
            model_id: "small".into(),
        })
    }

    fn default_preference(
        &self,
        _: TurnAdmissionScope<'_>,
    ) -> Result<Option<ModelRef>, ModelSelectionError> {
        Err(ModelSelectionError::Unavailable)
    }

    fn set_default(
        &self,
        _: TurnAdmissionScope<'_>,
        _: Option<&ModelRef>,
    ) -> Result<(), ModelSelectionError> {
        Err(ModelSelectionError::Unavailable)
    }

    fn initial_model(&self, _: TurnAdmissionScope<'_>) -> Result<ModelRef, ModelSelectionError> {
        Err(ModelSelectionError::Unavailable)
    }

    fn initial_model_for(
        &self,
        _: TurnAdmissionScope<'_>,
        _: &ModelRouteScope,
    ) -> Result<ModelRef, ModelSelectionError> {
        Err(ModelSelectionError::Unavailable)
    }
}

async fn mount_selector(context: &Context) {
    context
        .inject("test-aeba-selector", InjectSpec::none(), |run| async move {
            run.provide(Arc::new(ModelSelector::new(Selector)))
                .map(|_| ())
                .map_err(std::io::Error::other)
        })
        .await
        .unwrap();
}

async fn serve(listener: &TcpListener, finish: &str, content: &str) -> Value {
    let (stream, _) = listener.accept().await.unwrap();
    let mut stream = BufReader::new(stream);
    let mut length = None;
    loop {
        let mut line = String::new();
        assert_ne!(stream.read_line(&mut line).await.unwrap(), 0);
        if line == "\r\n" {
            break;
        }
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            length = Some(value.trim().parse::<usize>().unwrap());
        }
    }
    let mut payload = vec![0; length.unwrap()];
    stream.read_exact(&mut payload).await.unwrap();
    let body = json!({
        "choices": [{"message": {"role":"assistant","content": content}, "finish_reason":finish}],
        "usage": {"prompt_tokens":11, "completion_tokens":2, "total_tokens":13,
                  "prompt_tokens_details":{"cached_tokens":3}}
    })
    .to_string();
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes()).await.unwrap();
    serde_json::from_slice(&payload).unwrap()
}

#[tokio::test]
async fn learning_reacquires_services_and_preserves_usage_through_real_runtime() {
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    assert_eq!(
        complete(&ctx, "sys", "data").await,
        Err(("model_selector", None))
    );
    mount_selector(&ctx).await;
    assert_eq!(
        complete(&ctx, "sys", "data").await,
        Err(("model_runtime", None))
    );

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let config = CatalogConfig {
        default: ModelRef {
            provider_id: Some("local".into()),
            model_id: "main".into(),
        },
        providers: [ProviderRegistration {
            id: "local".into(),
            name: "local".into(),
            models: ["main", "small"]
                .map(|model| {
                    (
                        model.into(),
                        LoopbackModelProvider::new(addr, model, None).unwrap(),
                    )
                })
                .into(),
        }]
        .into(),
    };
    ctx.plugin(CatalogPlugin::default(), config).await.unwrap();
    ctx.plugin(LlmRuntimePlugin, ()).await.unwrap();

    let key = Key {
        subject: "private-subject".into(),
        workspace: "/work".into(),
        operation: "edit".into(),
        path: "/work/readme.md".into(),
    };
    let inferred = r#"[{"id":1,"duration":"inferred","quote":null},{"id":2,"duration":"inferred","quote":null}]"#;
    let forged = r#"[{"id":1,"duration":"inferred","action":"activate"}]"#;
    for (finish, content, error) in [
        ("stop", inferred, None),
        ("length", inferred, Some("model_call")),
        ("stop", forged, Some("invalid_response")),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("aeba");
        let mut db = Store::open(&dir).unwrap();
        db.command("on").unwrap();
        db.command("learner llm").unwrap();
        for id in ["private-id-a", "private-id-b"] {
            db.record(&key, "private-session", id, true).unwrap();
        }
        db.command("learn").unwrap();
        assert!(!db.command("review").unwrap().contains("candidate"));

        let (_, body) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(
                super::super::worker::step(&ctx, &dir),
                serve(&listener, finish, content)
            )
        })
        .await
        .expect("no loopback request");
        assert_eq!(body["model"], "small");
        assert!(body.get("tools").is_none());
        assert_eq!(body["max_tokens"], MAX_OUTPUT_TOKENS);
        assert_eq!(
            body["messages"][0],
            json!({"role":"system","content":SYSTEM})
        );
        assert_eq!(body["messages"][1]["role"], "user");
        let data = body["messages"][1]["content"].as_str().unwrap();
        assert!(!data.contains("private-") && !data.contains("/work"));
        let batch: Value = serde_json::from_str(data).unwrap();
        let calls = batch["calls"].as_array().unwrap();
        assert_eq!(calls.len(), 2);
        for call in calls {
            assert_eq!(call["path"], "readme.md");
            assert_eq!(call["operation"], "edit");
            assert_eq!(call["query"], Value::Null);
            assert_eq!(call["approvals"], 2);
        }

        let report = db.command("learn-status").unwrap();
        for field in [
            "calls=1",
            "input_tokens=11",
            "output_tokens=2",
            "cached_input_tokens=3",
        ] {
            assert!(report.contains(field), "{report}");
        }
        let review = db.command("review").unwrap();
        assert_eq!(db.peek(&key).unwrap(), None);
        if let Some(code) = error {
            assert!(!review.contains("candidate"), "{review}");
            assert!(report.contains("pending=2"), "{report}");
            assert!(report.contains(&format!("last_error={code}")), "{report}");
        } else {
            assert!(report.contains("pending=0"), "{report}");
            assert!(review.contains("source=inferred"), "{review}");
            assert!(review.contains("approvals=2"), "{review}");
        }
    }
}

#[test]
fn incomplete_oversized_or_tool_content_is_never_used() {
    let part = |text: &str| ContentBlock::Text {
        text: text.into(),
        citations: None,
        cache_control: None,
    };
    let usage = ModelUsage {
        output_tokens: 2,
        ..Default::default()
    };
    let reply = |finish, content| ModelReply {
        message_id: None,
        content,
        usage,
        finish,
    };
    let tool = ContentBlock::ToolUse {
        id: "call".into(),
        name: "Edit".into(),
        input: json!({}),
        caller: None,
        cache_control: None,
    };
    for invalid in [
        reply(StopReason::MaxTokens, vec![part("[]")]),
        reply(StopReason::EndTurn, vec![part("[]"), tool]),
        reply(StopReason::EndTurn, vec![part(" ")]),
        reply(
            StopReason::EndTurn,
            vec![part(&"a".repeat(MAX_TEXT_BYTES)), part("b")],
        ),
    ] {
        assert_eq!(text(invalid), Err(("model_output", Some(usage))));
    }
    let mut over_budget = reply(StopReason::EndTurn, vec![part("[]")]);
    over_budget.usage.output_tokens = u64::from(MAX_OUTPUT_TOKENS) + 1;
    let bill = over_budget.usage;
    assert_eq!(text(over_budget), Err(("model_output", Some(bill))));
    assert_eq!(
        text(reply(StopReason::EndTurn, vec![part("["), part("]")])),
        Ok(("[]".into(), usage))
    );
}
