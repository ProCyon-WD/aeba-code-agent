use super::*;
use crate::store::{CapturedQuery, Evidence, FILE, SCHEMA};
use tempfile::{TempDir, tempdir};

const BOTH: &str =
    r#"[{"id":1,"duration":"inferred","quote":null},{"id":2,"duration":"inferred","quote":null}]"#;
const ONE: &str = r#"[{"id":1,"duration":"inferred","quote":null}]"#;

fn fixture() -> Result<(TempDir, Store, Key)> {
    let root = tempdir()?;
    let mut db = Store::open(&root.path().join("aeba"))?;
    db.command("on")?;
    db.command("learner llm")?;
    let key = Key {
        subject: "alice".into(),
        workspace: "/work".into(),
        operation: "edit".into(),
        path: "/work/src/main.rs".into(),
    };
    Ok((root, db, key))
}

fn reply(db: &mut Store, key: &Key, id: &str, query: Option<&str>) -> Result<()> {
    db.record_reply(&Evidence {
        key: key.clone(),
        session: "s".into(),
        id: id.into(),
        approved: true,
        epoch: db.epoch(key)?,
        query: query.map(|text| CapturedQuery {
            generation: 1,
            text: text.to_owned(),
        }),
    })
}

fn saved_queries(db: &Store) -> Result<i64> {
    Ok(db
        .db
        .query_row("SELECT count(query) FROM evidence", [], |row| row.get(0))?)
}

fn commit(db: &mut Store, batch: &Batch, raw: &str) -> Result<()> {
    db.finish(
        batch,
        learning::parse(&batch.samples, raw).ok_or("invalid_response"),
        Some(ModelUsage {
            input_tokens: 7,
            output_tokens: 2,
            cached_input_tokens: 3,
            cost_micros: 15,
        }),
    )
}

#[test]
fn existing_v1_is_read_only_until_first_write_and_never_opts_in() -> Result<()> {
    let root = tempdir()?;
    let dir = root.path().join("aeba");
    super::super::prepare_private_storage(&dir, &dir.join(FILE), true)?;
    let conn = Connection::open(dir.join(FILE))?;
    conn.execute_batch(SCHEMA)?;
    conn.execute_batch(
        "UPDATE settings SET enabled=1,auto_learn=1;
       INSERT INTO rules(subject,workspace,operation,path,approvals,state)
       VALUES('alice','/work','edit','/work/old',1,'active');",
    )?;
    let mut db = Store::existing(&dir)?;
    assert!(Store::capture_generation(&dir).is_none());
    assert!(db.claim()?.is_none());
    assert_eq!(
        conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?,
        1
    );
    let key = Key {
        subject: "alice".into(),
        workspace: "/work".into(),
        operation: "edit".into(),
        path: "/work/new".into(),
    };
    reply(&mut db, &key, "1", Some("do not retain"))?;
    assert_eq!(saved_queries(&db)?, 0);
    assert!(db.claim()?.is_none());
    let mut admin = Store::open(&dir)?;
    assert!(admin.command("status")?.contains("learner local"));
    let rules = admin.command("list")?;
    assert!(rules.contains("1 active") && rules.contains("2 candidate"));
    Ok(())
}

#[test]
fn explicit_requires_real_approval_clears_text_and_needs_activation() -> Result<()> {
    let (_root, mut db, key) = fixture()?;
    assert!(db.command("learn")?.contains("暂无"));
    assert!(db.claim()?.is_none());
    let text = "以后允许编辑 src/main.rs";
    reply(&mut db, &key, "1", Some(text))?;
    reply(&mut db, &key, "1", Some(text))?;
    assert_eq!(saved_queries(&db)?, 1);
    assert!(db.claim()?.is_none());
    db.command("learn")?;
    let batch = db.claim()?.unwrap();
    assert_eq!(batch.samples.len(), 1);
    assert_eq!(batch.samples[0].query.as_deref(), Some(text));
    commit(
        &mut db,
        &batch,
        r#"[{"id":1,"duration":"ongoing","quote":"以后允许编辑 src/main.rs"}]"#,
    )?;
    assert_eq!(saved_queries(&db)?, 0);
    assert_eq!(db.peek(&key)?, None);
    let review = db.command("review")?;
    assert!(review.contains("source=explicit") && review.contains("approvals=1"));
    assert!(!review.contains(text));
    db.command("activate 1")?;
    assert_eq!(db.peek(&key)?, Some(1));
    assert!(db.claim()?.is_none());
    Ok(())
}

#[test]
fn inferred_needs_two_model_selected_approvals_and_never_replays_old_history() -> Result<()> {
    let (_root, mut db, key) = fixture()?;
    for id in ["1", "2"] {
        reply(&mut db, &key, id, None)?;
    }
    db.command("learn")?;
    let batch = db.claim()?.unwrap();
    reply(&mut db, &key, "3", None)?;
    commit(&mut db, &batch, ONE)?;
    assert!(db.claim()?.is_none());
    assert!(!db.command("review")?.contains("candidate"));
    db.command("learn")?;
    let next = db.claim()?.unwrap();
    assert_eq!(next.samples.len(), 1);
    assert_eq!(next.samples[0].approvals, 2);
    commit(&mut db, &next, ONE)?;
    assert!(
        db.command("review")?
            .contains("approvals=2 hits=0 source=inferred")
    );
    db.command("revoke 1")?;
    reply(&mut db, &key, "4", None)?;
    db.command("learn")?;
    let after = db.claim()?.unwrap();
    assert_eq!(after.samples[0].approvals, 1);
    commit(&mut db, &after, ONE)?;
    assert!(!db.command("review")?.contains("candidate"));
    Ok(())
}

#[test]
fn threshold_timeout_and_bounded_batches_drain_to_the_snapshot() -> Result<()> {
    let (root, mut db, key) = fixture()?;
    let mut other = Store::existing(&root.path().join("aeba"))?;
    for invalid in ["0", "1001", "x"] {
        assert!(db.command(&format!("learn-interval {invalid}")).is_err());
    }
    db.command("learn-interval 10")?;
    db.command("auto-learn on")?;
    for id in 1..10 {
        reply(&mut db, &key, &id.to_string(), None)?;
    }
    assert!(db.claim()?.is_none());
    let different = Key {
        path: "/another/src/main.rs".into(),
        workspace: "/another".into(),
        ..key.clone()
    };
    reply(&mut db, &different, "10", None)?;
    let first = db.claim()?.unwrap();
    assert_eq!(first.samples.len(), 8);
    assert!(other.claim()?.is_none());
    assert_eq!(first.samples[0].approvals, 8);
    commit(&mut db, &first, BOTH)?;
    db.command("activate 1")?;
    let second = other.claim()?.unwrap();
    assert_eq!(second.samples.len(), 1);
    assert_eq!(second.samples[0].approvals, 3);
    commit(&mut other, &second, ONE)?;
    assert_eq!(db.peek(&key)?, Some(1));
    assert!(db.command("list")?.contains("approvals=3"));
    let last = db.claim()?.unwrap();
    assert_eq!(last.samples[0].approvals, 1);
    assert_eq!(last.rows[0].key, different);
    commit(&mut db, &last, ONE)?;
    assert!(db.claim()?.is_none());
    reply(&mut db, &different, "11", None)?;
    db.db.execute(
        "UPDATE evidence SET recorded_at=unixepoch()-61 WHERE pending=1",
        [],
    )?;
    let timeout = db.claim()?.unwrap();
    commit(&mut db, &timeout, ONE)?;
    assert!(db.command("review")?.contains("/another"));
    Ok(())
}

#[test]
fn rejection_revoke_and_setting_changes_discard_late_predictions() -> Result<()> {
    for action in ["reject", "revoke", "off", "auto-learn off", "learner local"] {
        let (_root, mut db, key) = fixture()?;
        db.command("auto-learn on")?;
        for id in ["a", "b"] {
            reply(&mut db, &key, id, Some("src/main.rs"))?;
        }
        if action == "revoke" {
            db.command("learn")?;
            let prior = db.claim()?.unwrap();
            for id in ["c", "d"] {
                reply(&mut db, &key, id, None)?;
            }
            commit(&mut db, &prior, BOTH)?;
        }
        db.command("learn")?;
        let batch = db.claim()?.unwrap();
        match action {
            "reject" => db.record(&key, "s", "rejection", false)?,
            "revoke" => {
                db.command("revoke 1")?;
            }
            _ => {
                db.command(action)?;
                db.command("on")?;
                db.command("learner llm")?;
            }
        }
        commit(&mut db, &batch, BOTH)?;
        if action != "auto-learn off" {
            assert_eq!(saved_queries(&db)?, 0);
        }
        assert!(!db.command("list")?.contains("candidate"), "{action}");
        assert!(db.command("learn-status")?.contains("running=false"));
        assert_eq!(support(&db.db, &key)?, 0);
    }
    Ok(())
}

#[test]
fn failed_predictions_pause_without_fallback_and_manual_retry_preserves_cost() -> Result<()> {
    let (_root, mut db, key) = fixture()?;
    db.command("learn-interval 1")?;
    db.command("auto-learn on")?;
    reply(&mut db, &key, "1", Some("private"))?;
    for attempt in 1..=3 {
        let batch = db.claim()?.unwrap();
        commit(&mut db, &batch, r#"[{"id":99,"duration":"inferred"}]"#)?;
        assert!(db.claim()?.is_none());
        db.db.execute("UPDATE learner SET retry_at=0", [])?;
        assert!(
            db.command("learn-status")?
                .contains(&format!("failures={attempt}"))
        );
    }
    assert!(db.claim()?.is_none());
    assert_eq!(saved_queries(&db)?, 1);
    assert!(!db.command("review")?.contains("candidate"));
    db.command("learn")?;
    let retry = db.claim()?.unwrap();
    commit(&mut db, &retry, "[]")?;
    let status = db.command("learn-status")?;
    assert!(status.contains("pending=0") && status.contains("failures=0"));
    assert!(
        status.contains(
            "calls=4 input_tokens=28 output_tokens=8 cached_input_tokens=12 cost_micros=60"
        )
    );
    assert!(!status.contains("private"));
    assert!(status.contains("unreported=0"));
    assert_eq!(saved_queries(&db)?, 0);
    Ok(())
}

#[test]
fn expired_worker_cannot_consume_a_new_lease_or_resurrect_a_rejected_call() -> Result<()> {
    let (_root, mut db, key) = fixture()?;
    for id in ["1", "2"] {
        reply(&mut db, &key, id, None)?;
    }
    db.command("learn")?;
    let stale = db.claim()?.unwrap();
    db.db
        .execute("UPDATE learner SET lease_until=unixepoch()-1", [])?;
    let replacement = db.claim()?.unwrap();
    commit(&mut db, &stale, BOTH)?;
    assert!(db.command("learn-status")?.contains("running=true"));
    commit(&mut db, &replacement, "[]")?;
    assert!(!db.command("review")?.contains("candidate"));
    assert!(db.claim()?.is_none());
    Ok(())
}

#[test]
fn malformed_targets_do_not_leave_the_machine_or_strand_following_rows() -> Result<()> {
    let (_root, mut db, key) = fixture()?;
    let bad = Key {
        path: "/outside/file".into(),
        ..key.clone()
    };
    reply(&mut db, &bad, "1", Some("sensitive"))?;
    reply(&mut db, &key, "2", None)?;
    db.command("learn")?;
    let batch = db.claim()?.unwrap();
    assert_eq!(batch.samples.len(), 1);
    assert_eq!(batch.samples[0].path, "src/main.rs");
    assert_eq!(saved_queries(&db)?, 0);
    assert!(db.command("learn-status")?.contains("skipped=1"));
    Ok(())
}

#[test]
fn switching_privacy_settings_invalidates_prompts_still_awaiting_approval() -> Result<()> {
    for (stop, resume) in [("off", "on"), ("learner local", "learner llm")] {
        let (root, mut db, key) = fixture()?;
        let dir = root.path().join("aeba");
        let generation = Store::capture_generation(&dir).unwrap();
        let prior = Evidence {
            key: key.clone(),
            session: "s".into(),
            id: "pending".into(),
            approved: true,
            epoch: 0,
            query: Some(CapturedQuery {
                generation,
                text: "prior opt-in".into(),
            }),
        };
        db.command(stop)?;
        assert!(Store::capture_generation(&dir).is_none());
        db.command(resume)?;
        assert_ne!(Store::capture_generation(&dir), Some(generation));
        db.record_reply(&prior)?;
        assert_eq!(saved_queries(&db)?, 0);
        db.command("learn")?;
        let batch = db.claim()?.unwrap();
        assert!(batch.samples[0].query.is_none());
        commit(&mut db, &batch, ONE)?;
        assert!(!db.command("review")?.contains("candidate"));
    }
    Ok(())
}

#[test]
fn a_duplicate_rejection_clears_text_even_if_it_overwrites_an_approval() -> Result<()> {
    let (_root, mut db, key) = fixture()?;
    reply(&mut db, &key, "a", Some("private"))?;
    db.record(&key, "s", "a", false)?;
    assert_eq!(saved_queries(&db)?, 0);
    assert!(db.command("learn")?.contains("暂无"));
    assert!(db.claim()?.is_none());
    Ok(())
}

#[test]
fn missing_usage_is_visible_and_extreme_provider_counts_cannot_block_commits() -> Result<()> {
    let (_root, mut db, key) = fixture()?;
    reply(&mut db, &key, "1", None)?;
    for usage in [
        None,
        Some(ModelUsage::default()),
        Some(ModelUsage {
            input_tokens: u64::MAX,
            ..Default::default()
        }),
    ] {
        db.command("learn")?;
        let batch = db.claim()?.unwrap();
        db.finish(&batch, Err("model_call"), usage)?;
    }
    db.command("learn")?;
    let batch = db.claim()?.unwrap();
    commit(&mut db, &batch, ONE)?;
    let status = db.command("learn-status")?;
    assert!(status.contains("pending=0") && status.contains("unreported=2"));
    assert!(status.contains("input_tokens=9223372036854775807"));
    Ok(())
}

#[test]
fn progress_polling_does_not_need_the_approval_writers_lock() -> Result<()> {
    let (root, mut db, key) = fixture()?;
    let dir = root.path().join("aeba");
    reply(&mut db, &key, "1", None)?;
    let tx = db
        .db
        .transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute("UPDATE evidence SET pending=0", [])?;
    let mut admin = Store::open(&dir)?;
    assert!(admin.command("learn-status")?.contains("pending=1"));
    assert!(admin.command("status")?.contains("learner llm"));
    tx.rollback()?;
    Ok(())
}
