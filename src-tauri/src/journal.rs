use crate::db::{sql, Database, Result};
use rusqlite::{params, Connection};
use serde::Serialize;

pub fn pending(
    db: &Connection,
    workspace: Option<i64>,
    session: Option<i64>,
    kind: &str,
    permission: &str,
) -> Result<String> {
    let id = uuid::Uuid::new_v4().to_string();
    db.execute("INSERT INTO operation_journal(id,workspace_id,session_id,operation,state,permission)
        VALUES(?1,coalesce(?2,(SELECT workspace_id FROM conversations WHERE id=?3)),?3,?4,'pending',?5)",
        params![id,workspace,session,kind,permission]).map_err(sql)?;
    Ok(id)
}

pub fn start(db: &Connection, id: &str) -> Result<()> {
    if db.execute("UPDATE operation_journal SET state='running',started_at=CURRENT_TIMESTAMP WHERE id=?1 AND state='pending'",[id]).map_err(sql)? != 1 {
        return Err("Operation is not pending.".into());
    }
    Ok(())
}

pub fn finish(
    db: &Connection,
    id: &str,
    state: &str,
    verified: bool,
    checkpoint: Option<i64>,
) -> Result<()> {
    if !matches!(
        state,
        "completed" | "failed" | "cancelled" | "requires_review"
    ) || verified && state != "completed"
    {
        return Err("Invalid operation transition.".into());
    }
    let error = (state == "failed").then_some("operation_failed");
    let result = (state == "completed").then_some(if verified {
        "effect_verified"
    } else {
        "returned_success"
    });
    if db.execute("UPDATE operation_journal SET state=?1,effect_verified=?2,checkpoint_id=?3,completed_at=CURRENT_TIMESTAMP,
        result_code=?4,error_code=?5 WHERE id=?6 AND state='running'",params![state,verified,checkpoint,result,error,id]).map_err(sql)?!=1 {
        return Err("Operation is not running.".into());
    }
    Ok(())
}

pub fn reconcile(db: &Connection) -> Result<()> {
    db.execute("UPDATE operation_journal SET state='interrupted',completed_at=CURRENT_TIMESTAMP,
        error_code='process_interrupted',checkpoint_id=coalesce(
            (SELECT max(c.id) FROM checkpoints c WHERE c.message_id=operation_journal.message_id AND c.label='Interrupted generation'),checkpoint_id)
        WHERE state IN('pending','running')",[]).map_err(sql)?;
    Ok(())
}

pub fn run<T>(
    db: &Database,
    workspace: Option<i64>,
    session: Option<i64>,
    kind: &str,
    permission: &str,
    f: impl FnOnce() -> Result<T>,
) -> Result<T> {
    let id = {
        let connection = db.lock()?;
        let id = pending(&connection, workspace, session, kind, permission)?;
        start(&connection, &id)?;
        id
    };
    let result = f();
    let connection = db.lock()?;
    finish(
        &connection,
        &id,
        if result.is_ok() {
            "completed"
        } else {
            "failed"
        },
        false,
        None,
    )?;
    result
}

#[derive(Serialize)]
pub struct Entry {
    id: String,
    workspace_id: Option<i64>,
    session_id: Option<i64>,
    operation: String,
    state: String,
    created_at: String,
    started_at: Option<String>,
    completed_at: Option<String>,
    checkpoint_id: Option<i64>,
    effect_verified: bool,
    permission: String,
    result_code: Option<String>,
    error_code: Option<String>,
}

pub fn list(db: &Connection) -> Result<Vec<Entry>> {
    let mut query=db.prepare("SELECT id,workspace_id,session_id,operation,state,created_at,started_at,completed_at,
        checkpoint_id,effect_verified,permission,result_code,error_code FROM operation_journal ORDER BY rowid DESC LIMIT 100").map_err(sql)?;
    let rows = query
        .query_map([], |r| {
            Ok(Entry {
                id: r.get(0)?,
                workspace_id: r.get(1)?,
                session_id: r.get(2)?,
                operation: r.get(3)?,
                state: r.get(4)?,
                created_at: r.get(5)?,
                started_at: r.get(6)?,
                completed_at: r.get(7)?,
                checkpoint_id: r.get(8)?,
                effect_verified: r.get(9)?,
                permission: r.get(10)?,
                result_code: r.get(11)?,
                error_code: r.get(12)?,
            })
        })
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_preserves_completed_and_never_replays_interrupted_operations() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("journal.sqlite3");
        let db = Database::open(&path).unwrap();
        {
            let connection = db.lock().unwrap();
            let id = pending(&connection, None, None, "workspace.read", "allowed").unwrap();
            assert!(finish(&connection, &id, "completed", true, None).is_err());
            start(&connection, &id).unwrap();
            finish(&connection, &id, "completed", true, None).unwrap();
            let id = pending(&connection, None, None, "chat.generate", "not_applicable").unwrap();
            start(&connection, &id).unwrap();
            pending(&connection, None, None, "task.update", "not_applicable").unwrap();
        }
        drop(db);
        let db = Database::open(&path).unwrap();
        let entries = list(&db.lock().unwrap()).unwrap();
        assert_eq!(
            entries.iter().filter(|e| e.state == "interrupted").count(),
            2
        );
        assert_eq!(
            entries
                .iter()
                .filter(|e| e.state == "completed" && e.effect_verified)
                .count(),
            1
        );
        assert!(entries.iter().all(|e| e.completed_at.is_some()));
        assert!(entries
            .iter()
            .filter(|e| e.state == "interrupted")
            .all(|e| !e.effect_verified));
    }
}
