use crate::{
    db::{sql, Database, Result},
    integrity::digest,
    workspace,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub done: bool,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Snapshot {
    pub schema: u8,
    pub workspace: Option<i64>,
    pub session: Option<i64>,
    pub operation: String,
    pub tasks: Vec<Task>,
    pub memory_ids: Vec<i64>,
    pub workspace_state: Option<workspace::Fingerprint>,
}

pub fn tasks(db: &Connection, session: i64) -> Result<Vec<Task>> {
    let mut query = db
        .prepare(
            "SELECT id,title,done,updated_at FROM tasks WHERE conversation_id=?1 ORDER BY done,id",
        )
        .map_err(sql)?;
    let rows = query
        .query_map([session], |r| {
            Ok(Task {
                id: r.get(0)?,
                title: r.get(1)?,
                done: r.get(2)?,
                updated_at: r.get(3)?,
            })
        })
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

pub fn track(db: &Database, session: i64, paths: Vec<String>) -> Result<()> {
    let mut db = db.lock()?;
    let tx = db.transaction().map_err(sql)?;
    let scope = session_workspace(&tx, session)?.ok_or("This session has no workspace.")?;
    if paths.len() > 24 {
        return Err("Track up to 24 relative file paths.".into());
    }
    let observed = workspace::fingerprint(&tx, scope, &paths)?;
    if !observed.available {
        return Err("The workspace is unavailable or read access is disabled.".into());
    }
    if observed.files.iter().any(|file| file.sha256.is_none()) {
        return Err("Each tracked path must be a readable regular file up to 8 MiB.".into());
    }
    tx.execute(
        "DELETE FROM tracked_files WHERE conversation_id=?1",
        [session],
    )
    .map_err(sql)?;
    for path in paths {
        tx.execute(
            "INSERT OR IGNORE INTO tracked_files(conversation_id,path) VALUES(?1,?2)",
            params![session, path],
        )
        .map_err(sql)?;
    }
    checkpoint(
        &tx,
        Some(session),
        None,
        "Workspace baseline",
        "workspace_baseline",
    )?;
    tx.commit().map_err(sql)
}

pub fn tracked(db: &Connection, session: i64) -> Result<Vec<String>> {
    let mut query = db
        .prepare("SELECT path FROM tracked_files WHERE conversation_id=?1 ORDER BY path")
        .map_err(sql)?;
    let rows = query.query_map([session], |r| r.get(0)).map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

fn session_workspace(db: &Connection, session: i64) -> Result<Option<i64>> {
    db.query_row(
        "SELECT workspace_id FROM conversations WHERE id=?1",
        [session],
        |r| r.get(0),
    )
    .optional()
    .map_err(sql)?
    .ok_or("Conversation not found.".into())
}

pub fn set_task(
    db: &Database,
    session: i64,
    id: Option<i64>,
    title: &str,
    done: bool,
) -> Result<()> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 240 {
        return Err("Enter a task up to 240 characters.".into());
    }
    let mut db = db.lock()?;
    let tx = db.transaction().map_err(sql)?;
    let mode: String = tx
        .query_row(
            "SELECT mode FROM conversations WHERE id=?1",
            [session],
            |r| r.get(0),
        )
        .map_err(sql)?;
    if mode != "agent" {
        return Err("Tasks belong to Agent sessions.".into());
    }
    let label = if let Some(id) = id {
        if tx.execute("UPDATE tasks SET title=?1,done=?2,updated_at=CURRENT_TIMESTAMP WHERE conversation_id=?3 AND id=?4",
            params![title,done,session,id]).map_err(sql)?!=1 {return Err("Task not found.".into());}
        if done {
            "Task completed"
        } else {
            "Task updated"
        }
    } else {
        if tasks(&tx, session)?.len() >= 100 {
            return Err("This session has reached 100 tasks.".into());
        }
        tx.execute(
            "INSERT INTO tasks(conversation_id,title,done) VALUES(?1,?2,?3)",
            params![session, title, done],
        )
        .map_err(sql)?;
        "Task created"
    };
    checkpoint(&tx, Some(session), None, label, "task")?;
    tx.commit().map_err(sql)
}

pub fn checkpoint(
    db: &Connection,
    session: Option<i64>,
    message: Option<i64>,
    label: &str,
    operation: &str,
) -> Result<i64> {
    let mut snapshot = Snapshot {
        schema: 1,
        workspace: None,
        session,
        operation: operation.into(),
        tasks: Vec::new(),
        memory_ids: Vec::new(),
        workspace_state: None,
    };
    if let Some(session) = session {
        snapshot.workspace = session_workspace(db, session)?;
        snapshot.tasks = tasks(db, session)?;
        if let Some(scope) = snapshot.workspace {
            snapshot.workspace_state =
                Some(workspace::fingerprint(db, scope, &tracked(db, session)?)?);
        }
    }
    if let Some(message) = message {
        let refs: Option<String> = db
            .query_row(
                "SELECT memory_refs FROM context_runs WHERE message_id=?1",
                [message],
                |r| r.get(0),
            )
            .optional()
            .map_err(sql)?;
        if let Some(refs) = refs {
            snapshot.memory_ids = serde_json::from_str::<Vec<SnapshotMemory>>(&refs)
                .map_err(|_| "Invalid context memory references.")?
                .into_iter()
                .map(|m| m.id)
                .collect();
        }
    }
    insert_snapshot(db, message, label, &snapshot)
}

fn insert_snapshot(
    db: &Connection,
    message: Option<i64>,
    label: &str,
    snapshot: &Snapshot,
) -> Result<i64> {
    let encoded = serde_json::to_string(snapshot).map_err(|_| "Cannot encode checkpoint.")?;
    db.execute("INSERT INTO checkpoints(conversation_id,message_id,label,snapshot,checksum) VALUES(?1,?2,?3,?4,?5)",
        params![snapshot.session,message,label,encoded,digest(&encoded)]).map_err(sql)?;
    Ok(db.last_insert_rowid())
}

#[derive(Deserialize)]
struct SnapshotMemory {
    id: i64,
}

pub fn verified(
    encoded: Option<&str>,
    checksum: Option<&str>,
    session: Option<i64>,
) -> Option<Snapshot> {
    let (encoded, checksum) = (encoded?, checksum?);
    if digest(encoded) != checksum {
        return None;
    }
    let value = serde_json::from_str::<Snapshot>(encoded).ok()?;
    (value.schema == 1 && value.session == session).then_some(value)
}

#[derive(Serialize)]
pub struct Review {
    pub snapshot: Snapshot,
    pub current: Option<workspace::Fingerprint>,
    pub state: &'static str,
}

pub fn review(db: &Connection, id: i64) -> Result<Review> {
    let snapshot = db
        .query_row(
            "SELECT snapshot,checksum,conversation_id FROM checkpoints WHERE id=?1",
            [id],
            |r| {
                Ok(verified(
                    r.get::<_, Option<String>>(0)?.as_deref(),
                    r.get::<_, Option<String>>(1)?.as_deref(),
                    r.get(2)?,
                ))
            },
        )
        .optional()
        .map_err(sql)?
        .flatten()
        .ok_or("Checkpoint is missing, legacy, or failed integrity verification.")?;
    let current = match (snapshot.workspace, &snapshot.workspace_state) {
        (Some(scope), Some(before)) => Some(workspace::fingerprint(
            db,
            scope,
            &before
                .files
                .iter()
                .map(|f| f.path.clone())
                .collect::<Vec<_>>(),
        )?),
        _ => None,
    };
    let state = match (&current, &snapshot.workspace_state) {
        (Some(now), Some(before))
            if !now.available
                || !before.available
                || now.files.iter().any(|file| file.sha256.is_none())
                || before.files.iter().any(|file| file.sha256.is_none()) =>
        {
            "unverified"
        }
        (Some(now), Some(before)) if now != before => "changed",
        (Some(now), Some(_))
            if now.files.is_empty() && now.git_head.is_none() && now.git_index.is_none() =>
        {
            "unverified"
        }
        (None, _) if snapshot.workspace.is_some() => "unverified",
        (Some(_), Some(_)) => "matches",
        _ => "no_workspace",
    };
    Ok(Review {
        snapshot,
        current,
        state,
    })
}

pub fn restore(db: &Database, id: i64, confirmed: bool) -> Result<i64> {
    if !confirmed {
        return Err("Confirm restoring saved task states.".into());
    }
    let mut db = db.lock()?;
    let tx = db.transaction().map_err(sql)?;
    let review = review(&tx, id)?;
    let session = review
        .snapshot
        .session
        .ok_or("This checkpoint has no session.")?;
    if !matches!(review.state, "matches" | "no_workspace") {
        return Err(
            "Workspace state could not be matched. Open the session for review instead.".into(),
        );
    }
    checkpoint(
        &tx,
        Some(session),
        None,
        "Before task restoration",
        "before_restore",
    )?;
    tx.execute("DELETE FROM tasks WHERE conversation_id=?1", [session])
        .map_err(sql)?;
    for task in review.snapshot.tasks {
        tx.execute(
            "INSERT INTO tasks(id,conversation_id,title,done,updated_at) VALUES(?1,?2,?3,?4,?5)",
            params![task.id, session, task.title, task.done, task.updated_at],
        )
        .map_err(sql)?;
    }
    checkpoint(&tx, Some(session), None, "Tasks restored", "restored")?;
    tx.commit().map_err(sql)?;
    Ok(session)
}

#[derive(Serialize)]
pub struct Incident {
    message_id: i64,
    session: i64,
    checkpoint_id: Option<i64>,
}

pub fn incidents(db: &Database) -> Result<Vec<Incident>> {
    let db = db.lock()?;
    let mut query=db.prepare("SELECT m.id,m.conversation_id FROM messages m WHERE m.status='interrupted'
        AND NOT EXISTS(SELECT 1 FROM recovery_dismissed d WHERE d.message_id=m.id) ORDER BY m.id DESC LIMIT 20").map_err(sql)?;
    let rows = query
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
        .map_err(sql)?;
    rows.map(|row| {
        let (message_id, session) = row.map_err(sql)?;
        let checkpoint_id = verified_for_message(&db, message_id, session)?.map(|(id, _)| id);
        Ok(Incident {
            message_id,
            session,
            checkpoint_id,
        })
    })
    .collect()
}

fn verified_for_message(
    db: &Connection,
    message: i64,
    session: i64,
) -> Result<Option<(i64, Snapshot)>> {
    let mut query=db.prepare("SELECT id,snapshot,checksum FROM checkpoints WHERE message_id=?1 AND conversation_id=?2 AND checksum IS NOT NULL ORDER BY id DESC").map_err(sql)?;
    let mut rows = query.query(params![message, session]).map_err(sql)?;
    while let Some(row) = rows.next().map_err(sql)? {
        let encoded: Option<String> = row.get(1).map_err(sql)?;
        let checksum: Option<String> = row.get(2).map_err(sql)?;
        if let Some(snapshot) = verified(encoded.as_deref(), checksum.as_deref(), Some(session)) {
            return Ok(Some((row.get(0).map_err(sql)?, snapshot)));
        }
    }
    Ok(None)
}

pub fn dismiss(db: &Database, message: i64) -> Result<()> {
    db.lock()?.execute("INSERT OR IGNORE INTO recovery_dismissed(message_id) SELECT id FROM messages WHERE id=?1 AND status='interrupted'",[message]).map_err(sql)?;
    Ok(())
}

pub fn reconcile(db: &Connection) -> Result<()> {
    let mut query = db
        .prepare("SELECT id,conversation_id FROM messages WHERE status='streaming'")
        .map_err(sql)?;
    let abandoned = query
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
        .map_err(sql)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(sql)?;
    for (message, session) in abandoned {
        let baseline = verified_for_message(db, message, session)?.map(|(_, value)| value);
        let mut snapshot = if let Some(snapshot) = baseline {
            snapshot
        } else {
            Snapshot {
                schema: 1,
                workspace: session_workspace(db, session)?,
                session: Some(session),
                operation: String::new(),
                tasks: tasks(db, session)?,
                memory_ids: Vec::new(),
                workspace_state: None,
            }
        };
        snapshot.operation = "interrupted".into();
        insert_snapshot(db, Some(message), "Interrupted generation", &snapshot)?;
    }
    db.execute(
        "UPDATE messages SET status='interrupted' WHERE status='streaming'",
        [],
    )
    .map_err(sql)?;
    db.execute(
        "UPDATE audit SET outcome='interrupted' WHERE outcome='started'",
        [],
    )
    .map_err(sql)?;
    Ok(())
}

pub fn focused_session(db: &Connection) -> Result<Option<i64>> {
    db.query_row("SELECT id FROM conversations WHERE id=(SELECT CAST(value AS INTEGER) FROM settings WHERE key='active_session')",[],|r|r.get(0))
        .optional().map_err(sql)
}

pub fn shutdown(db: &Database) -> Result<()> {
    let mut db = db.lock()?;
    let tx = db.transaction().map_err(sql)?;
    if !crate::compaction::safe_boundary(&tx)? {
        return Ok(());
    }
    if let Some(session) = focused_session(&tx)? {
        let message = tx
            .query_row(
                "SELECT MAX(id) FROM messages WHERE conversation_id=?1",
                [session],
                |r| r.get(0),
            )
            .map_err(sql)?;
        checkpoint(&tx, Some(session), message, "Clean shutdown", "shutdown")?;
    }
    tx.commit().map_err(sql)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shutdown_does_not_claim_a_clean_checkpoint_during_guest_execution() {
        let db = Database::open(std::path::Path::new(":memory:")).unwrap();
        let session = crate::chat::create(&db, "chat", None).unwrap();
        let checkpoints = || -> i64 {
            db.lock()
                .unwrap()
                .query_row(
                    "SELECT count(*) FROM checkpoints WHERE label='Clean shutdown'",
                    [],
                    |row| row.get(0),
                )
                .unwrap()
        };
        {
            let cx = db.lock().unwrap();
            cx.execute(
                "INSERT OR REPLACE INTO settings(key,value) VALUES('active_session',?1)",
                [session.to_string()],
            )
            .unwrap();
            cx.execute("INSERT INTO runtime_commands(id,snapshot,binding,command_json,backend,fingerprint,paths_json,limits_json,state,expires_at)
                VALUES('guest','snapshot','binding','{}','fixture','hash','[]','{}','running',0)", []).unwrap();
        }
        shutdown(&db).unwrap();
        assert_eq!(checkpoints(), 0);
        db.lock()
            .unwrap()
            .execute(
                "UPDATE runtime_commands SET state='completed' WHERE id='guest'",
                [],
            )
            .unwrap();
        shutdown(&db).unwrap();
        assert_eq!(checkpoints(), 1);
    }

    #[test]
    fn abrupt_child_fixture() {
        let Some(path) = std::env::var_os("CONTINUUM_RECOVERY_FIXTURE") else {
            return;
        };
        let path = std::path::PathBuf::from(path);
        let project = path.parent().unwrap().join("workspace");
        std::fs::create_dir(&project).unwrap();
        std::fs::write(
            project.join("requirements.md"),
            "Use a durable transaction.",
        )
        .unwrap();
        let db = Database::open(&path).unwrap();
        let workspace = workspace::register(&db, project.to_str().unwrap()).unwrap();
        workspace::grant(&db, workspace, true).unwrap();
        let session = crate::chat::create(&db, "agent", Some(workspace)).unwrap();
        track(&db, session, vec!["requirements.md".into()]).unwrap();
        let requirement = crate::memory::Details {
            category: "requirement".into(),
            verification: "verified".into(),
            ..Default::default()
        };
        crate::memory::upsert(
            &db.lock().unwrap(),
            Some(workspace),
            None,
            "Use a durable transaction.",
            true,
            &requirement,
        )
        .unwrap();
        set_task(&db, session, None, "Record requirements", true).unwrap();
        set_task(&db, session, None, "Design schema", true).unwrap();
        set_task(&db, session, None, "Implement next step", false).unwrap();
        let connection = db.lock().unwrap();
        connection.execute("INSERT INTO messages(conversation_id,role,content,status) VALUES(?1,'assistant','partial','streaming')",[session]).unwrap();
        checkpoint(
            &connection,
            Some(session),
            Some(1),
            "Generation baseline",
            "started",
        )
        .unwrap();
        // The parent kills this process once the transaction and baseline are durable.
        std::fs::write(path.with_extension("ready"), b"ready").unwrap();
        std::thread::sleep(std::time::Duration::from_secs(15));
        std::process::exit(92);
    }

    #[test]
    fn recovers_durable_planning_after_abrupt_child_exit() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("abrupt.sqlite3");
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "continuity::tests::abrupt_child_fixture"])
            .env("CONTINUUM_RECOVERY_FIXTURE", &path)
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let marker = path.with_extension("ready");
        while !marker.exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        let interrupted = child.kill();
        let status = child.wait().unwrap();
        assert!(marker.exists());
        interrupted.unwrap();
        assert!(!status.success());
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            assert_eq!(status.signal(), Some(9));
        }
        let db = Database::open(&path).unwrap();
        let incident = incidents(&db).unwrap().remove(0);
        assert_eq!(incident.session, 1);
        let id = incident.checkpoint_id.unwrap();
        assert_eq!(restore(&db, id, true).unwrap(), 1);
        let tasks = tasks(&db.lock().unwrap(), 1).unwrap();
        assert_eq!(tasks.iter().filter(|task| task.done).count(), 2);
        assert_eq!(tasks.iter().filter(|task| !task.done).count(), 1);
        assert_eq!(
            crate::memory::list(&db, Some(1), "durable").unwrap().len(),
            1
        );
        assert_eq!(
            std::fs::read_to_string(folder.path().join("workspace/requirements.md")).unwrap(),
            "Use a durable transaction."
        );
    }

    #[test]
    fn recovered_workspace_requires_matching_files_and_never_replays() {
        let folder = tempfile::tempdir().unwrap();
        let database = folder.path().join("test.sqlite3");
        let project = folder.path().join("project");
        std::fs::create_dir(&project).unwrap();
        std::fs::write(project.join("main.txt"), "expected").unwrap();
        let db = Database::open(&database).unwrap();
        let workspace = workspace::register(&db, project.to_str().unwrap()).unwrap();
        workspace::grant(&db, workspace, true).unwrap();
        let session = crate::chat::create(&db, "agent", Some(workspace)).unwrap();
        crate::memory::save(
            &db,
            Some(workspace),
            None,
            "SQLite project requirements",
            true,
        )
        .unwrap();
        set_task(&db, session, None, "Requirements", true).unwrap();
        set_task(&db, session, None, "Implement storage", false).unwrap();
        track(&db, session, vec!["main.txt".into()]).unwrap();
        db.lock().unwrap().execute("INSERT INTO messages(conversation_id,role,content,status) VALUES(?1,'assistant','partial','streaming')",[session]).unwrap();
        checkpoint(
            &db.lock().unwrap(),
            Some(session),
            Some(1),
            "Generation started",
            "started",
        )
        .unwrap();
        drop(db);
        let db = Database::open(&database).unwrap();
        let incident = incidents(&db).unwrap().remove(0);
        let id = incident.checkpoint_id.unwrap();
        let reviewed = review(&db.lock().unwrap(), id).unwrap();
        assert_eq!(reviewed.state, "matches");
        assert!(reviewed.snapshot.tasks.iter().any(|t| t.done));
        assert!(reviewed.snapshot.tasks.iter().any(|t| !t.done));
        assert_eq!(
            crate::memory::list(&db, Some(workspace), "requirements")
                .unwrap()
                .len(),
            1
        );
        assert!(restore(&db, id, false).is_err());
        std::fs::write(project.join("main.txt"), "changed by user").unwrap();
        assert_eq!(review(&db.lock().unwrap(), id).unwrap().state, "changed");
        assert!(restore(&db, id, true).is_err());
        std::fs::write(project.join("main.txt"), "expected").unwrap();
        assert_eq!(restore(&db, id, true).unwrap(), session);
        db.lock()
            .unwrap()
            .execute(
                "UPDATE checkpoints SET checksum='invalid' WHERE id=?1",
                [id],
            )
            .unwrap();
        assert!(review(&db.lock().unwrap(), id).is_err());
        assert_eq!(
            std::fs::read_to_string(project.join("main.txt")).unwrap(),
            "expected"
        );
    }
}
