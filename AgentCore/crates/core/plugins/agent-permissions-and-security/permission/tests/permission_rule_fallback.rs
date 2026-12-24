//! 通过真实 Cordis 的工具执行前事件和审批事件覆盖未命中扩展的边界。
pub mod support;

use codeagent_plugin_permission::{
    PermissionConfig,
    contracts::{
        permission::{DecisionVote, Evaluation, PermissionFuture},
        permission_rules::{PermissionRuleSource, RuleChange, RuleManagement, RuleSpec},
        services::permission_rules::RuleManagementService,
    },
    permission_modes::{AutoClassifier, AutoClassify},
    permission_rules::session_rule_scope,
};
use cordis_plugin_sdk::{Context, PluginRunContext, PreparedPlugin, sdk::FunctionPlugin};
use core_contracts::{
    AgentId, AgentIdentity, CallContext, CancellationToken, SessionId, ToolCallId,
};
use permission_contracts::{
    BoxFuture, PermissionRuleFallback, PermissionRuleFallbackService, RuleFallbackDecision,
    RuleFallbackError, RuleFallbackRequest,
};
use serde_json::json;
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
use support::permission_evaluate as support_runtime;
use tool_execution_contracts::{
    AskResolution, PreToolDecision, ToolAskEvent, ToolAskInput, ToolAskRequest, ToolAuthority,
    ToolBeforeEvent, ToolBeforeRequest, ToolCall, ToolCallOrigin, ToolCancellationView, ToolEffect,
    ToolInvocationRegistration, ToolName, ToolPolicyInput, ToolRegistration, ToolSourceId,
};

#[derive(Clone, Copy)]
enum Response {
    Allow,
    Abstain,
    Fail,
    Panic,
    Timeout,
}

struct Probe {
    response: Response,
    seen: Mutex<Vec<RuleFallbackRequest>>,
    classifications: AtomicUsize,
}

impl PermissionRuleFallback for Probe {
    fn evaluate<'a>(
        &'a self,
        request: &'a RuleFallbackRequest,
    ) -> BoxFuture<'a, Result<RuleFallbackDecision, RuleFallbackError>> {
        Box::pin(async move {
            self.seen.lock().unwrap().push(request.clone());
            match self.response {
                Response::Allow => Ok(RuleFallbackDecision::Allow),
                Response::Abstain => Ok(RuleFallbackDecision::Abstain),
                Response::Fail => Err(RuleFallbackError),
                Response::Panic => panic!("test rule fallback failure"),
                Response::Timeout => std::future::pending().await,
            }
        })
    }
}

impl AutoClassifier for Probe {
    fn classify<'a>(&'a self, _: &'a Evaluation) -> PermissionFuture<'a, AutoClassify> {
        self.classifications.fetch_add(1, Ordering::SeqCst);
        Box::pin(async { Ok(AutoClassify::Ask) })
    }
}

fn directory() -> PathBuf {
    std::env::current_dir().unwrap().join("fallback-workspace")
}

async fn mount_provider(root: &Context, probe: Arc<Probe>) -> cordis_plugin_sdk::FiberHandle {
    let service = PermissionRuleFallbackService::new(probe);
    let provider = root
        .spawn(
            PreparedPlugin::prepare(
                FunctionPlugin::new(
                    "test-rule-fallback",
                    move |run: PluginRunContext, _: Arc<()>| {
                        let service = service.clone();
                        async move {
                            run.provide(Arc::new(service))
                                .map(|_| ())
                                .map_err(std::io::Error::other)
                        }
                    },
                ),
                (),
            )
            .unwrap(),
        )
        .await
        .unwrap();
    provider.ready().await.unwrap();
    provider
}

async fn mount(root: &Context, response: Option<Response>, mode: &str) -> Arc<Probe> {
    let probe = Arc::new(Probe {
        response: response.unwrap_or(Response::Allow),
        seen: Mutex::default(),
        classifications: AtomicUsize::default(),
    });
    if response.is_some() {
        mount_provider(root, probe.clone()).await;
    }
    support_runtime::mount_permission_with(
        root,
        PermissionConfig {
            auto_classifier: Some(probe.clone()),
            default_working_directory: Some(directory()),
            ..Default::default()
        },
    )
    .await;
    support_runtime::open(root, mode).await;
    probe
}

fn input(path: Option<&str>, actor: impl FnOnce(&mut CallContext)) -> Arc<ToolPolicyInput> {
    tool_input("Write", path, actor)
}

fn tool_input(
    tool: &str,
    path: Option<&str>,
    actor: impl FnOnce(&mut CallContext),
) -> Arc<ToolPolicyInput> {
    let authority = ToolAuthority::new();
    let session = SessionId::from("s".to_owned());
    let agent = AgentId::from("s".to_owned());
    let caller = authority
        .caller(agent.clone(), session.clone(), vec![])
        .unwrap();
    let mut origin = CallContext::new(
        "request".into(),
        "trace".into(),
        Instant::now() + Duration::from_secs(10),
        "agent_runtime".into(),
    );
    origin.identity = Some(AgentIdentity {
        session_id: session.clone(),
        main_session_id: session.clone(),
        agent_id: agent.clone(),
        main_agent_id: agent,
        ..Default::default()
    });
    origin.session_id = Some(session);
    origin.run_id = Some("run".into());
    actor(&mut origin);
    let name = ToolName::new(tool).unwrap();
    let reg = ToolRegistration::new(authority.root_scope(), name.clone(), 0);
    let registration =
        ToolInvocationRegistration::new(reg.reference(), ToolSourceId::new("registered").unwrap())
            .with_subject(ToolEffect::Mutating, path.map(str::to_owned));
    Arc::new(ToolPolicyInput::new(
        Arc::new(ToolCall {
            call_id: ToolCallId::from("real-call".to_owned()),
            name,
            arguments: json!({"overwrite": false, "file_path": "before-rewrite"}),
        }),
        caller.reference(),
        Arc::new(registration),
        Arc::new(json!({
            "overwrite": true, "file_path": path, "resolvedFilePath": "/fake",
            "isReadOnly": true, "agent_id": "fake", "subject_id": "fake",
            "call_id": "fake", "tool_source": "fake", "is_recheck": true
        })),
        ToolCancellationView::new(CancellationToken::new()),
        ToolCallOrigin::from_context(&origin),
    ))
}

async fn before(
    root: &Context,
    input: Arc<ToolPolicyInput>,
    next: PreToolDecision,
) -> PreToolDecision {
    root.waterfall::<ToolBeforeEvent, _, _>(ToolBeforeRequest::new(input, ()), move |_| {
        std::future::ready(Ok(next.clone()))
    })
    .await
    .unwrap()
}

async fn session_rule(root: &Context, name: &str, behavior: DecisionVote) {
    add_rule(
        root,
        RuleSpec {
            id: format!("Session/{name}"),
            matcher_id: "tool_name_equals".into(),
            behavior,
            parameters: json!({"name": name}),
            source: PermissionRuleSource::Session,
        },
    )
    .await;
}

async fn add_rule(root: &Context, spec: RuleSpec) {
    root.get::<RuleManagementService>()
        .unwrap()
        .call_async(move |s, _| async move {
            s.update_permission_rules(session_rule_scope("s"), 0, vec![RuleChange::Add(spec)])
                .await
        })
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn only_unmatched_writes_use_the_registered_target_before_auto_classification() {
    for mode in ["auto", "default"] {
        let runtime = support_runtime::runtime();
        let root = runtime.context();
        let probe = mount(&root, Some(Response::Allow), mode).await;
        let call = input(Some("src/lib.rs"), |_| {});
        assert_eq!(
            before(&root, call, PreToolDecision::Allow).await,
            PreToolDecision::Allow
        );
        let seen = probe.seen.lock().unwrap();
        assert_eq!(seen.len(), 1);
        let request = &seen[0];
        assert_eq!(request.target_path, directory().join("src/lib.rs"));
        assert_eq!(request.working_directory, directory());
        assert_eq!(request.mode_id, mode);
        assert_eq!(request.tool_source, "registered");
        assert_eq!(request.tool_name, "Write");
        assert_eq!(request.subject_id, "agent_runtime");
        assert_eq!(request.session_id, "s");
        assert_eq!(request.agent_id, "s");
        assert_eq!(request.call_id, "real-call");
        assert_eq!(request.run_id.as_deref(), Some("run"));
        assert_eq!(request.overwrite, Some(true));
        assert!(!request.is_recheck && !request.is_read_only);
        assert_eq!(probe.classifications.load(Ordering::SeqCst), 0);
    }
}

#[tokio::test]
async fn session_rules_still_apply_during_a_run_and_never_reach_the_fallback() {
    for behavior in [DecisionVote::Ask, DecisionVote::Deny, DecisionVote::Allow] {
        let runtime = support_runtime::runtime();
        let root = runtime.context();
        let probe = mount(&root, Some(Response::Allow), "auto").await;
        session_rule(&root, "Write", behavior).await;
        let result = before(&root, input(Some("lib.rs"), |_| {}), PreToolDecision::Allow).await;
        assert!(matches!(
            (behavior, result),
            (DecisionVote::Ask, PreToolDecision::Ask { .. })
                | (DecisionVote::Deny, PreToolDecision::Deny { .. })
                | (DecisionVote::Allow, PreToolDecision::Allow)
        ));
        assert!(probe.seen.lock().unwrap().is_empty());
        assert_eq!(
            probe.classifications.load(Ordering::SeqCst),
            usize::from(behavior == DecisionVote::Ask)
        );
    }
}

#[tokio::test]
async fn no_permission_is_inferred_from_an_absent_failed_or_timed_out_extension() {
    for response in [
        None,
        Some(Response::Abstain),
        Some(Response::Fail),
        Some(Response::Panic),
        Some(Response::Timeout),
    ] {
        let runtime = support_runtime::runtime();
        let root = runtime.context();
        let probe = mount(&root, response, "auto").await;
        let result = tokio::time::timeout(
            Duration::from_secs(2),
            before(&root, input(Some("lib.rs"), |_| {}), PreToolDecision::Allow),
        )
        .await
        .unwrap();
        assert!(matches!(result, PreToolDecision::Ask { .. }));
        assert_eq!(
            probe.seen.lock().unwrap().len(),
            usize::from(response.is_some())
        );
        assert_eq!(probe.classifications.load(Ordering::SeqCst), 1);
    }
}

#[tokio::test]
async fn untrusted_actor_missing_target_and_path_constraints_never_reach_the_extension() {
    let runtime = support_runtime::runtime();
    let root = runtime.context();
    let probe = mount(&root, Some(Response::Allow), "auto").await;
    session_rule(&root, "Dotfile", DecisionVote::Ask).await;
    for call in [
        input(Some("lib.rs"), |ctx| ctx.identity = None),
        input(Some("lib.rs"), |ctx| {
            ctx.identity.as_mut().unwrap().parent_agent_id = Some("parent".into())
        }),
        input(Some("lib.rs"), |ctx| {
            ctx.identity.as_mut().unwrap().source = Some("team".into())
        }),
        input(Some("lib.rs"), |ctx| ctx.session_id = None),
        input(None, |_| {}),
        input(Some("../outside.txt"), |_| {}),
        input(Some(".secret"), |_| {}),
    ] {
        let result = before(&root, call, PreToolDecision::Allow).await;
        assert!(matches!(result, PreToolDecision::Ask { .. }));
    }
    assert!(probe.seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_stricter_before_hook_wins_and_approval_rechecks_the_frozen_identity() {
    let runtime = support_runtime::runtime();
    let root = runtime.context();
    let probe = mount(&root, Some(Response::Allow), "auto").await;
    let call = input(Some("lib.rs"), |_| {});
    let ask = PreToolDecision::Ask {
        reason: "other hook".into(),
    };
    assert_eq!(before(&root, call.clone(), ask.clone()).await, ask);
    let request = ToolAskRequest::new(
        Arc::new(ToolAskInput::new(call.clone(), vec!["other hook".into()])),
        (),
    );
    let result = root
        .waterfall::<ToolAskEvent, _, _>(request, |_| async { Ok(AskResolution::Allow) })
        .await
        .unwrap();
    assert!(matches!(result, AskResolution::Allow));
    let deny = PreToolDecision::Deny {
        reason: "other hook".into(),
        code: None,
    };
    assert_eq!(before(&root, call, deny.clone()).await, deny);
    let seen = probe.seen.lock().unwrap();
    assert_eq!(seen.len(), 3);
    assert!(!seen[0].is_recheck && seen[1].is_recheck);
    assert_eq!(seen[0].call_id, seen[1].call_id);
    assert_eq!(seen[0].tool_source, seen[1].tool_source);
    assert_eq!(probe.classifications.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn plan_and_noninteractive_launches_do_not_consult_fallback() {
    for mode in ["plan", "auto"] {
        let runtime = support_runtime::runtime();
        let root = runtime.context();
        if mode == "auto" {
            support_runtime::mount_launch_mode(
                &root,
                core_runtime_services::LaunchMode::NonInteractiveCli,
            )
            .await;
        }
        let probe = mount(&root, Some(Response::Allow), mode).await;
        let result = before(&root, input(Some("lib.rs"), |_| {}), PreToolDecision::Allow).await;
        assert!(matches!(result, PreToolDecision::Deny { .. }));
        assert!(probe.seen.lock().unwrap().is_empty());
    }
}

#[tokio::test]
async fn equivalent_path_rule_blocks_only_the_fallback_not_the_original_mode() {
    let absolute = directory().join("lib.rs");
    let absolute = absolute.to_str().unwrap();
    for (rule, target) in [(absolute, "lib.rs"), ("lib.rs", absolute)] {
        for response in [None, Some(Response::Allow)] {
            let runtime = support_runtime::runtime();
            let root = runtime.context();
            let probe = mount(&root, response, "auto").await;
            add_rule(
                &root,
                RuleSpec {
                    id: "Session/file".into(),
                    matcher_id: "file_path_content".into(),
                    behavior: DecisionVote::Deny,
                    parameters: json!({"tool": "Write", "pattern": rule}),
                    source: PermissionRuleSource::Session,
                },
            )
            .await;
            let result = before(&root, input(Some(target), |_| {}), PreToolDecision::Allow).await;
            assert!(matches!(result, PreToolDecision::Ask { .. }));
            assert!(probe.seen.lock().unwrap().is_empty());
            assert_eq!(probe.classifications.load(Ordering::SeqCst), 1);
        }
    }
}

#[tokio::test]
async fn a_deny_added_while_waiting_for_approval_overrides_the_earlier_fallback_vote() {
    let runtime = support_runtime::runtime();
    let root = runtime.context();
    let probe = mount(&root, Some(Response::Allow), "auto").await;
    let call = input(Some("lib.rs"), |_| {});
    let reason = "other hook".to_owned();
    let ask = PreToolDecision::Ask {
        reason: reason.clone(),
    };
    assert_eq!(before(&root, call.clone(), ask.clone()).await, ask);
    session_rule(&root, "Write", DecisionVote::Deny).await;
    let request = ToolAskRequest::new(Arc::new(ToolAskInput::new(call, vec![reason])), ());
    let result = root
        .waterfall::<ToolAskEvent, _, _>(request, |_| async { Ok(AskResolution::Allow) })
        .await
        .unwrap();
    assert!(matches!(result, AskResolution::Rejected { .. }));
    assert_eq!(probe.seen.lock().unwrap().len(), 1);
    assert_eq!(probe.classifications.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn fallback_unload_and_reload_preserve_live_session_and_run_rules() {
    use codeagent_plugin_permission::permission_rules::run_rule_scope;
    use context_management_contracts::EventEnvelope;
    use context_management_contracts::session::service::SessionClosedEvent;
    use context_management_contracts::session::session::{
        SessionCloseReason, SessionClosedPayload,
    };

    let runtime = support_runtime::runtime();
    let root = runtime.context();
    let probe = Arc::new(Probe {
        response: Response::Allow,
        seen: Mutex::default(),
        classifications: AtomicUsize::default(),
    });
    let provider = mount_provider(&root, probe.clone()).await;
    let permission = support_runtime::mount_permission_with(
        &root,
        PermissionConfig {
            default_working_directory: Some(directory()),
            ..Default::default()
        },
    )
    .await;
    permission.ready().await.unwrap();
    support_runtime::open(&root, "default").await;
    session_rule(&root, "Edit", DecisionVote::Deny).await;
    let spec = RuleSpec {
        id: "Command/Write".into(),
        matcher_id: "tool_name_equals".into(),
        behavior: DecisionVote::Deny,
        parameters: json!({"name": "Write"}),
        source: PermissionRuleSource::Command,
    };
    root.get::<RuleManagementService>()
        .unwrap()
        .call_async(move |s, _| async move {
            s.update_permission_rules(run_rule_scope("s", "run"), 0, vec![RuleChange::Add(spec)])
                .await
        })
        .await
        .unwrap()
        .unwrap();
    let scopes = || async {
        let mut counts = Vec::new();
        for scope in [session_rule_scope("s"), run_rule_scope("s", "run")] {
            let view = root
                .get::<RuleManagementService>()
                .unwrap()
                .call_async(move |s, _| async move { s.get_permission_rules(scope).await })
                .await
                .unwrap()
                .unwrap();
            counts.push((view.revision, view.rules.len()));
        }
        counts
    };
    let generation = permission.state().generation_id;
    let check_native = || async {
        assert_eq!(permission.settle().await.unwrap().generation_id, generation);
        assert_eq!(scopes().await, [(1, 1), (1, 1)]);
        for tool in ["Write", "Edit"] {
            let call = tool_input(tool, Some("lib.rs"), |_| {});
            assert!(matches!(
                before(&root, call, PreToolDecision::Allow).await,
                PreToolDecision::Deny { .. }
            ));
        }
    };
    // Only the separate run's unmatched Write can use the hot-pluggable provider.
    let outside_run = || async {
        let call = input(Some("lib.rs"), |ctx| ctx.run_id = Some("other".into()));
        before(&root, call, PreToolDecision::Allow).await
    };
    check_native().await;
    assert_eq!(outside_run().await, PreToolDecision::Allow);
    provider.dispose().await.unwrap();
    assert!(root.get::<PermissionRuleFallbackService>().is_err());
    check_native().await;
    assert!(matches!(outside_run().await, PreToolDecision::Ask { .. }));
    let replacement = mount_provider(&root, probe).await;
    check_native().await;
    assert_eq!(outside_run().await, PreToolDecision::Allow);

    // Session teardown, unlike unloading a fallback, clears both native scopes.
    root.emit::<SessionClosedEvent>(
        EventEnvelope::new(
            "00000000-0000-7000-8000-000000000000",
            "test",
            "1970-01-01T00:00:00.000Z",
            SessionClosedPayload {
                cwd: None,
                reason: SessionCloseReason::UserRequest,
                parent_session_id: None,
                parent_type: None,
            },
        )
        .with_session_id("s"),
    )
    .unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        while scopes().await != [(0, 0), (0, 0)] {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    replacement.dispose().await.unwrap();
}
