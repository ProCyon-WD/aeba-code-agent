use super::*;
use std::{sync::Barrier, thread};
use tempfile::tempdir;

fn key() -> Key {
    Key {
        subject: "alice".into(),
        workspace: "/work".into(),
        operation: "Edit".into(),
        path: "/work/src/main.rs".into(),
    }
}

#[test]
fn disabled_by_default_and_status_commands_do_not_mutate_state() -> Result<()> {
    let root = tempdir()?;
    let mut store = Store::open(&root.path().join("aeba"))?;
    assert!(!store.enabled()?);
    let initial = store.command("stats")?;
    store.record(&key(), "session", "ignored", true)?;
    assert_eq!(store.lookup(&key())?, None);
    assert_eq!(store.command("stats")?, initial);
    assert!(store.command("status")?.contains("auto-learn off"));
    store.command("on")?;
    store.record(&key(), "session", "request", true)?;
    let before = store.db.total_changes();
    for args in [
        "",
        "status",
        "review",
        "list",
        "stats",
        "help",
        "activate -1",
        "revoke 1;",
    ] {
        assert!(!store.command(args)?.is_empty());
    }
    assert_eq!(store.db.total_changes(), before);
    assert_eq!(store.lookup(&key())?, None);
    Ok(())
}

#[test]
fn learns_once_per_key_and_requires_explicit_activation_across_restarts() -> Result<()> {
    let root = tempdir()?;
    let dir = root.path().join("aeba");
    let mut store = Store::open(&dir)?;
    store.command("on")?;
    for session in ["s1", "s1", "s2"] {
        store.record(&key(), session, "r1", true)?;
    }
    assert!(store.command("stats")?.contains("批准 2"));
    assert!(!store.command("list")?.contains("candidate"));
    store.command("activate 1")?;
    assert_eq!(store.lookup(&key())?, None);
    assert!(store.command("learn")?.contains("新增 1"));
    assert!(store.command("learn")?.contains("新增 0"));
    assert!(store.command("review")?.contains("1 candidate"));
    assert!(store.command("review")?.contains("approvals=2"));
    store.record(&key(), "s1", "r2", true)?;
    assert!(store.command("learn")?.contains("新增 0"));
    assert!(store.command("review")?.contains("approvals=3"));
    drop(store);

    let mut store = Store::open(&dir)?;
    assert!(store.enabled()?);
    assert_eq!(store.lookup(&key())?, None);
    store.command("activate 1")?;
    assert_eq!(store.peek(&key())?, Some(1));
    assert_eq!(store.lookup(&key())?, Some(1));
    assert!(!store.command("review")?.contains("candidate"));
    for different in [
        Key {
            subject: "bob".into(),
            ..key()
        },
        Key {
            workspace: "/".into(),
            ..key()
        },
        Key {
            operation: "Write".into(),
            ..key()
        },
        Key {
            path: "/work/src/Main.rs".into(),
            ..key()
        },
        Key {
            path: "/work/src/main.rs.bak".into(),
            ..key()
        },
    ] {
        assert_eq!(store.lookup(&different)?, None);
    }
    drop(store);
    let mut store = Store::open(&dir)?;
    assert_eq!(store.lookup(&key())?, Some(1));
    assert!(store.command("list")?.contains("hits=2"));
    store.command("off")?;
    assert_eq!(store.peek(&key())?, None);
    assert_eq!(store.lookup(&key())?, None);
    assert!(store.command("stats")?.contains("累计命中 2"));
    Ok(())
}

#[test]
fn revocation_including_while_disabled_never_reuses_old_evidence_or_ids() -> Result<()> {
    let root = tempdir()?;
    let dir = root.path().join("aeba");
    let mut store = Store::open(&dir)?;
    store.command("on")?;
    store.record(&key(), "s", "one", true)?;
    store.command("learn")?;
    store.record(&key(), "s", "two", true)?;
    store.command("activate 1")?;
    store.command("off")?;
    store.command("revoke 1")?;
    drop(store);

    let mut store = Store::open(&dir)?;
    assert!(!store.enabled()?);
    store.command("on")?;
    store.record(&key(), "s", "one", true)?;
    assert!(store.command("learn")?.contains("新增 0"));
    store.command("activate 1")?;
    assert_eq!(store.lookup(&key())?, None);
    store.record(&key(), "s", "three", true)?;
    store.command("learn")?;
    assert!(store.command("review")?.contains("2 candidate"));
    assert!(store.command("review")?.contains("approvals=1"));
    store.command("revoke 2")?;
    store.command("activate 2")?;
    assert_eq!(store.lookup(&key())?, None);
    assert!(store.command("learn")?.contains("新增 0"));
    Ok(())
}

#[test]
fn denial_disarms_only_the_matching_pending_candidate_or_active_rule() -> Result<()> {
    let root = tempdir()?;
    let mut store = Store::open(&root.path().join("aeba"))?;
    store.command("on")?;
    store.record(&key(), "s", "yes", true)?;
    store.record(&key(), "s", "no", false)?;
    assert!(store.command("learn")?.contains("新增 0"));
    store.command("auto-learn on")?;
    store.record(&key(), "s", "candidate", true)?;
    assert_eq!(store.lookup(&key())?, None);
    store.record(&key(), "s", "deny-candidate", false)?;
    store.command("activate 1")?;
    assert_eq!(store.lookup(&key())?, None);
    let other = Key {
        path: "/work/src/lib.rs".into(),
        ..key()
    };
    store.record(&key(), "s", "again", true)?;
    store.record(&other, "s", "other", true)?;
    store.command("activate 2")?;
    store.command("activate 3")?;
    assert_eq!(store.lookup(&key())?, Some(2));
    store.record(&key(), "s", "deny-active", false)?;
    assert_eq!(store.lookup(&key())?, None);
    assert_eq!(store.lookup(&other)?, Some(3));
    assert!(store.command("learn")?.contains("新增 0"));
    assert!(store.command("stats")?.contains("拒绝 3"));
    Ok(())
}

#[test]
fn independent_connections_serialize_learning_hits_and_revocation() -> Result<()> {
    let root = tempdir()?;
    let dir = root.path().join("aeba");
    let mut first = Store::open(&dir)?;
    let mut second = Store::open(&dir)?;
    first.command("on")?;
    assert!(second.enabled()?);
    let barrier = Barrier::new(4);
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                barrier.wait();
                let mut worker = Store::open(&dir).unwrap();
                worker.record(&key(), "s", "same", true).unwrap();
                worker.command("learn").unwrap();
                worker.command("activate 1").unwrap();
                for _ in 0..5 {
                    assert_eq!(worker.lookup(&key()).unwrap(), Some(1));
                }
            });
        }
    });
    assert!(first.command("stats")?.contains("批准 1"));
    assert!(second.command("list")?.contains("hits=20"));
    first.command("off")?;
    assert_eq!(second.lookup(&key())?, None);
    second.command("on")?;
    assert_eq!(first.lookup(&key())?, Some(1));
    second.command("revoke 1")?;
    assert_eq!(first.peek(&key())?, None);
    assert_eq!(first.lookup(&key())?, None);
    Ok(())
}

#[test]
fn review_escapes_terminal_input_and_omits_approval_identifiers() -> Result<()> {
    let root = tempdir()?;
    let mut store = Store::open(&root.path().join("aeba"))?;
    store.command("on")?;
    let unsafe_name = Key {
        path: "/work/\x1b[2J\n2 active".into(),
        ..key()
    };
    store.record(&unsafe_name, "private-session", "private-request", true)?;
    store.command("learn")?;
    let text = store.command("review")?;
    assert_eq!(text.lines().count(), 1);
    assert!(!text.contains('\x1b'));
    assert!(!text.contains("private-"));
    Ok(())
}

#[cfg(unix)]
#[test]
fn unix_storage_rejects_links_and_insecure_permissions() -> Result<()> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
    let root = tempdir()?;
    let dir = root.path().join("aeba");
    let file = dir.join(FILE);
    drop(Store::open(&dir)?);
    assert_eq!(fs::metadata(&file)?.mode() & 0o777, 0o600);
    assert_eq!(fs::metadata(&dir)?.mode() & 0o777, 0o700);
    let link = root.path().join("link");
    symlink(&dir, &link)?;
    assert!(Store::open(&link).is_err());
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644))?;
    assert!(Store::open(&dir).is_err());
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600))?;
    let other = root.path().join("other");
    fs::hard_link(&file, &other)?;
    assert!(Store::open(&dir).is_err());
    fs::remove_file(&file)?;
    symlink(&other, &file)?;
    assert!(Store::open(&dir).is_err());
    Ok(())
}
