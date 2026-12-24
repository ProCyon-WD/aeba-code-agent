//! Exercise the actual process status and output streams consumed by shell scripts.
use rusqlite::Connection;
use std::{path::Path, process::Command};
use tempfile::tempdir;

const CLI: &str = env!("CARGO_BIN_EXE_codeagent-aeba");

fn run(dir: &Path, args: &[&str], expected: i32) {
    let output = Command::new(CLI)
        .arg("--data-dir")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(expected), "{args:?}: {output:?}");
    assert_eq!(output.stdout.is_empty(), expected != 0, "{args:?}");
    assert_eq!(output.stderr.is_empty(), expected == 0, "{args:?}");
}

#[test]
fn help_succeeds_but_malformed_commands_report_usage() {
    let root = tempdir().unwrap();
    let dir = root.path();
    for help in ["help", "-h", "--help"] {
        let output = Command::new(CLI).arg(help).output().unwrap();
        assert!(output.status.success() && !output.stdout.is_empty());
        run(dir, &[help], 0);
    }
    run(dir, &[], 0);
    run(dir, &["actiavte", "1"], 2);
    run(dir, &["activate"], 2);
    run(dir, &["activate", "abc"], 2);
    run(dir, &["revoke", "0"], 2);
    run(dir, &["auto-learn", "maybe"], 2);
    run(dir, &["on", "extra"], 2);
    run(Path::new("relative"), &["on"], 2);
}

#[test]
fn exit_status_reflects_the_persisted_rule_transition() {
    let root = tempdir().unwrap();
    let dir = root.path();
    run(dir, &["learn"], 1);
    let db = Connection::open(dir.join("aeba/aeba.sqlite3")).unwrap();
    db.execute(
        "INSERT INTO rules(subject,workspace,operation,path,approvals)
         VALUES('alice','/work','edit','/work/notes.txt',1)",
        [],
    )
    .unwrap();
    let state = || {
        db.query_row("SELECT state FROM rules WHERE id=1", [], |row| {
            row.get::<_, String>(0)
        })
        .unwrap()
    };
    run(dir, &["activate", "1"], 1);
    run(dir, &["on"], 0);
    run(dir, &["activate", "999"], 1);
    run(dir, &["revoke", "999"], 1);
    assert_eq!(state(), "candidate");
    run(dir, &["activate", "1"], 0);
    run(dir, &["activate", "1"], 1);
    assert_eq!(state(), "active");
    run(dir, &["revoke", "1"], 0);
    run(dir, &["revoke", "1"], 0);
    run(dir, &["activate", "1"], 1);
    assert_eq!(state(), "revoked");
}
