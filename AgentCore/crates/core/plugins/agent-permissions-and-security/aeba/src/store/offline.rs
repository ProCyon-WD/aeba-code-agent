//! Durable work queue shared by Core processes. Each claim has a unique
//! ticket. No transaction, file lock or connection survives a model await.
use super::{Connection, Key, Result, Store, TransactionBehavior, params, settings};
use crate::learning::{self, Sample};
use core_contracts::ModelUsage;
use rusqlite::Transaction;
use std::{collections::BTreeMap, path::Path};

struct Entry {
    id: i64,
    key: Key,
}

pub(crate) struct Batch {
    ticket: i64,
    rows: Vec<Entry>,
    pub(crate) samples: Vec<Sample>,
}

type Verdicts = BTreeMap<i64, &'static str>;

// A manual request or an automatic trigger freezes an upper bound. Drain
// previous work first, even if fewer than threshold rows remain in it.
fn due(db: &Connection) -> Result<Option<i64>> {
    Ok(db.query_row(
        "SELECT CASE
          WHEN enabled=0 OR llm=0 OR lease_until>unixepoch() OR failures>=3 OR retry_at>unixepoch() THEN NULL
          WHEN EXISTS(SELECT 1 FROM evidence WHERE pending=1 AND batch_cap>0 AND id<=requested) THEN requested
          WHEN auto_learn=1 AND (
             (SELECT recorded_at FROM evidence WHERE pending=1 AND batch_cap>0 ORDER BY id LIMIT 1)<=unixepoch()-60
             OR (SELECT count(*) FROM (SELECT 1 FROM evidence WHERE pending=1 AND batch_cap>0 LIMIT 1000))>=threshold)
          THEN (SELECT max(id) FROM evidence WHERE pending=1 AND batch_cap>0)
         END FROM settings JOIN learner USING(id) WHERE id=1", [], |r| r.get(0))?)
}

fn support(db: &Connection, key: &Key) -> Result<u32> {
    Ok(db.query_row(
        "SELECT count(*) FROM evidence WHERE support=1 AND (subject,workspace,operation,path)=(?1,?2,?3,?4)",
        params![key.subject,key.workspace,key.operation,key.path], |r| r.get(0))?)
}

// Size the longest compact JSON verdict for each call, including escaping.
// Use one UTF-8 byte per token as a conservative packing heuristic. A single
// long quote can still fit a provider's tokenizer, so try it in isolation.
const PACK_BYTES: usize = if learning::MAX_TEXT_BYTES < learning::MAX_OUTPUT_TOKENS as usize {
    learning::MAX_TEXT_BYTES
} else {
    learning::MAX_OUTPUT_TOKENS as usize
};

fn echo_bytes(sample: &Sample) -> usize {
    let duration = if sample.query.is_some() {
        "ongoing"
    } else {
        "inferred"
    };
    serde_json::json!({"id":sample.id,"duration":duration,"quote":sample.query})
        .to_string()
        .len()
}

fn read_samples(tx: &Transaction<'_>, through: i64) -> Result<(Vec<Entry>, Vec<Sample>)> {
    let mut stmt = tx.prepare(
        "SELECT subject,workspace,operation,path,id,query,batch_cap FROM evidence
         WHERE pending=1 AND batch_cap>0 AND id<=?1 AND (subject,workspace)=(
             SELECT subject,workspace FROM evidence WHERE pending=1 AND batch_cap>0 ORDER BY id LIMIT 1)
         ORDER BY id LIMIT 8",
    )?;
    let items = stmt
        .query_map([through], |r| {
            let key = settings::read_key(r)?;
            Ok((
                Entry { id: r.get(4)?, key },
                r.get::<_, Option<String>>(5)?,
                r.get::<_, usize>(6)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut rows = Vec::new();
    let mut samples = Vec::new();
    let mut bytes = 2; // []
    let mut cap = 8;
    for (entry, query, limit) in items {
        cap = cap.min(limit);
        if rows.len() >= cap {
            break;
        }
        let key = &entry.key;
        let relative = Path::new(&key.path)
            .strip_prefix(&key.workspace)
            .ok()
            .and_then(Path::to_str)
            .unwrap_or_default();
        let sample = Sample {
            id: samples.len() as i64 + 1,
            path: relative.replace(std::path::MAIN_SEPARATOR, "/"),
            operation: key.operation.clone(),
            query,
            approvals: 1,
        };
        if !learning::valid_sample(&sample) {
            // A malformed legacy row must neither leave the machine nor
            // permanently block subsequent work.
            tx.execute(
                "UPDATE evidence SET pending=0,query=NULL WHERE id=?1",
                [entry.id],
            )?;
            tx.execute("UPDATE learner SET skipped=skipped+1 WHERE id=1", [])?;
            continue;
        }
        bytes += usize::from(!rows.is_empty()) + echo_bytes(&sample);
        if !rows.is_empty() && bytes > PACK_BYTES {
            break;
        }
        rows.push(entry);
        samples.push(sample);
    }
    for (entry, sample) in rows.iter().zip(&mut samples) {
        sample.approvals = support(tx, &entry.key)?
            .saturating_add(rows.iter().filter(|other| other.key == entry.key).count() as u32);
    }
    Ok((rows, samples))
}

impl Store {
    pub(crate) fn claim(&mut self) -> Result<Option<Batch>> {
        // Idle/disabled workers need no write lock, including on v1 stores.
        match self
            .db
            .query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?
        {
            3 if due(&self.db)?.is_some() => {}
            2 if self.db.query_row(
                "SELECT enabled AND llm AND EXISTS(SELECT 1 FROM evidence WHERE pending=1)
                 FROM settings JOIN learner USING(id) WHERE id=1",
                [],
                |r| r.get::<_, bool>(0),
            )? => {}
            _ => return Ok(None),
        }
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        settings::upgrade(&tx)?;
        let Some(through) = due(&tx)? else {
            tx.commit()?;
            return Ok(None);
        };
        let (rows, samples) = read_samples(&tx, through)?;
        let ticket = tx.query_row(
            "UPDATE learner SET requested=?1, ticket=ticket+1,
             lease_until=CASE WHEN ?2 THEN unixepoch()+90 ELSE 0 END
             WHERE id=1 RETURNING ticket",
            params![through, !rows.is_empty()],
            |r| r.get(0),
        )?;
        tx.commit()?;
        Ok((!rows.is_empty()).then_some(Batch {
            ticket,
            rows,
            samples,
        }))
    }

    // Check one consistent snapshot after model preparation. Cancellation
    // advances the ticket even if the same settings are immediately restored.
    // A manual request does not require auto_learn to be enabled.
    pub(crate) fn may_dispatch(&self, batch: &Batch) -> Result<bool> {
        let tx = self.db.unchecked_transaction()?;
        if !tx.query_row(
            "SELECT enabled AND llm AND ticket=?1 AND lease_until>unixepoch()
             FROM settings JOIN learner USING(id) WHERE id=1",
            [batch.ticket],
            |r| r.get::<_, bool>(0),
        )? {
            return Ok(false);
        }
        let mut valid = tx.prepare(
            "SELECT EXISTS(SELECT 1 FROM evidence WHERE id=?1 AND approved=1 AND pending=1 AND batch_cap>0
             AND (subject,workspace,operation,path)=(?2,?3,?4,?5) AND query IS ?6)")?;
        for (entry, sample) in batch.rows.iter().zip(&batch.samples) {
            let key = &entry.key;
            if !valid.query_row(
                params![
                    entry.id,
                    key.subject,
                    key.workspace,
                    key.operation,
                    key.path,
                    sample.query
                ],
                |r| r.get::<_, bool>(0),
            )? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(crate) fn release(&mut self, batch: &Batch) -> Result<()> {
        self.db.execute(
            "UPDATE learner SET lease_until=0 WHERE id=1 AND ticket=?1 AND lease_until>0",
            [batch.ticket],
        )?;
        Ok(())
    }

    pub(crate) fn finish(
        &mut self,
        batch: &Batch,
        outcome: std::result::Result<Verdicts, &'static str>,
        usage: Option<ModelUsage>,
    ) -> Result<()> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        // Even a late or rejected output can have incurred provider charges.
        let u = usage.unwrap_or_default();
        let tokens = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
        // The runtime may also fill missing usage with zeroes. Keep a
        // separate count so experiments can identify incomplete totals.
        tx.execute(
            "UPDATE learner SET calls=calls+1,
             input_tokens=min(9223372036854775807,input_tokens+?1),
             output_tokens=min(9223372036854775807,output_tokens+?2),
             cached_input_tokens=min(9223372036854775807,cached_input_tokens+?3),
             cost_micros=min(9223372036854775807,cost_micros+?4),
             unreported=unreported+?5 WHERE id=1",
            params![
                tokens(u.input_tokens),
                tokens(u.output_tokens),
                tokens(u.cached_input_tokens),
                tokens(u.cost_micros),
                u.input_tokens == 0 && u.output_tokens == 0
            ],
        )?;
        let current = tx.execute(
            "UPDATE learner SET lease_until=0 WHERE id=1 AND ticket=?1 AND lease_until>0 AND llm=1
            AND (SELECT enabled FROM settings WHERE id=1)=1",
            [batch.ticket],
        )?;
        if current == 1 {
            match outcome {
                Err("model_length") => {
                    // Halve only the failed rows. Zero parks a singleton with
                    // its evidence intact until the user explicitly retries.
                    let cap = batch.rows.len() / 2;
                    for row in &batch.rows {
                        tx.execute(
                            "UPDATE evidence SET batch_cap=min(batch_cap,?1) WHERE id=?2 AND pending=1",
                            params![cap,row.id],
                        )?;
                    }
                    tx.execute("UPDATE learner SET last_error='model_length',failures=0,retry_at=0 WHERE id=1",[])?;
                }
                Err(code) => {
                    tx.execute("UPDATE learner SET last_error=?1,failures=failures+1,
                        retry_at=CASE failures WHEN 0 THEN unixepoch()+30 WHEN 1 THEN unixepoch()+120 ELSE 0 END
                        WHERE id=1",[code])?;
                }
                Ok(verdicts) => {
                    apply(&tx, batch, &verdicts)?;
                    tx.execute(
                        "UPDATE learner SET failures=0,last_error='none',retry_at=0 WHERE id=1",
                        [],
                    )?;
                }
            }
        }
        tx.commit()?;
        Ok(())
    }
}

fn apply(tx: &Transaction<'_>, batch: &Batch, verdicts: &Verdicts) -> Result<()> {
    let mut targets: Vec<(&Key, bool, u32)> = Vec::new();
    for (entry, sample) in batch.rows.iter().zip(&batch.samples) {
        let key = &entry.key;
        let verdict = verdicts.get(&sample.id);
        // Rejection/revocation consumes pending evidence in the same transaction
        // as disarming the target. Never apply stale responses to a later epoch.
        let changed = tx.execute("UPDATE evidence SET pending=0,query=NULL,support=?1
            WHERE id=?2 AND pending=1 AND approved=1 AND (subject,workspace,operation,path)=(?3,?4,?5,?6)",
            params![verdict.is_some(),entry.id,key.subject,key.workspace,key.operation,key.path])?;
        if changed == 0 {
            continue;
        }
        let Some(kind) = verdict else {
            continue;
        };
        if let Some((_, explicit, n)) = targets.iter_mut().find(|(k, _, _)| *k == key) {
            *explicit |= *kind == "explicit";
            *n += 1;
        } else {
            targets.push((key, *kind == "explicit", 1));
        }
    }
    for (key, explicit, added) in targets {
        // Count only selected evidence, never omitted or rejected rows. Only
        // this local operation can construct a candidate, using the stored key.
        let approvals = support(tx, key)?;
        if !explicit && approvals < 2 {
            continue;
        }
        let source = if explicit { "explicit" } else { "inferred" };
        tx.execute(
            "INSERT INTO rules(subject,workspace,operation,path,approvals,source)
            VALUES(?1,?2,?3,?4,?5,?6)
            ON CONFLICT(subject,workspace,operation,path) WHERE state!='revoked'
            DO UPDATE SET approvals=rules.approvals+?7",
            params![
                key.subject,
                key.workspace,
                key.operation,
                key.path,
                approvals,
                source,
                added
            ],
        )?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../tests/unit/store/offline.rs"]
mod tests;
