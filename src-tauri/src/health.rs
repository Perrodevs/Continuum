use crate::{
    db::{self, sql, Result},
    integrity::digest,
};
use rusqlite::Connection;
use serde::Serialize;

pub fn quick(db: &Connection) -> Result<()> {
    if db
        .query_row("PRAGMA quick_check(1)", [], |r| r.get::<_, String>(0))
        .map_err(sql)?
        != "ok"
    {
        return Err("SQLite quick check failed.".into());
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Report {
    pub check: String,
    pub checked_unix: u64,
    pub sqlite_ok: bool,
    pub fts_ok: Option<bool>,
    pub schema: usize,
    pub schema_ok: bool,
    pub foreign_key_errors: usize,
    pub memory_records: usize,
    pub invalid_memory: usize,
    pub cross_scope_links: usize,
    pub invalid_references: usize,
    pub historical_references: usize,
    pub invalid_checkpoints: usize,
    pub invalid_compactions: usize,
    pub unfinished_operations: usize,
    pub interrupted_operations: usize,
    pub counted_requests: usize,
    pub average_absolute_delta: Option<f64>,
}

pub fn inspect(db: &Connection, full: bool) -> Result<Report> {
    let schema = db::schema_version(db)?;
    let count = |query: &str| {
        db.query_row(query, [], |row| row.get::<_, usize>(0))
            .map_err(sql)
    };
    let sqlite_ok = if full {
        db.query_row("PRAGMA integrity_check(1)", [], |r| r.get::<_, String>(0))
            .map_err(sql)?
            == "ok"
    } else {
        quick(db).is_ok()
    };
    let schema_ok = schema == db::SCHEMA && db::verify_schema(db, schema).is_ok();
    if !sqlite_ok || !schema_ok {
        return Err(if !sqlite_ok {
            "SQLite integrity check failed."
        } else {
            "Continuum schema verification failed."
        }
        .into());
    }
    let mut invalid_memory=count("SELECT count(*) FROM memory WHERE length(trim(body))=0 OR length(CAST(body AS BLOB))>12000 OR category NOT IN
        ('note','objective','requirement','decision','stack','file','feature','bug','task','milestone','preference','instruction','convention','identity')
        OR normalized_digest IS NULL OR length(normalized_digest)<>64")?;
    if full {
        let mut query = db
            .prepare("SELECT body,normalized_digest FROM memory WHERE length(normalized_digest)=64")
            .map_err(sql)?;
        let mut rows = query.query([]).map_err(sql)?;
        while let Some(row) = rows.next().map_err(sql)? {
            let body: String = row.get(0).map_err(sql)?;
            let hash: String = row.get(1).map_err(sql)?;
            invalid_memory += usize::from(crate::memory::normalized_digest(&body) != hash);
        }
    }
    let mut invalid_checkpoints = 0;
    let mut query = db
        .prepare(
            "SELECT conversation_id,snapshot,checksum FROM checkpoints WHERE checksum IS NOT NULL",
        )
        .map_err(sql)?;
    let mut rows = query.query([]).map_err(sql)?;
    while let Some(row) = rows.next().map_err(sql)? {
        let session: Option<i64> = row.get(0).map_err(sql)?;
        let snapshot: Option<String> = row.get(1).map_err(sql)?;
        let hash: Option<String> = row.get(2).map_err(sql)?;
        // A deleted session makes the original snapshot historical rather than restoreable.
        let consistent = if session.is_none() {
            snapshot
                .as_deref()
                .zip(hash.as_deref())
                .is_some_and(|(raw, hash)| digest(raw) == hash)
        } else {
            crate::continuity::verified(snapshot.as_deref(), hash.as_deref(), session).is_some()
        };
        invalid_checkpoints += usize::from(!consistent);
    }
    let mut invalid_compactions = 0;
    if full {
        let mut query = db
            .prepare("SELECT conversation_id,summary,checksum FROM compactions")
            .map_err(sql)?;
        let mut rows = query.query([]).map_err(sql)?;
        while let Some(row) = rows.next().map_err(sql)? {
            let session = row.get(0).map_err(sql)?;
            let summary: String = row.get(1).map_err(sql)?;
            let hash: String = row.get(2).map_err(sql)?;
            invalid_compactions +=
                usize::from(crate::compaction::validate(db, session, &summary, &hash)?.is_none());
        }
    }
    let (invalid_references, historical_references) = references(db)?;
    let index_ok = !full
        || db
            .execute(
                "INSERT INTO memory_search(memory_search, rank) VALUES('integrity-check',1)",
                [],
            )
            .is_ok();
    let (counted_requests,average_absolute_delta)=db.query_row("SELECT count(*),avg(abs(input_tokens-(usage->>'estimated')))
        FROM context_runs WHERE input_tokens IS NOT NULL AND json_valid(usage) AND json_type(usage,'$.estimated')='integer'",[],
        |r|Ok((r.get(0)?,r.get(1)?))).map_err(sql)?;
    Ok(Report {
        check:if full{"full"}else{"quick"}.into(),checked_unix:crate::backups::now(),sqlite_ok,schema,schema_ok,
        foreign_key_errors:count("SELECT count(*) FROM pragma_foreign_key_check")?,
        memory_records:count("SELECT count(*) FROM memory")?,
        invalid_memory,fts_ok:full.then_some(index_ok),
        cross_scope_links:count("SELECT count(*) FROM memory_relations r JOIN memory s ON s.id=r.memory_id
            JOIN memory t ON t.id=r.related_id WHERE s.workspace_id IS NOT t.workspace_id")?,
        invalid_references,historical_references,invalid_checkpoints,invalid_compactions,
        unfinished_operations:count("SELECT count(*) FROM operation_journal WHERE state IN('pending','running')")?,
        interrupted_operations:count("SELECT count(*) FROM operation_journal WHERE state IN('interrupted','requires_review')")?,
        counted_requests,average_absolute_delta,
    })
}

fn references(db: &Connection) -> Result<(usize, usize)> {
    let mut invalid = 0;
    let mut historical = 0;
    let mut query=db.prepare("SELECT r.memory_refs,c.workspace_id FROM context_runs r JOIN messages m ON m.id=r.message_id
        JOIN conversations c ON c.id=m.conversation_id").map_err(sql)?;
    let mut recorded = query.query([]).map_err(sql)?;
    let mut lookup = db
        .prepare("SELECT workspace_id,body FROM memory WHERE id=?1")
        .map_err(sql)?;
    let mut retired = db
        .prepare("SELECT EXISTS(SELECT 1 FROM retired_memory_ids WHERE id=?1)")
        .map_err(sql)?;
    use rusqlite::OptionalExtension;
    while let Some(row) = recorded.next().map_err(sql)? {
        let raw: String = row.get(0).map_err(sql)?;
        let scope: Option<i64> = row.get(1).map_err(sql)?;
        let Ok(items) = serde_json::from_str::<Vec<serde_json::Value>>(&raw) else {
            invalid += 1;
            continue;
        };
        let mut found = std::collections::HashSet::new();
        for item in items {
            let Some(id) = item["id"].as_i64().filter(|id| *id > 0) else {
                invalid += 1;
                continue;
            };
            let Some(checksum) = item["checksum"]
                .as_str()
                .filter(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
            else {
                invalid += 1;
                continue;
            };
            if !found.insert(id) {
                invalid += 1;
                continue;
            }
            let pinned = item["pinned"].as_bool() == Some(true);
            let current = lookup
                .query_row([id], |r| {
                    Ok((r.get::<_, Option<i64>>(0)?, r.get::<_, String>(1)?))
                })
                .optional()
                .map_err(sql)?;
            match current {
                Some((workspace, body)) if workspace == scope || workspace.is_none() && pinned => {
                    // An edit keeps its previous contents in revisions; a differing body is historical.
                    if checksum != digest(body) {
                        let mut versions = db
                            .prepare_cached("SELECT body FROM memory_revisions WHERE memory_id=?1")
                            .map_err(sql)?;
                        let mut rows = versions.query([id]).map_err(sql)?;
                        let mut found = false;
                        while let Some(old) = rows.next().map_err(sql)? {
                            if digest(old.get::<_, String>(0).map_err(sql)?) == checksum {
                                found = true;
                                break;
                            }
                        }
                        if found {
                            historical += 1;
                        } else {
                            invalid += 1;
                        }
                    }
                }
                None if retired
                    .query_row([id], |r| r.get::<_, bool>(0))
                    .map_err(sql)? =>
                {
                    historical += 1
                }
                _ => invalid += 1,
            }
        }
    }
    Ok((invalid, historical))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;

    #[test]
    fn reports_invalid_references_without_rewriting_history() {
        let db = db::Database::open(std::path::Path::new(":memory:")).unwrap();
        let db = db.lock().unwrap();
        db.execute_batch("INSERT INTO workspaces(name,root) VALUES('one','/one'),('two','/two');
           INSERT INTO conversations(title,mode,workspace_id) VALUES('Acme','agent',1);
           INSERT INTO messages(conversation_id,role,content,status) VALUES(1,'assistant','ok','complete');").unwrap();
        crate::memory::upsert(
            &db,
            Some(2),
            None,
            "Distinct source",
            true,
            &Default::default(),
        )
        .unwrap();
        let refs = serde_json::json!([{"id":1,"checksum":digest("Distinct source"),"pinned":true}])
            .to_string();
        db.execute("INSERT INTO context_runs(message_id,usage,memory_refs,input_tokens) VALUES(1,'{\"estimated\":12}',?1,15)",params![refs]).unwrap();
        let report = inspect(&db, true).unwrap();
        assert_eq!(report.invalid_references, 1);
        assert_eq!(report.average_absolute_delta, Some(3.0));
        assert_eq!(
            db.query_row("SELECT memory_refs FROM context_runs", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            refs
        );
    }
}
