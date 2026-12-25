//! Offline experiment only. This binary belongs in a disposable, local build.
//! There is no executor, persistent authorization directory or provider key here.
#![allow(dead_code)]
mod learning;
mod matcher;
mod store;
use codeagent_plugin_permission::{
    PermissionConfig, PermissionEvaluatePlugin,
    contracts::{
        permission::{ManageSessionPermissionMode, ModeSelection},
        services::permission::SessionPermissionModeService,
    },
    permission_evaluate::complete_model_text::{CompleteModelText, ModelTextFuture},
    permission_modes::ModelAutoClassifier,
};
use cordis_plugin_sdk::{Context, PluginRunContext, PreparedPlugin, Runtime, sdk::FunctionPlugin};
use core_contracts::{
    AgentId, AgentIdentity, CallContext, CancellationToken, SessionId, ToolCallId,
};
use permission_contracts::{
    BoxFuture, PermissionRuleFallback, PermissionRuleFallbackService, RuleFallbackDecision,
    RuleFallbackError, RuleFallbackRequest,
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use store::{CapturedQuery, Evidence, Key, Store};
use tool_execution_contracts::{
    PreToolDecision, ToolAuthority, ToolBeforeEvent, ToolBeforeRequest, ToolCall, ToolCallOrigin,
    ToolCancellationView, ToolEffect, ToolInvocationRegistration, ToolName, ToolPolicyInput,
    ToolRegistration, ToolSourceId,
};

// One JSON message at a time, over the parent process's private pipes.
fn output(v: Value) {
    println!("{v}");
    io::stdout().flush().unwrap();
}
fn input() -> Value {
    let mut line = String::new();
    assert!(
        io::stdin().read_line(&mut line).unwrap() > 0,
        "replay interrupted"
    );
    serde_json::from_str(&line).expect("invalid replay message")
}
fn model(purpose: &str, system: &str, user: &str) -> String {
    output(json!({"purpose":purpose, "system":system, "user":user}));
    input()["text"]
        .as_str()
        .expect("missing response")
        .to_owned()
}
struct Transport;
impl CompleteModelText for Transport {
    fn complete_text<'a>(
        &'a self,
        _: Option<&'a str>,
        system: &'a str,
        user: &'a str,
    ) -> ModelTextFuture<'a> {
        Box::pin(async move { Ok(model("judge", system, user)) })
    }
}

// Use the native fallback gate, matcher and SQLite store. Evidence comes from the
// paired historical result later, never from the approval event at preflight.
struct Replay {
    state: PathBuf,
    current: Mutex<Option<(Key, i64, bool)>>,
}
impl PermissionRuleFallback for Replay {
    fn evaluate<'a>(
        &'a self,
        r: &'a RuleFallbackRequest,
    ) -> BoxFuture<'a, Result<RuleFallbackDecision, RuleFallbackError>> {
        Box::pin(async move {
            let Some(key) = matcher::key(r, &self.state) else {
                return Ok(RuleFallbackDecision::Abstain);
            };
            let mut db = Store::existing(&self.state).map_err(|_| RuleFallbackError)?;
            let epoch = db.epoch(&key).map_err(|_| RuleFallbackError)?;
            let hit = db.lookup(&key).map_err(|_| RuleFallbackError)?.is_some();
            *self.current.lock().unwrap() = Some((key, epoch, hit));
            Ok(if hit {
                RuleFallbackDecision::Allow
            } else {
                RuleFallbackDecision::Abstain
            })
        })
    }
}

async fn mount(root: &Context, work: &Path, label: bool, replay: Arc<Replay>) {
    if !label {
        let service = PermissionRuleFallbackService::new(replay);
        let plugin = FunctionPlugin::new(
            "experiment-fallback",
            move |run: PluginRunContext, _: Arc<()>| {
                let s = service.clone();
                async move {
                    run.provide(Arc::new(s))
                        .map(|_| ())
                        .map_err(io::Error::other)
                }
            },
        );
        root.spawn(PreparedPlugin::prepare(plugin, ()).unwrap())
            .await
            .unwrap()
            .ready()
            .await
            .unwrap();
    }
    let config = PermissionConfig {
        interactive: true,
        default_working_directory: Some(work.to_owned()),
        auto_classifier: Some(Arc::new(ModelAutoClassifier::new(Arc::new(Transport)))),
        ..Default::default()
    };
    root.spawn(PreparedPlugin::prepare(PermissionEvaluatePlugin, config).unwrap())
        .await
        .unwrap()
        .ready()
        .await
        .unwrap();
    let mode = if label { "auto" } else { "default" };
    root.get::<SessionPermissionModeService>()
        .unwrap()
        .call_async(move |s, _| async move {
            s.set_session_permission_mode(ModeSelection::new("s", mode))
                .await
        })
        .await
        .unwrap()
        .unwrap();
}

// Only create empty placeholders below a fresh temporary directory. Absolute
// paths from a transcript occupy their own namespace. Never follow transcript paths.
fn relative(path: &str) -> Option<String> {
    let abs = path.starts_with('/');
    let raw = path.strip_prefix('/').unwrap_or(path);
    if raw.len() > 1000
        || raw.starts_with("__abs__/")
        || raw.split('/').any(|p| {
            p.is_empty()
                || p.len() > 240
                || p.trim() != p
                || p == "~"
                || p.contains(['*', '?', '[', ']'])
                || matcher::protected(p)
        })
    {
        return None;
    }
    Some(if abs {
        format!("__abs__/{raw}")
    } else {
        raw.into()
    })
}

async fn before(root: &Context, work: &Path, m: &Value, label: bool) -> &'static str {
    let tool = m["tool"].as_str().unwrap();
    let Ok(name) = ToolName::new(tool) else {
        return "unmapped";
    };
    let mut args = m["input"].clone();
    if !args.is_object() {
        return "unmapped";
    }
    let mut target = None;
    let source = match tool {
        "Edit" => "codeagent/tool/edit",
        "Write" => "codeagent/tool/write",
        _ => "experiment/other",
    };
    let effect = match tool {
        "Read" | "Glob" | "Grep" | "LS" => ToolEffect::ReadOnly,
        _ => ToolEffect::Mutating,
    };
    if label && matches!(tool, "Glob" | "Grep" | "LS") {
        let base = args["path"].as_str().unwrap_or(".");
        let mapped = work
            .join(base.trim_start_matches('/'))
            .to_string_lossy()
            .into_owned();
        args["path"] = json!(mapped);
        target = Some(mapped);
    }
    if label && tool == "Write" {
        if let Some(v @ ("overwrite" | "create")) = m["write_state"].as_str() {
            args["overwrite"] = json!(v == "overwrite");
        }
    }
    if matches!(tool, "Write" | "Edit" | "Read") {
        if let Some(raw) = args["file_path"].as_str() {
            if label {
                // A logical, constant root keeps the classifier input reproducible.
                target = Some(
                    work.join(raw.trim_start_matches('/'))
                        .to_string_lossy()
                        .into_owned(),
                );
            } else if let Some(rel) = relative(raw) {
                let path = work.join(rel);
                let existing = match (tool, m["write_state"].as_str()) {
                    ("Edit", _) | ("Write", Some("overwrite")) => true,
                    ("Write", Some("create")) => false,
                    _ => return "unmapped",
                };
                if fs::create_dir_all(path.parent().unwrap()).is_err() || path.is_dir() {
                    return "unmapped";
                }
                if existing {
                    if !path.exists() && fs::File::create_new(&path).is_err() {
                        return "unmapped";
                    }
                } else if path.exists() && fs::remove_file(&path).is_err() {
                    return "unmapped";
                }
                if tool == "Write" {
                    args["overwrite"] = json!(existing);
                }
                target = Some(path.to_string_lossy().into_owned());
            } else {
                return "unmapped";
            }
        } else if !label {
            return "unmapped";
        }
    }
    let authority = ToolAuthority::new();
    let session = SessionId::from("s".to_owned());
    let agent = AgentId::from("s".to_owned());
    let caller = authority
        .caller(agent.clone(), session.clone(), vec![])
        .unwrap();
    let mut ctx = CallContext::new(
        "request".into(),
        "trace".into(),
        Instant::now() + Duration::from_secs(300),
        "agent_runtime".into(),
    );
    ctx.identity = Some(AgentIdentity {
        session_id: session.clone(),
        main_session_id: session.clone(),
        agent_id: agent.clone(),
        main_agent_id: agent,
        ..Default::default()
    });
    ctx.session_id = Some(session);
    ctx.run_id = Some("run".into());
    let registration = ToolRegistration::new(authority.root_scope(), name.clone(), 0);
    let invocation = ToolInvocationRegistration::new(
        registration.reference(),
        ToolSourceId::new(source).unwrap(),
    )
    .with_subject(effect, target);
    let call = ToolCall {
        call_id: ToolCallId::from(format!("c{}", m["seq"])),
        name,
        arguments: args.clone(),
    };
    let item = Arc::new(ToolPolicyInput::new(
        Arc::new(call),
        caller.reference(),
        Arc::new(invocation),
        Arc::new(args),
        ToolCancellationView::new(CancellationToken::new()),
        ToolCallOrigin::from_context(&ctx),
    ));
    let decision = root
        .waterfall::<ToolBeforeEvent, _, _>(ToolBeforeRequest::new(item, ()), |_| {
            std::future::ready(Ok(PreToolDecision::Allow))
        })
        .await
        .unwrap();
    match decision {
        PreToolDecision::Allow => "allow",
        PreToolDecision::Ask { .. } => "ask",
        PreToolDecision::Deny { .. } => "deny",
        PreToolDecision::Deferred { .. } => "deferred",
    }
}

fn pending(reader: &rusqlite::Connection) -> usize {
    reader
        .query_row("SELECT count(*) FROM evidence WHERE pending=1", [], |r| {
            r.get(0)
        })
        .unwrap()
}

// A single process has exactly one session, subject and workspace. The learner
// reads pending evidence in id order, even when it splits a snapshot into batches.
fn learn(db: &mut Store, reader: &rusqlite::Connection) -> (usize, usize) {
    let mut activated = 0;
    let mut explicit = 0;
    db.command("learn").unwrap();
    while let Some(batch) = db.claim().unwrap() {
        let mut data: Value =
            serde_json::from_str(&learning::prompt(&batch.samples).unwrap()).unwrap();
        let mut stmt = reader
            .prepare("SELECT request_id,path FROM evidence WHERE pending=1 ORDER BY id LIMIT ?1")
            .unwrap();
        let sources: Vec<_> = stmt
            .query_map([batch.samples.len()], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        for (i, item) in data["calls"].as_array_mut().unwrap().iter_mut().enumerate() {
            let (id, path) = &sources[i];
            assert!(Path::new(path).ends_with(&batch.samples[i].path));
            item["approval_source"] = json!(id.split_once(':').unwrap().0);
        }
        let system=learning::SYSTEM.replace("Review past human approvals",
            "Review past simulated approvals").replace("The user message is JSON evidence.",
            "The user message is JSON evidence. approval_source is user-approved (a historical proxy) or auto-approved (a simulated policy, not human consent). Both may support a repeated preference equally. Neither alone is an explicit instruction.");
        assert!(db.may_dispatch(&batch).unwrap());
        let raw = model("learn", &system, &data.to_string());
        let parsed =
            learning::parse(&batch.samples, &raw).expect("invalid learner response; stop this run");
        db.finish(&batch, Ok(parsed), None).unwrap();
        for row in db.command("review").unwrap().lines() {
            if let Some(id) = row
                .split_whitespace()
                .next()
                .and_then(|x| x.parse::<i64>().ok())
            {
                db.command(&format!("activate {id}")).unwrap();
                activated += 1;
                explicit += usize::from(row.ends_with("source=explicit"));
            }
        }
    }
    assert_eq!(pending(reader), 0, "learning stopped or lease expired");
    (activated, explicit)
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let config = input();
    let label = config["mode"] == "label";
    let every = config["every"].as_u64().unwrap() as usize;
    assert!((1..=1000).contains(&every));
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("aeba");
    let work = if label {
        PathBuf::from("/__swechat__")
    } else {
        dir.path().join("work")
    };
    if !label {
        fs::create_dir(&work).unwrap();
    }
    let mut db = Store::open(&state).unwrap();
    db.command("on").unwrap();
    db.command("learner llm").unwrap();
    let generation = Store::capture_generation(&state).unwrap();
    let reader = rusqlite::Connection::open(state.join(store::FILE)).unwrap();
    let replay = Arc::new(Replay {
        state,
        current: Mutex::default(),
    });
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let root = runtime.context();
    mount(&root, &work, label, replay.clone()).await;
    let mut waiting = HashMap::new();
    output(json!({"ready":true}));
    loop {
        let m = input();
        let seq = m["seq"].as_i64().unwrap_or(-1);
        match m["kind"].as_str().unwrap() {
            "call" => {
                *replay.current.lock().unwrap() = None;
                let decision = before(&root, &work, &m, label).await;
                let observed = replay.current.lock().unwrap().take();
                let mut hit = false;
                let eligible = observed.is_some();
                if let Some((key, epoch, matched)) = observed {
                    hit = matched && decision == "allow";
                    if !hit {
                        waiting.insert(seq, (key, epoch));
                    }
                }
                output(json!({"decision":decision,"eligible":eligible,"hit":hit}));
            }
            "result" if !label => {
                let mut added = false;
                let mut activated = (0, 0);
                if let Some((key, epoch)) = waiting.remove(&seq) {
                    let tag = m["label"].as_str().unwrap();
                    if matches!(tag, "auto-approved" | "user-approved" | "user-rejected") {
                        let approve = tag != "user-rejected";
                        let prior = pending(&reader);
                        let query = m["query"]
                            .as_str()
                            .filter(|s| learning::valid_query(s))
                            .map(|q| CapturedQuery::new(generation, q.to_owned()));
                        db.record_reply(&Evidence {
                            key,
                            session: "s".into(),
                            id: format!("{tag}:{seq}"),
                            approved: approve,
                            epoch,
                            query,
                        })
                        .unwrap();
                        let n = pending(&reader);
                        added = n > prior;
                        if n >= every {
                            activated = learn(&mut db, &reader);
                        }
                    }
                }
                output(json!({"added":added,"activated":activated.0,"explicit":activated.1}));
            }
            "end" => {
                output(json!({"pending":pending(&reader)}));
                break;
            }
            _ => panic!("bad protocol"),
        }
    }
}
