//! Exercise the real Cordis service, approval events and local administration.
use codeagent_plugin_aeba::{AebaPlugin, manage};
use cordis_plugin_sdk::{Context, Runtime};
use core_contracts::AgentIdentity;
use permission_contracts::{
    PermissionRuleFallback, PermissionRuleFallbackService, RuleFallbackDecision as Vote,
    RuleFallbackRequest, events::*,
};
use serde_json::json;
use std::{fs, path::Path};

fn request(root: &Path) -> RuleFallbackRequest {
    RuleFallbackRequest {
        subject_id: "agent_runtime".into(),
        workspace_id: None,
        session_id: "main".into(),
        agent_id: "main".into(),
        run_id: Some("run".into()),
        turn_id: "turn".into(),
        call_id: "c1".into(),
        mode_id: "auto".into(),
        tool_name: "Edit".into(),
        tool_source: "codeagent/tool/edit".into(),
        target_path: root.join("README.md"),
        working_directory: root.to_owned(),
        is_read_only: false,
        overwrite: None,
        is_recheck: false,
    }
}

async fn check(ctx: &Context, call: &RuleFallbackRequest) -> Vote {
    ctx.get::<PermissionRuleFallbackService>()
        .unwrap()
        .call_async(|s, _| async move { s.evaluate(call).await })
        .await
        .unwrap()
        .unwrap()
}

fn reply(ctx: &Context, call: &RuleFallbackRequest, id: &str, answer: Option<PermissionReply>) {
    reply_in(ctx, call, id, answer, None, None);
}

fn reply_in(
    ctx: &Context,
    call: &RuleFallbackRequest,
    id: &str,
    answer: Option<PermissionReply>,
    asked_workspace: Option<&str>,
    resolved_workspace: Option<&str>,
) {
    let identity = ask_in(ctx, call, id, asked_workspace);
    resolve_in(ctx, call, id, answer, resolved_workspace, identity);
}

fn ask_in(
    ctx: &Context,
    call: &RuleFallbackRequest,
    id: &str,
    asked_workspace: Option<&str>,
) -> AgentIdentity {
    let identity = AgentIdentity {
        agent_id: call.agent_id.clone().into(),
        main_agent_id: call.agent_id.clone().into(),
        session_id: call.session_id.clone().into(),
        main_session_id: call.session_id.clone().into(),
        ..Default::default()
    };
    let mut args = json!({"file_path":call.target_path,"content":"private text"});
    if let Some(flag) = call.overwrite {
        args["overwrite"] = json!(flag);
    }
    let mut event = PermissionRequestAsked::envelope(
        format!("ask-{id}"),
        "2026-01-01T00:00:00Z".into(),
        Some(&call.session_id),
        asked_workspace,
        PermissionRequestAskedProperties {
            request_id: id.into(),
            tool: call.tool_name.clone(),
            input: args.as_object().unwrap().clone(),
            extras: Default::default(),
            patterns: vec![],
            always: vec![],
            call_id: Some(call.call_id.clone()),
            message_id: None,
            identity: Some(identity.clone()),
        },
    );
    event.workspace = asked_workspace.map(str::to_owned);
    ctx.emit::<PermissionRequestAsked>(event).unwrap();
    identity
}

fn resolve_in(
    ctx: &Context,
    call: &RuleFallbackRequest,
    id: &str,
    answer: Option<PermissionReply>,
    resolved_workspace: Option<&str>,
    identity: AgentIdentity,
) {
    let mut event = PermissionRequestResolved::envelope(
        format!("reply-{id}"),
        "2026-01-01T00:00:01Z".into(),
        Some(&call.session_id),
        resolved_workspace,
        PermissionRequestResolvedProperties {
            request_id: id.into(),
            outcome: match answer {
                None => PermissionRequestOutcome::Expired,
                Some(PermissionReply::Reject) => PermissionRequestOutcome::Rejected,
                _ => PermissionRequestOutcome::Approved,
            },
            reply: answer,
            extras: Default::default(),
            revision: 1,
            identity: Some(identity),
        },
    );
    event.workspace = resolved_workspace.map(str::to_owned);
    ctx.emit::<PermissionRequestResolved>(event).unwrap();
}

#[tokio::test]
async fn approval_is_evidence_until_activated_and_revocation_is_live() {
    let data = tempfile::tempdir().unwrap();
    let dir = data.path();
    let root = dir.canonicalize().unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let handle = ctx.plugin(AebaPlugin, dir.join("aeba")).await.unwrap();
    handle.ready().await.unwrap();
    let mut edit = request(&root);
    fs::write(&edit.target_path, "initial").unwrap();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    assert!(!dir.join("aeba").exists());
    manage(dir, "on").unwrap();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    reply(&ctx, &edit, "approved", Some(PermissionReply::Once));
    // Queue a recheck as an ordering barrier for asynchronous evidence storage.
    edit.is_recheck = true;
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    assert!(manage(dir, "review").unwrap().contains("暂无"));
    manage(dir, "learn").unwrap();
    let review = manage(dir, "review").unwrap();
    assert!(
        review.contains("1 candidate") && review.contains("README.md"),
        "{review}"
    );
    assert!(!review.contains("private text"));
    edit.is_recheck = false;
    edit.call_id = "c2".into();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    manage(dir, "activate 1").unwrap();
    assert_eq!(check(&ctx, &edit).await, Vote::Allow);
    edit.is_recheck = true;
    assert_eq!(check(&ctx, &edit).await, Vote::Allow);
    assert!(manage(dir, "list").unwrap().contains("hits=1"));
    edit.is_recheck = false;
    edit.mode_id = "default".into();
    assert_eq!(check(&ctx, &edit).await, Vote::Allow);
    for case in 0..5 {
        let mut changed = edit.clone();
        match case {
            0 => changed.tool_source = "mcp/unknown/edit".into(),
            1 => changed.mode_id = "plan".into(),
            2 => changed.subject_id = "other".into(),
            3 => changed.workspace_id = Some("other".into()),
            _ => {
                changed.tool_name = "Write".into();
                changed.tool_source = "codeagent/tool/write".into();
                changed.overwrite = Some(true);
            }
        }
        assert_eq!(check(&ctx, &changed).await, Vote::Abstain);
    }
    manage(dir, "off").unwrap();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    manage(dir, "on").unwrap();
    manage(dir, "revoke 1").unwrap();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    handle.dispose().await.unwrap();
    assert!(ctx.get::<PermissionRuleFallbackService>().is_err());
}

#[test]
fn queued_approvals_cannot_recreate_revoked_rules() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .unwrap();
    for auto in [false, true] {
        for active in [false, true] {
            runtime.block_on(revoke_with_queued_approval(auto, active));
        }
    }
}

async fn revoke_with_queued_approval(auto: bool, active: bool) {
    let data = tempfile::tempdir().unwrap();
    let root = data.path().canonicalize().unwrap();
    let admin = |command| manage(&root, command).unwrap();
    admin("on");
    if auto {
        admin("auto-learn on");
    }
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let handle = ctx.plugin(AebaPlugin, root.join("aeba")).await.unwrap();
    handle.ready().await.unwrap();
    let mut edit = request(&root);
    fs::write(&edit.target_path, "initial").unwrap();
    let mut barrier = edit.clone();
    barrier.is_recheck = true;
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    reply(&ctx, &edit, "initial", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &barrier).await, Vote::Abstain);
    if !auto {
        admin("learn");
    }
    if active {
        admin("activate 1");
    }
    edit.call_id = "queued".into();
    let vote = check(&ctx, &edit).await;
    assert_eq!(vote, if active { Vote::Allow } else { Vote::Abstain });

    // Occupy the only blocking thread before the synchronous listener enqueues
    // the reply. The CLI uses its own SQLite connection on this test thread.
    let (ready, started) = tokio::sync::oneshot::channel();
    let (release, wait) = std::sync::mpsc::channel();
    let worker = tokio::task::spawn_blocking(move || {
        ready.send(()).unwrap();
        wait.recv_timeout(std::time::Duration::from_secs(10))
            .unwrap();
    });
    started.await.unwrap();
    reply(&ctx, &edit, "queued", Some(PermissionReply::Once));
    admin("revoke 1");
    release.send(()).unwrap();
    worker.await.unwrap();
    assert_eq!(check(&ctx, &barrier).await, Vote::Abstain);
    assert!(admin("learn").contains("新增 0"));
    assert!(admin("list").contains("暂无"));

    edit.call_id = "fresh".into();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    reply(&ctx, &edit, "fresh", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &barrier).await, Vote::Abstain);
    if !auto {
        admin("learn");
    }
    let review = admin("review");
    assert!(review.contains("2 candidate") && review.contains("approvals=1"));
    handle.dispose().await.unwrap();
}

#[tokio::test]
async fn only_matching_real_replies_create_candidates_and_create_is_not_overwrite() {
    let data = tempfile::tempdir().unwrap();
    let root = data.path().canonicalize().unwrap();
    manage(&root, "on").unwrap();
    manage(&root, "auto-learn on").unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let handle = ctx.plugin(AebaPlugin, root.join("aeba")).await.unwrap();
    handle.ready().await.unwrap();
    let mut write = request(&root);
    write.tool_name = "Write".into();
    write.tool_source = "codeagent/tool/write".into();
    reply(&ctx, &write, "no-preflight", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &write).await, Vote::Abstain);
    reply(&ctx, &write, "expired", None);
    assert_eq!(check(&ctx, &write).await, Vote::Abstain);
    let mut wrong = write.clone();
    wrong.target_path = root.join("other.md");
    reply(&ctx, &wrong, "wrong-target", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &write).await, Vote::Abstain);
    assert!(manage(&root, "review").unwrap().contains("暂无"));
    reply(&ctx, &write, "real", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &write).await, Vote::Abstain);
    assert!(manage(&root, "review").unwrap().contains("1 candidate"));
    manage(&root, "activate 1").unwrap();
    assert_eq!(check(&ctx, &write).await, Vote::Allow);
    fs::write(&write.target_path, "new").unwrap();
    assert_eq!(check(&ctx, &write).await, Vote::Abstain);
    write.overwrite = Some(true);
    assert_eq!(check(&ctx, &write).await, Vote::Abstain);
    reply(&ctx, &write, "overwrite", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &write).await, Vote::Abstain);
    manage(&root, "activate 2").unwrap();
    assert_eq!(check(&ctx, &write).await, Vote::Allow);
    reply(&ctx, &write, "reject", Some(PermissionReply::Reject));
    assert_eq!(check(&ctx, &write).await, Vote::Abstain);
}

#[tokio::test]
async fn protected_and_ambiguous_targets_cannot_be_learned() {
    let data = tempfile::tempdir().unwrap();
    let root = data.path().canonicalize().unwrap();
    manage(&root, "on").unwrap();
    manage(&root, "auto-learn on").unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let handle = ctx.plugin(AebaPlugin, root.join("aeba")).await.unwrap();
    handle.ready().await.unwrap();
    let mut call = request(&root);
    fs::create_dir(root.join("sub")).unwrap();
    for name in [
        "id_rsa",
        ".env",
        "sub/.private",
        "secrets.json",
        "server.pem",
        "normal",
    ] {
        fs::write(root.join(name), "test").unwrap();
    }
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("file.md"), "test").unwrap();
    let mut targets = [
        "id_rsa",
        ".env",
        "sub/.private",
        "secrets.json",
        "server.pem",
        "sub/../normal",
        "missing",
    ]
    .into_iter()
    .map(|p| root.join(p))
    .collect::<Vec<_>>();
    targets.push(outside.path().join("file.md"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        symlink(outside.path(), root.join("linked")).unwrap();
        symlink(root.join("normal"), root.join("alias")).unwrap();
        fs::hard_link(root.join("normal"), root.join("hard")).unwrap();
        targets.extend([
            root.join("linked/file.md"),
            root.join("alias"),
            root.join("hard"),
        ]);
    }
    for (i, path) in targets.into_iter().enumerate() {
        call.target_path = path;
        call.call_id = format!("bad-{i}");
        assert_eq!(check(&ctx, &call).await, Vote::Abstain);
        reply(
            &ctx,
            &call,
            &format!("reply-{i}"),
            Some(PermissionReply::Once),
        );
    }
    call.is_recheck = true;
    assert_eq!(check(&ctx, &call).await, Vote::Abstain);
    assert!(manage(&root, "review").unwrap().contains("暂无"));
}

#[tokio::test]
async fn changing_a_learned_file_to_a_link_cannot_reuse_the_grant() {
    let data = tempfile::tempdir().unwrap();
    let root = data.path().canonicalize().unwrap();
    manage(&root, "on").unwrap();
    manage(&root, "auto-learn on").unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let handle = ctx.plugin(AebaPlugin, root.join("aeba")).await.unwrap();
    handle.ready().await.unwrap();
    let edit = request(&root);
    fs::write(&edit.target_path, "old").unwrap();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    reply(&ctx, &edit, "original", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    manage(&root, "activate 1").unwrap();
    assert_eq!(check(&ctx, &edit).await, Vote::Allow);
    fs::remove_file(&edit.target_path).unwrap();
    let another = root.join("different");
    fs::write(&another, "private").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&another, &edit.target_path).unwrap();
    #[cfg(not(unix))]
    fs::create_dir(&edit.target_path).unwrap();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
}

#[tokio::test]
async fn both_approval_events_must_belong_to_the_preflight_workspace() {
    let data = tempfile::tempdir().unwrap();
    let root = data.path().canonicalize().unwrap();
    manage(&root, "on").unwrap();
    manage(&root, "auto-learn on").unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let handle = ctx.plugin(AebaPlugin, root.join("aeba")).await.unwrap();
    handle.ready().await.unwrap();
    let mut call = request(&root);
    call.workspace_id = Some("workspace-a".into());
    fs::write(&call.target_path, "initial").unwrap();
    for (id, asked, resolved) in [
        ("other-ask", "workspace-b", "workspace-a"),
        ("other-reply", "workspace-a", "workspace-b"),
    ] {
        call.call_id = id.into();
        assert_eq!(check(&ctx, &call).await, Vote::Abstain);
        reply_in(
            &ctx,
            &call,
            id,
            Some(PermissionReply::Once),
            Some(asked),
            Some(resolved),
        );
        assert_eq!(check(&ctx, &call).await, Vote::Abstain);
        assert!(manage(&root, "review").unwrap().contains("暂无"));
    }
    reply(&ctx, &call, "same-workspace", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &call).await, Vote::Abstain);
    assert!(manage(&root, "review").unwrap().contains("1 candidate"));
}

#[test]
fn queued_rejections_revoke_candidates_and_active_rules_even_after_switch_off() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .unwrap();
    for auto in [false, true] {
        for active in [false, true] {
            runtime.block_on(disable_with_queued_rejection(auto, active));
        }
    }
}

async fn disable_with_queued_rejection(auto: bool, active: bool) {
    let data = tempfile::tempdir().unwrap();
    let root = data.path().canonicalize().unwrap();
    let admin = |command| manage(&root, command).unwrap();
    admin("on");
    if auto {
        admin("auto-learn on");
    }
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let handle = ctx.plugin(AebaPlugin, root.join("aeba")).await.unwrap();
    handle.ready().await.unwrap();
    let mut edit = request(&root);
    fs::write(&edit.target_path, "initial").unwrap();
    let mut barrier = edit.clone();
    barrier.is_recheck = true;
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    reply(&ctx, &edit, "initial", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &barrier).await, Vote::Abstain);
    if !auto {
        admin("learn");
    }
    assert!(admin("review").contains("1 candidate"));
    if active {
        admin("activate 1");
    }
    edit.call_id = "queued".into();
    let vote = check(&ctx, &edit).await;
    assert_eq!(vote, if active { Vote::Allow } else { Vote::Abstain });

    // Occupy the only blocking thread before the synchronous listener enqueues
    // the reply. The CLI uses its own SQLite connection on this test thread.
    let (ready, started) = tokio::sync::oneshot::channel();
    let (release, wait) = std::sync::mpsc::channel();
    let worker = tokio::task::spawn_blocking(move || {
        ready.send(()).unwrap();
        wait.recv_timeout(std::time::Duration::from_secs(10))
            .unwrap();
    });
    started.await.unwrap();
    reply(&ctx, &edit, "queued", Some(PermissionReply::Reject));
    admin("off");
    release.send(()).unwrap();
    worker.await.unwrap();
    assert_eq!(check(&ctx, &barrier).await, Vote::Abstain);
    let stats = admin("stats");
    assert!(
        stats.contains("拒绝 1") && stats.contains("已撤销 1"),
        "{stats}"
    );
    admin("on");
    assert!(admin("learn").contains("新增 0"));
    assert!(admin("list").contains("暂无"));
    assert_eq!(check(&ctx, &barrier).await, Vote::Abstain);
    handle.dispose().await.unwrap();
}

#[tokio::test]
async fn disabled_checks_and_read_only_rechecks_do_not_need_a_writer() {
    use std::time::Duration;
    use tokio::time::timeout;

    let data = tempfile::tempdir().unwrap();
    let root = data.path().canonicalize().unwrap();
    let admin = |command| manage(&root, command).unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let handle = ctx.plugin(AebaPlugin, root.join("aeba")).await.unwrap();
    handle.ready().await.unwrap();
    let mut edit = request(&root);
    fs::write(&edit.target_path, "sample").unwrap();
    let mut recheck = edit.clone();
    recheck.is_recheck = true;
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    assert!(!root.join("aeba").exists());
    // An empty data directory must not suspend the worker before first use.
    fs::create_dir(root.join("aeba")).unwrap();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    fs::remove_dir(root.join("aeba")).unwrap();

    admin("on");
    admin("auto-learn on");
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    reply(&ctx, &edit, "initial", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &recheck).await, Vote::Abstain);
    admin("activate 1");
    let initial = admin("stats");
    admin("off");

    // A RESERVED lock allows readers. Neither the disabled preflight nor a
    // recheck may request a write lock, even if the target has a live rule.
    let db = rusqlite::Connection::open(root.join("aeba/aeba.sqlite3")).unwrap();
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    let budget = Duration::from_millis(250);
    edit.call_id = "off-rejection".into();
    for call in [&edit, &recheck] {
        assert_eq!(
            timeout(budget, check(&ctx, call)).await.unwrap(),
            Vote::Abstain
        );
    }
    db.execute_batch("ROLLBACK").unwrap();

    // A new call made after switch-off cannot generate evidence of either sign.
    reply(&ctx, &edit, "off-rejection", Some(PermissionReply::Reject));
    edit.call_id = "off-approval".into();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    reply(&ctx, &edit, "off-approval", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &recheck).await, Vote::Abstain);
    admin("on");

    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    assert_eq!(
        timeout(budget, check(&ctx, &recheck)).await.unwrap(),
        Vote::Allow
    );
    db.execute_batch("ROLLBACK").unwrap();
    assert_eq!(admin("stats"), initial);
    edit.call_id = "after-reenable".into();
    assert_eq!(check(&ctx, &edit).await, Vote::Allow);
    assert!(admin("list").contains("hits=1"));
    handle.dispose().await.unwrap();
}

#[tokio::test]
async fn rejection_after_lookup_timeout_revokes_without_waiting_for_storage() {
    use std::time::Duration;
    let data = tempfile::tempdir().unwrap();
    let dir = data.path();
    let root = dir.canonicalize().unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let handle = ctx.plugin(AebaPlugin, dir.join("aeba")).await.unwrap();
    handle.ready().await.unwrap();
    let mut edit = request(&root);
    fs::write(&edit.target_path, "initial").unwrap();
    manage(dir, "on").unwrap();
    manage(dir, "auto-learn on").unwrap();
    let mut barrier = edit.clone();
    barrier.is_recheck = true;
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    reply(&ctx, &edit, "initial", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &barrier).await, Vote::Abstain);
    manage(dir, "activate 1").unwrap();
    assert_eq!(check(&ctx, &barrier).await, Vote::Allow);
    edit.call_id = "busy".into();
    let db = rusqlite::Connection::open(dir.join("aeba/aeba.sqlite3")).unwrap();
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    let result = tokio::time::timeout(Duration::from_millis(250), check(&ctx, &edit)).await;
    assert!(result.is_err());
    // Deliver both events before the blocked check can finish.
    reply(&ctx, &edit, "rejected", Some(PermissionReply::Reject));
    db.execute_batch("ROLLBACK").unwrap();
    assert_eq!(check(&ctx, &barrier).await, Vote::Abstain);
    let stats = manage(dir, "stats").unwrap();
    assert!(
        stats.contains("拒绝 1") && stats.contains("已撤销 1"),
        "{stats}"
    );
    handle.dispose().await.unwrap();
}

async fn submit(ctx: &Context, session: &str, run: &str, submission: &str, text: &str) {
    use agent_runtime_contracts::{
        execution_and_scheduling::{InputOrigin, Prompt},
        services::execution_and_scheduling::events::{
            LoopPromptArgs, LoopPromptOutput, LoopPromptWaterfall,
        },
    };

    let args = LoopPromptArgs {
        session_id: session.into(),
        run_id: run.into(),
        submission_id: submission.into(),
        origin: InputOrigin::User,
        prompt: Prompt::text(text),
    };
    ctx.waterfall::<LoopPromptWaterfall, _, _>(args, |args| async move {
        Ok(LoopPromptOutput::Continue {
            prompt: args.prompt,
        })
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn llm_evidence_only_retains_the_approved_calls_exact_run_input() {
    let data = tempfile::tempdir().unwrap();
    let root = data.path().canonicalize().unwrap();
    manage(&root, "on").unwrap();
    manage(&root, "learner llm").unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let handle = ctx.plugin(AebaPlugin, root.join("aeba")).await.unwrap();
    handle.ready().await.unwrap();
    let mut edit = request(&root);
    fs::write(&edit.target_path, "file body").unwrap();
    let text = "请编辑 README.md";
    for (run, prompt) in [("run", text), ("other", "do not attach this input")] {
        submit(&ctx, &edit.session_id, run, run, prompt).await;
    }
    let mut barrier = edit.clone();
    barrier.is_recheck = true;
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    reply(&ctx, &edit, "approved", Some(PermissionReply::Once));

    let mut missing = edit.clone();
    missing.run_id = None;
    missing.call_id = "missing-run".into();
    assert_eq!(check(&ctx, &missing).await, Vote::Abstain);
    reply(&ctx, &missing, "unbound", Some(PermissionReply::Once));

    let mut wake = edit.clone();
    wake.call_id = "task-wake".into();
    wake.run_id = Some("wake".into());
    submit(
        &ctx,
        &wake.session_id,
        "wake",
        &core_runtime_services::recovery::notification_id("internal-task"),
        "Task summary and private output path",
    )
    .await;
    assert_eq!(check(&ctx, &wake).await, Vote::Abstain);
    reply(&ctx, &wake, "notified", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &barrier).await, Vote::Abstain);

    let db = rusqlite::Connection::open(root.join("aeba/aeba.sqlite3")).unwrap();
    let query = |request_id: &str| {
        db.query_row(
            "SELECT query FROM evidence WHERE request_id=?1",
            [request_id],
            |row| row.get::<_, Option<String>>(0),
        )
        .unwrap()
    };
    assert_eq!(query("approved").as_deref(), Some(text));
    assert_eq!(query("unbound"), None);
    assert_eq!(query("notified"), None);
    assert!(!manage(&root, "learn-status").unwrap().contains(text));

    edit.call_id = "reject".into();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    reply(&ctx, &edit, "rejected", Some(PermissionReply::Reject));
    assert_eq!(check(&ctx, &barrier).await, Vote::Abstain);
    assert_eq!(query("rejected"), None);
    assert_eq!(query("approved"), None);
    handle.dispose().await.unwrap();
}

#[tokio::test]
async fn steer_drops_uncommitted_context_but_preserves_approvals_and_other_sessions() {
    use context_management_contracts::{
        CancellationToken, QuerySource,
        context::{
            context_attachments::{
                AttachmentCollectPayload, AttachmentCollectPhase, attachment_subtype,
            },
            service::context_attachments::AttachmentCollectEvent,
        },
        session::{AttachmentMessage, AttachmentMessageExt},
    };

    let data = tempfile::tempdir().unwrap();
    let root = data.path().canonicalize().unwrap();
    manage(&root, "on").unwrap();
    manage(&root, "learner llm").unwrap();
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    let handle = ctx.plugin(AebaPlugin, root.join("aeba")).await.unwrap();
    handle.ready().await.unwrap();
    let preflight = request(&root);
    fs::write(&preflight.target_path, "initial").unwrap();
    submit(&ctx, "main", "run", "first", "old intent").await;
    submit(&ctx, "other", "run", "second", "other intent").await;
    let mut other = preflight.clone();
    other.session_id = "other".into();
    let mut asked = preflight.clone();
    asked.call_id = "asked".into();
    let mut delayed = preflight.clone();
    delayed.call_id = "delayed".into();
    for call in [&preflight, &asked, &delayed, &other] {
        assert_eq!(check(&ctx, call).await, Vote::Abstain);
    }
    let identity = ask_in(&ctx, &asked, "asked", None);
    let mut barrier = preflight.clone();
    barrier.is_recheck = true;
    assert_eq!(check(&ctx, &barrier).await, Vote::Abstain);

    // A third request is already resolved but cannot commit its evidence.
    let db = rusqlite::Connection::open(root.join("aeba/aeba.sqlite3")).unwrap();
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    reply(&ctx, &delayed, "delayed", Some(PermissionReply::Once));
    tokio::task::yield_now().await;
    let payload = AttachmentCollectPayload {
        session_id: preflight.session_id.clone().into(),
        query_source: QuerySource("main".to_owned()),
        model: core_contracts::ModelRef {
            provider_id: None,
            model_id: "test".into(),
        },
        messages: vec![],
        cancellation: CancellationToken::new(),
        phase: AttachmentCollectPhase::TurnStart {
            turn_id: "next".into(),
        },
        attachments: vec![],
    };
    ctx.waterfall::<AttachmentCollectEvent, _, _>(payload, |_| async move {
        Ok(vec![AttachmentMessage::text(
            attachment_subtype::STEER,
            "new intent".to_owned(),
        )])
    })
    .await
    .unwrap();
    db.execute_batch("ROLLBACK").unwrap();

    resolve_in(
        &ctx,
        &asked,
        "asked",
        Some(PermissionReply::Once),
        None,
        identity,
    );
    reply(&ctx, &preflight, "preflight", Some(PermissionReply::Once));
    reply(&ctx, &other, "other", Some(PermissionReply::Once));
    let mut after = preflight.clone();
    after.call_id = "after".into();
    assert_eq!(check(&ctx, &after).await, Vote::Abstain);
    reply(&ctx, &after, "after", Some(PermissionReply::Once));
    assert_eq!(check(&ctx, &barrier).await, Vote::Abstain);
    let retained = |id: &str| {
        db.query_row(
            "SELECT query FROM evidence WHERE request_id=?1 AND approved=1 AND pending=1",
            [id],
            |row| row.get::<_, Option<String>>(0),
        )
        .unwrap()
    };
    for id in ["preflight", "asked", "delayed", "after"] {
        assert_eq!(retained(id), None, "{id}");
    }
    assert_eq!(retained("other").as_deref(), Some("other intent"));
    handle.dispose().await.unwrap();
}

#[tokio::test]
async fn missing_model_service_keeps_automatic_learning_pending_and_approvals_live() {
    use std::time::Duration;
    let data = tempfile::tempdir().unwrap();
    let root = data.path().canonicalize().unwrap();
    for command in ["on", "learner llm", "learn-interval 1", "auto-learn on"] {
        manage(&root, command).unwrap();
    }
    let runtime = Runtime::new(tokio::runtime::Handle::current());
    let ctx = runtime.context();
    // Deliberately omit the model selector. The real worker should report
    // the missing service and retain this approval without making a grant.
    let handle = ctx.plugin(AebaPlugin, root.join("aeba")).await.unwrap();
    handle.ready().await.unwrap();
    let mut edit = request(&root);
    fs::write(&edit.target_path, "file body").unwrap();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    reply(&ctx, &edit, "approved", Some(PermissionReply::Once));
    let status = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            tokio::time::sleep(Duration::from_millis(150)).await;
            let status = manage(&root, "learn-status").unwrap();
            if status.contains("last_error=model_selector") {
                break status;
            }
        }
    })
    .await
    .expect("automatic learner should notice the missing selector");
    assert!(
        status.contains("pending=1") && status.contains("failures=1"),
        "{status}"
    );
    assert!(manage(&root, "review").unwrap().contains("暂无"));
    edit.call_id = "after-failure".into();
    assert_eq!(check(&ctx, &edit).await, Vote::Abstain);
    handle.dispose().await.unwrap();
}
