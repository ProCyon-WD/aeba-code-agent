//! A local approval is evidence for one exact key. Only `activate` can grant it.
//! All connections share the switches and rules in SQLite, with no in-memory cache.

mod offline;
mod settings;

use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use std::{
    fmt, fs, io,
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Key {
    pub subject: String,
    pub workspace: String,
    pub operation: String,
    pub path: String,
}

pub(crate) struct Store {
    db: Connection,
}

// Input captured before an opt-out must never be persisted on a later opt-in,
// even if the user answered an outstanding prompt after both changes.
#[derive(Clone)]
pub(crate) struct CapturedQuery {
    pub generation: i64,
    pub text: Arc<Mutex<Option<String>>>,
}

impl CapturedQuery {
    pub(crate) fn new(generation: i64, text: String) -> Self {
        Self {
            generation,
            text: Arc::new(Mutex::new(Some(text))),
        }
    }
}

pub(crate) struct Evidence {
    pub key: Key,
    pub session: String,
    pub id: String,
    pub approved: bool,
    pub epoch: i64,
    pub query: Option<CapturedQuery>,
}

// Neither SQLite diagnostics nor OS errors containing local paths should escape.
#[derive(Debug)]
pub(crate) enum StoreError {
    Usage(&'static str),
    Failure(&'static str),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(message) | Self::Failure(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(_: io::Error) -> Self {
        Self::Failure("AEBA 存储目录或文件不可用")
    }
}

impl From<rusqlite::Error> for StoreError {
    fn from(_: rusqlite::Error) -> Self {
        Self::Failure("AEBA 数据库操作失败")
    }
}

type Result<T> = std::result::Result<T, StoreError>;

pub(crate) const FILE: &str = "aeba.sqlite3";
const SCHEMA: &str = "
    CREATE TABLE settings(
        id INTEGER PRIMARY KEY CHECK(id=1),
        enabled INTEGER NOT NULL DEFAULT 0 CHECK(enabled IN (0,1)),
        auto_learn INTEGER NOT NULL DEFAULT 0 CHECK(auto_learn IN (0,1))
    ) STRICT;
    INSERT INTO settings(id) VALUES(1);
    CREATE TABLE evidence(
        id INTEGER PRIMARY KEY,
        session TEXT NOT NULL, request_id TEXT NOT NULL,
        subject TEXT NOT NULL, workspace TEXT NOT NULL, operation TEXT NOT NULL, path TEXT NOT NULL,
        approved INTEGER NOT NULL CHECK(approved IN (0,1)),
        pending INTEGER NOT NULL CHECK(pending IN (0,1) AND pending<=approved),
        recorded_at INTEGER NOT NULL DEFAULT(unixepoch()),
        UNIQUE(session,request_id)
    ) STRICT;
    CREATE INDEX waiting ON evidence(subject,workspace,operation,path) WHERE pending=1;
    CREATE TABLE rules(
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        subject TEXT NOT NULL, workspace TEXT NOT NULL, operation TEXT NOT NULL, path TEXT NOT NULL,
        state TEXT NOT NULL DEFAULT 'candidate' CHECK(state IN ('candidate','active','revoked')),
        approvals INTEGER NOT NULL CHECK(approvals>0),
        hits INTEGER NOT NULL DEFAULT 0 CHECK(hits>=0),
        created_at INTEGER NOT NULL DEFAULT(unixepoch()),
        activated_at INTEGER,
        revoked_at INTEGER
    ) STRICT;
    CREATE UNIQUE INDEX current_rule ON rules(subject,workspace,operation,path) WHERE state!='revoked';
    PRAGMA user_version=1;
";

const HELP: &str = "用法：codeagent-aeba --data-dir <数据目录> <命令>
status 查看开关，on 开启，off 暂停记录和匹配并保留规则
learner local|llm 选择本地计数或由 Core 小模型离线学习
learn 手动学习，auto-learn on|off 控制自动生成候选
learn-interval N 设置模型学习批量触发阈值，learn-status 查看队列和用量
review 查看候选，list 查看候选和已激活规则，stats 查看统计
activate ID 激活一条候选，revoke ID 撤销一条候选或规则
只有显式激活的规则才能命中。";

impl Store {
    /// `dir` is the dedicated AEBA subdirectory under the trusted host data directory.
    pub fn open(dir: &Path) -> Result<Self> {
        Self::connect(dir, true)
    }

    /// The read path never creates or migrates a database. SQLite only needs a
    /// write lock for a real hit or evidence write, not for an off/peek check.
    pub fn existing(dir: &Path) -> Result<Self> {
        Self::connect(dir, false)
    }

    fn connect(dir: &Path, initialize: bool) -> Result<Self> {
        let file = dir.join(FILE);
        prepare_private_storage(dir, &file, initialize)?;
        let mut db = Connection::open_with_flags(
            file,
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )?;
        db.busy_timeout(Duration::from_secs(2))?;
        db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA synchronous=FULL;")?;
        // Polling learn-status must not compete with evidence writers for
        // BEGIN IMMEDIATE. Only initialization or a migration needs it.
        let version = db.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))?;
        match version {
            3 => return Ok(Self { db }),
            1 | 2 if !initialize => return Ok(Self { db }),
            0..=2 if initialize => {}
            _ => return Err(StoreError::Failure("不支持此 AEBA 数据库版本")),
        }
        // Another process may have completed the upgrade while we waited.
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        match tx.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))? {
            0 => tx.execute_batch(SCHEMA)?,
            1..=3 => {}
            _ => return Err(StoreError::Failure("不支持此 AEBA 数据库版本")),
        }
        settings::upgrade(&tx)?;
        tx.commit()?;
        Ok(Self { db })
    }

    pub fn enabled(&mut self) -> Result<bool> {
        Ok(switches(&self.db)?.0)
    }

    // SQLite cannot infer the current_rule partial-index predicate from
    // state='active'. State both conditions to avoid scanning revoked history.
    const PEEK: &str = "SELECT id FROM rules
         WHERE state!='revoked' AND state='active' AND (SELECT enabled FROM settings WHERE id=1)=1
         AND (subject,workspace,operation,path)=(?1,?2,?3,?4)";
    const LOOKUP: &str = "UPDATE rules SET hits=hits+1
         WHERE state!='revoked' AND state='active' AND (SELECT enabled FROM settings WHERE id=1)=1
         AND (subject,workspace,operation,path)=(?1,?2,?3,?4) RETURNING id";

    fn match_active(&self, sql: &str, key: &Key) -> Result<Option<i64>> {
        Ok(self
            .db
            .query_row(
                sql,
                params![key.subject, key.workspace, key.operation, key.path],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// Revalidate without counting another initial match.
    pub fn peek(&self, key: &Key) -> Result<Option<i64>> {
        self.match_active(Self::PEEK, key)
    }

    /// The switch check, match and hit counter are a single SQLite statement.
    pub fn lookup(&mut self, key: &Key) -> Result<Option<i64>> {
        self.match_active(Self::LOOKUP, key)
    }

    pub fn epoch(&self, key: &Key) -> Result<i64> {
        revocation_epoch(&self.db, key)
    }

    pub fn record_reply(&mut self, evidence: &Evidence) -> Result<()> {
        let key = &evidence.key;
        let session = &evidence.session;
        let request_id = &evidence.id;
        let approved = evidence.approved;
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (enabled, auto_learn) = switches(&tx)?;
        // Off stops new preflights. Rejections from already verified calls
        // must still disarm the target, even if the CLI switched off meanwhile.
        if approved && !enabled {
            return Ok(());
        }
        if session.is_empty() || request_id.is_empty() {
            return Err(StoreError::Failure("缺少审批标识"));
        }
        // Another process can revoke while a reply waits in the worker queue.
        // Compare under the same write lock as insertion. Never drop a rejection.
        if approved && evidence.epoch != revocation_epoch(&tx, key)? {
            return Ok(());
        }
        settings::upgrade(&tx)?;
        // Evidence for an existing candidate or active grant is already covered.
        // Never leave it queued to recreate the rule after a manual revocation.
        let added = tx.execute(
            "INSERT INTO evidence(session,request_id,subject,workspace,operation,path,approved,pending)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?7 AND NOT EXISTS (
                SELECT 1 FROM rules WHERE state!='revoked'
                AND (subject,workspace,operation,path)=(?3,?4,?5,?6)))
             ON CONFLICT(session,request_id) DO UPDATE SET approved=0,pending=0,query=NULL,support=0
             WHERE evidence.approved=1 AND excluded.approved=0
             AND (evidence.subject,evidence.workspace,evidence.operation,evidence.path)=(?3,?4,?5,?6)",
            params![session, request_id, key.subject, key.workspace, key.operation, key.path, approved],
        )?;
        if added == 0 {
            return Ok(());
        }
        let scope = params![key.subject, key.workspace, key.operation, key.path];
        let mut original = None;
        if !approved {
            settings::forget(&tx, key)?;
            tx.execute(
                "UPDATE rules SET state='revoked',revoked_at=unixepoch() WHERE state!='revoked'
                 AND (subject,workspace,operation,path)=(?1,?2,?3,?4)",
                scope,
            )?;
        } else {
            let covered = tx.execute(
                "UPDATE rules SET approvals=approvals+1 WHERE state!='revoked'
                 AND (subject,workspace,operation,path)=(?1,?2,?3,?4)",
                scope,
            )?;
            if covered == 0 {
                if settings::uses_llm(&tx)? {
                    if let Some(query) = &evidence.query {
                        // Order a concurrent steer against this commit, even for
                        // replies already copied into the collector's FIFO.
                        original = query.text.lock().ok();
                        if let Some(text) = original.as_deref().and_then(Option::as_deref) {
                            tx.execute(
                            "UPDATE evidence SET query=?3 WHERE session=?1 AND request_id=?2 AND pending=1
                             AND (SELECT generation FROM learner WHERE id=1)=?4",
                            params![session,request_id,text,query.generation],
                        )?;
                        }
                    }
                } else if auto_learn {
                    learn(&tx, Some(key))?;
                }
            }
        }
        tx.commit()?;
        drop(original);
        Ok(())
    }

    pub fn command(&mut self, args: &str) -> Result<String> {
        let words: Vec<_> = args.split_whitespace().collect();
        match words.as_slice() {
            ["learner", "local" | "llm"] => self.set_learner(words[1] == "llm"),
            ["learn-interval", n] => self.set_interval(n),
            ["learn-status"] => self.learn_status(),
            [] | ["status"] => {
                let (enabled, auto) = switches(&self.db)?;
                Ok(format!(
                    "AEBA {}，auto-learn {}，learner {}。使用 help 查看命令。",
                    on_off(enabled),
                    on_off(auto),
                    if settings::uses_llm(&self.db)? {
                        "llm"
                    } else {
                        "local"
                    }
                ))
            }
            ["on" | "off"] => {
                let enabled = words[0] == "on";
                self.set_switch(false, enabled)?;
                Ok(format!("AEBA {}", on_off(enabled)))
            }
            ["auto-learn", "on" | "off"] => {
                let auto = words[1] == "on";
                self.set_switch(true, auto)?;
                Ok(format!("auto-learn {}，候选仍需手动激活。", on_off(auto)))
            }
            ["learn"] => {
                let tx = self
                    .db
                    .transaction_with_behavior(TransactionBehavior::Immediate)?;
                if !switches(&tx)?.0 {
                    return Err(StoreError::Failure("AEBA 已关闭，请先执行 on。"));
                }
                if settings::uses_llm(&tx)? {
                    let message = settings::schedule(&tx)?;
                    tx.commit()?;
                    return Ok(message);
                }
                let count = learn(&tx, None)?;
                tx.commit()?;
                Ok(format!("新增 {count} 条候选。使用 review 查看。"))
            }
            ["review" | "list"] => self.list(words[0] == "review"),
            ["stats"] => self.stats(),
            ["activate" | "revoke", id] => {
                let Ok(id @ 1..) = id.parse::<i64>() else {
                    return Err(StoreError::Usage("请输入正整数规则 ID。"));
                };
                if words[0] == "activate" {
                    let changed = self.db.execute(
                        "UPDATE rules SET state='active',activated_at=unixepoch()
                         WHERE id=?1 AND state='candidate' AND (SELECT enabled FROM settings WHERE id=1)=1",
                        [id],
                    )?;
                    if changed == 1 {
                        Ok(format!("已激活规则 {id}。"))
                    } else {
                        Err(StoreError::Failure(
                            "未激活。请确认 AEBA 已开启且 ID 为待审核候选。",
                        ))
                    }
                } else {
                    self.revoke(id)
                }
            }
            ["help" | "-h" | "--help"] => Ok(HELP.into()),
            _ => Err(StoreError::Usage(HELP)),
        }
    }

    fn revoke(&mut self, id: i64) -> Result<String> {
        // Retrying a completed revocation must not advance the revocation boundary.
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let changed = tx.execute(
            "UPDATE rules SET state='revoked',revoked_at=unixepoch()
             WHERE id=?1 AND state!='revoked'",
            [id],
        )?;
        if changed == 0 {
            let revoked: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM rules WHERE id=?1 AND state='revoked')",
                [id],
                |row| row.get(0),
            )?;
            if !revoked {
                return Err(StoreError::Failure("规则不存在。"));
            }
        } else {
            let key = tx.query_row(
                "SELECT subject,workspace,operation,path FROM rules WHERE id=?1",
                [id],
                settings::read_key,
            )?;
            settings::forget(&tx, &key)?;
        }
        tx.commit()?;
        Ok(format!("已撤销规则 {id}。"))
    }

    fn list(&self, candidates_only: bool) -> Result<String> {
        let mut statement = self.db.prepare(
            "SELECT id,state,subject,workspace,operation,path,hits,approvals,source FROM rules
             WHERE state='candidate' OR (?1=0 AND state='active') ORDER BY id",
        )?;
        // Quote untrusted strings so file names cannot inject extra lines or terminal escapes.
        let lines = statement.query_map([candidates_only], |row| {
            let id: i64 = row.get(0)?;
            let state: String = row.get(1)?;
            let subject: String = row.get(2)?;
            let workspace: String = row.get(3)?;
            let operation: String = row.get(4)?;
            let path: String = row.get(5)?;
            let hits: i64 = row.get(6)?;
            let approvals: i64 = row.get(7)?;
            let source: String = row.get(8)?;
            Ok(format!("{id} {state} subject={subject:?} workspace={workspace:?} operation={operation:?} path={path:?} approvals={approvals} hits={hits} source={source}"))
        })?.collect::<rusqlite::Result<Vec<_>>>()?;
        if lines.is_empty() {
            Ok(if candidates_only {
                "暂无待审核候选。"
            } else {
                "暂无候选或已激活规则。"
            }
            .into())
        } else {
            Ok(lines.join("\n"))
        }
    }

    fn stats(&self) -> Result<String> {
        Ok(self.db.query_row(
            "SELECT (SELECT count(*) FROM evidence WHERE approved=1),
                    (SELECT count(*) FROM evidence WHERE approved=0),
                    (SELECT count(*) FROM evidence WHERE pending=1),
                    count(*) FILTER (WHERE state='candidate'), count(*) FILTER (WHERE state='active'),
                    count(*) FILTER (WHERE state='revoked'), coalesce(sum(hits),0) FROM rules",
            [],
            |row| {
                let value = |i| row.get::<usize, i64>(i);
                Ok(format!("批准 {}，拒绝 {}，待学习 {}，候选 {}，已激活 {}，已撤销 {}，累计命中 {}。",
                    value(0)?, value(1)?, value(2)?, value(3)?, value(4)?, value(5)?, value(6)?))
            },
        )?)
    }
}

// Preflight does not migrate an old database. The migration seeds the new
// counters from exactly the value v1/v2 preflights would have observed.
fn revocation_epoch(db: &Connection, key: &Key) -> Result<i64> {
    let sql = if db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? < 3 {
        "SELECT max(id) FROM rules WHERE state='revoked'
         AND (subject,workspace,operation,path)=(?1,?2,?3,?4)"
    } else {
        "SELECT epoch FROM approval_epochs WHERE (subject,workspace,operation,path)=(?1,?2,?3,?4)"
    };
    Ok(db
        .query_row(
            sql,
            params![key.subject, key.workspace, key.operation, key.path],
            |row| row.get::<_, Option<i64>>(0),
        )
        .optional()?
        .flatten()
        .unwrap_or_default())
}

fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

fn switches(db: &Connection) -> Result<(bool, bool)> {
    Ok(db.query_row(
        "SELECT enabled,auto_learn FROM settings WHERE id=1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?)
}

/// An automatic pass only folds evidence for the newly approved key.
fn learn(tx: &rusqlite::Transaction<'_>, key: Option<&Key>) -> Result<usize> {
    let filter = params![
        key.map(|k| &k.subject),
        key.map(|k| &k.workspace),
        key.map(|k| &k.operation),
        key.map(|k| &k.path),
    ];
    let count = tx.execute(
        "INSERT INTO rules(subject,workspace,operation,path,approvals)
         SELECT subject,workspace,operation,path,count(*) FROM evidence WHERE pending=1
         AND (?1 IS NULL OR (subject,workspace,operation,path)=(?1,?2,?3,?4))
         GROUP BY subject,workspace,operation,path ORDER BY min(id)
         ON CONFLICT(subject,workspace,operation,path) WHERE state!='revoked'
         DO UPDATE SET approvals=rules.approvals+excluded.approvals",
        filter,
    )?;
    tx.execute(
        "UPDATE evidence SET pending=0,query=NULL WHERE pending=1
         AND (?1 IS NULL OR (subject,workspace,operation,path)=(?1,?2,?3,?4))",
        filter,
    )?;
    Ok(count)
}

fn prepare_private_storage(dir: &Path, file: &Path, initialize: bool) -> Result<()> {
    let mut builder = fs::DirBuilder::new();
    let mut options = fs::OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        builder.mode(0o700);
        options.mode(0o600);
    }
    if initialize {
        builder.recursive(true).create(dir)?;
    }
    let directory = fs::symlink_metadata(dir)?;
    let unsafe_store = StoreError::Failure("AEBA 存储位置或权限不安全");
    if !directory.is_dir() {
        return Err(unsafe_store);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if directory.mode() & 0o077 != 0 {
            return Err(unsafe_store);
        }
    }
    if initialize
        && let Err(error) = options.write(true).create_new(true).open(file)
        && error.kind() != io::ErrorKind::AlreadyExists
    {
        return Err(error.into());
    }
    let metadata = fs::symlink_metadata(file)?;
    if !metadata.is_file() {
        return Err(unsafe_store);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.nlink() != 1 || metadata.mode() & 0o077 != 0 {
            return Err(unsafe_store);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../tests/unit/store.rs"]
mod tests;
