//! Transactional controls shared by the CLI and the background learner.
use super::{Key, Result, Store, StoreError};
use rusqlite::{Connection, Row, Transaction, TransactionBehavior, params};
use std::path::Path;

pub(super) fn upgrade(tx: &Transaction<'_>) -> Result<()> {
    let version = tx.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))?;
    if version == 1 {
        tx.execute_batch(
            "ALTER TABLE evidence ADD COLUMN query TEXT;
             ALTER TABLE evidence ADD COLUMN support INTEGER NOT NULL DEFAULT 0 CHECK(support IN (0,1));
             ALTER TABLE rules ADD COLUMN source TEXT NOT NULL DEFAULT 'local'
                 CHECK(source IN ('local','explicit','inferred'));
             CREATE INDEX IF NOT EXISTS revoked_by_target
                 ON rules(subject,workspace,operation,path,id) WHERE state='revoked';
             CREATE INDEX waiting_by_id ON evidence(id) WHERE pending=1;
             CREATE INDEX support_by_target ON evidence(subject,workspace,operation,path) WHERE support=1;
             CREATE TABLE learner(
                 id INTEGER PRIMARY KEY CHECK(id=1),
                 llm INTEGER NOT NULL DEFAULT 0 CHECK(llm IN (0,1)),
                 generation INTEGER NOT NULL DEFAULT 0,
                 threshold INTEGER NOT NULL DEFAULT 10 CHECK(threshold BETWEEN 1 AND 1000),
                 requested INTEGER NOT NULL DEFAULT 0,
                 ticket INTEGER NOT NULL DEFAULT 0,
                 lease_until INTEGER NOT NULL DEFAULT 0,
                 failures INTEGER NOT NULL DEFAULT 0,
                 retry_at INTEGER NOT NULL DEFAULT 0,
                 last_error TEXT NOT NULL DEFAULT 'none',
                 calls INTEGER NOT NULL DEFAULT 0,
                 input_tokens INTEGER NOT NULL DEFAULT 0,
                 output_tokens INTEGER NOT NULL DEFAULT 0,
                 cached_input_tokens INTEGER NOT NULL DEFAULT 0,
                 cost_micros INTEGER NOT NULL DEFAULT 0,
                 unreported INTEGER NOT NULL DEFAULT 0,
                 skipped INTEGER NOT NULL DEFAULT 0
             ) STRICT;
             INSERT INTO learner(id) VALUES(1);
             PRAGMA user_version=2;",
        )?;
    }
    if version <= 2 {
        tx.execute_batch(
            "CREATE TABLE approval_epochs(
                 subject TEXT NOT NULL, workspace TEXT NOT NULL, operation TEXT NOT NULL, path TEXT NOT NULL,
                 epoch INTEGER NOT NULL CHECK(epoch>0),
                 PRIMARY KEY(subject,workspace,operation,path)
             ) WITHOUT ROWID, STRICT;
             INSERT INTO approval_epochs SELECT subject,workspace,operation,path,max(id)
                 FROM rules WHERE state='revoked' GROUP BY subject,workspace,operation,path;
             ALTER TABLE evidence ADD COLUMN batch_cap INTEGER NOT NULL DEFAULT 8 CHECK(batch_cap BETWEEN 0 AND 8);
             CREATE INDEX ready_by_id ON evidence(id) WHERE pending=1 AND batch_cap>0;
             PRAGMA user_version=3;",
        )?;
    }
    Ok(())
}

pub(super) fn read_key(row: &Row<'_>) -> rusqlite::Result<Key> {
    Ok(Key {
        subject: row.get(0)?,
        workspace: row.get(1)?,
        operation: row.get(2)?,
        path: row.get(3)?,
    })
}

pub(super) fn forget(tx: &Transaction<'_>, key: &Key) -> Result<()> {
    // Called once per effective rejection or manual revocation, even when
    // there has never been a candidate for this target.
    tx.execute(
        "INSERT INTO approval_epochs VALUES(?1,?2,?3,?4,1)
         ON CONFLICT(subject,workspace,operation,path) DO UPDATE SET epoch=epoch+1",
        params![key.subject, key.workspace, key.operation, key.path],
    )?;
    tx.execute(
        "UPDATE evidence SET pending=0,support=0,query=NULL
         WHERE (pending=1 OR support=1) AND (subject,workspace,operation,path)=(?1,?2,?3,?4)",
        params![key.subject, key.workspace, key.operation, key.path],
    )?;
    Ok(())
}

pub(super) fn uses_llm(db: &Connection) -> Result<bool> {
    Ok(db.query_row("SELECT llm FROM learner WHERE id=1", [], |row| row.get(0))?)
}

pub(super) fn schedule(tx: &Transaction<'_>) -> Result<String> {
    // Freeze the manual request at the current tail. Later approvals wait for
    // another explicit request or the next automatic pass.
    let tail: Option<i64> =
        tx.query_row("SELECT max(id) FROM evidence WHERE pending=1", [], |row| {
            row.get(0)
        })?;
    let Some(tail) = tail else {
        return Ok("暂无待学习的审批记录。".into());
    };
    // Only an explicit manual pass retries isolated singletons.
    tx.execute(
        "UPDATE evidence SET batch_cap=1 WHERE pending=1 AND batch_cap=0",
        [],
    )?;
    tx.execute(
        "UPDATE learner SET requested=?1,failures=0,retry_at=0,last_error='none' WHERE id=1",
        [tail],
    )?;
    Ok("已排队，由使用相同数据目录的 Core 后台学习。使用 learn-status 查看进度。".into())
}

// A result already in flight must be discarded even after a rapid off/on.
fn cancel(tx: &Transaction<'_>, clear_queries: bool) -> Result<()> {
    tx.execute(
        "UPDATE learner SET ticket=ticket+1,requested=0,lease_until=0,
         failures=0,retry_at=0,last_error='none' WHERE id=1",
        [],
    )?;
    if clear_queries {
        tx.execute("UPDATE learner SET generation=generation+1 WHERE id=1", [])?;
        tx.execute(
            "UPDATE evidence SET query=NULL WHERE pending=1 AND query IS NOT NULL",
            [],
        )?;
    }
    Ok(())
}

impl Store {
    pub(crate) fn capture_generation(dir: &Path) -> Option<i64> {
        // A read miss (including a v1 database) must not opt a user into
        // collecting their input, create a store, or trigger migration.
        Self::existing(dir).ok().and_then(|store| {
            store
                .db
                .query_row(
                    "SELECT generation FROM settings JOIN learner USING(id) WHERE id=1 AND enabled=1 AND llm=1",
                    [],
                    |row| row.get(0),
                )
                .ok()
        })
    }

    pub(super) fn set_learner(&mut self, llm: bool) -> Result<String> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        if uses_llm(&tx)? != llm {
            cancel(&tx, true)?;
            tx.execute("UPDATE learner SET llm=?1 WHERE id=1", [llm])?;
        }
        tx.commit()?;
        Ok(if llm {
            "learner llm。学习时会向 Core 配置的小模型发送相对路径、操作类型、批准次数和可用的用户原文，可能产生费用。候选需手动激活。"
        } else {
            "learner local。仅在本地统计审批次数，候选需手动激活。"
        }.into())
    }

    pub(super) fn set_interval(&mut self, text: &str) -> Result<String> {
        let Ok(n @ 1..=1000) = text.parse::<u32>() else {
            return Err(StoreError::Usage(
                "learn-interval 需要 1 到 1000 之间的整数。",
            ));
        };
        self.db
            .execute("UPDATE learner SET threshold=?1 WHERE id=1", [n])?;
        Ok(format!(
            "learn-interval {n}。模型自动学习每积累 {n} 条待学习审批触发，不足时等待 60 秒也会触发。"
        ))
    }

    pub(super) fn set_switch(&mut self, auto: bool, value: bool) -> Result<()> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let sql = if auto {
            "UPDATE settings SET auto_learn=?1 WHERE id=1"
        } else {
            "UPDATE settings SET enabled=?1 WHERE id=1"
        };
        tx.execute(sql, [value])?;
        if !value {
            cancel(&tx, !auto)?;
        }
        tx.commit()?;
        Ok(())
    }

    pub(super) fn learn_status(&self) -> Result<String> {
        Ok(self.db.query_row(
            "SELECT llm,threshold,
                    (SELECT count(*) FROM evidence WHERE pending=1),
                    (SELECT count(*) FROM evidence WHERE pending=1 AND batch_cap>0 AND id<=learner.requested),
                    lease_until>unixepoch(),failures,retry_at,last_error,calls,
                    input_tokens,output_tokens,cached_input_tokens,cost_micros,skipped,unreported,
                    (SELECT count(*) FROM evidence WHERE pending=1 AND batch_cap=0)
             FROM learner WHERE id=1",
            [],
            |row| {
                let learner = if row.get::<_, bool>(0)? { "llm" } else { "local" };
                let value = |i| row.get::<usize, i64>(i);
                Ok(format!(
                    "learner={learner} interval={} pending={} queued={} running={} failures={} retry_at={} last_error={} calls={} input_tokens={} output_tokens={} cached_input_tokens={} cost_micros={} skipped={} unreported={} blocked={}",
                    value(1)?, value(2)?, value(3)?, row.get::<_, bool>(4)?, value(5)?,
                    value(6)?, row.get::<_, String>(7)?, value(8)?, value(9)?, value(10)?,
                    value(11)?, value(12)?, value(13)?, value(14)?, value(15)?
                ))
            },
        )?)
    }
}
