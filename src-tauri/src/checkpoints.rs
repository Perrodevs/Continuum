use crate::db::{sql, Database, Result};
use rusqlite::OptionalExtension;
use serde::Serialize;

#[derive(Serialize)]
pub struct Checkpoint {
    id: i64,
    conversation_id: Option<i64>,
    message_id: Option<i64>,
    label: String,
    created_at: String,
    snapshot: Option<String>,
    integrity: bool,
}

pub fn list(db: &Database) -> Result<Vec<Checkpoint>> {
    let connection = db.lock()?;
    let mut query = connection.prepare("SELECT id,conversation_id,message_id,label,created_at,snapshot,checksum FROM checkpoints ORDER BY id DESC LIMIT 200").map_err(sql)?;
    let rows = query
        .query_map([], |r| {
            let snapshot: Option<String> = r.get(5)?;
            let checksum: Option<String> = r.get(6)?;
            let conversation_id = r.get(1)?;
            let integrity = crate::continuity::verified(
                snapshot.as_deref(),
                checksum.as_deref(),
                conversation_id,
            )
            .is_some();
            Ok(Checkpoint {
                id: r.get(0)?,
                conversation_id,
                message_id: r.get(2)?,
                label: r.get(3)?,
                created_at: r.get(4)?,
                snapshot,
                integrity,
            })
        })
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

pub fn create(db: &Database, conversation: Option<i64>, label: &str) -> Result<()> {
    let label = label.trim();
    if label.is_empty() || label.chars().count() > 120 {
        return Err("Enter a checkpoint label up to 120 characters.".into());
    }
    let mut db = db.lock()?;
    let tx = db.transaction().map_err(sql)?;
    let message = tx
        .query_row(
            "SELECT MAX(id) FROM messages WHERE conversation_id=?1",
            [conversation],
            |r| r.get(0),
        )
        .map_err(sql)?;
    crate::continuity::checkpoint(&tx, conversation, message, label, "manual")?;
    tx.commit().map_err(sql)
}

pub fn delete(db: &Database, id: i64, confirmed: bool) -> Result<()> {
    if !confirmed {
        return Err("Confirm checkpoint deletion.".into());
    }
    if db
        .lock()?
        .execute("DELETE FROM checkpoints WHERE id=?1", [id])
        .map_err(sql)?
        != 1
    {
        return Err("Checkpoint not found.".into());
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Status {
    pub memory_count: i64,
    pub latest_checkpoint: Option<String>,
    pub include_pins: bool,
    pub retrieve_memory: bool,
}

pub fn status(db: &Database) -> Result<Status> {
    let connection = db.lock()?;
    let memory_count = connection
        .query_row("SELECT count(*) FROM memory", [], |r| r.get(0))
        .map_err(sql)?;
    let latest_checkpoint = connection
        .query_row(
            "SELECT label FROM checkpoints ORDER BY id DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?;
    let include_pins = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM settings WHERE key='include_pins' AND value='true')",
            [],
            |r| r.get(0),
        )
        .map_err(sql)?;
    Ok(Status {
        memory_count,
        latest_checkpoint,
        include_pins,
        retrieve_memory: crate::db::enabled(&connection, "retrieve_memory")?,
    })
}
