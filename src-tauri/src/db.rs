use rusqlite::{Connection, OpenFlags, TransactionBehavior};
use std::{
    path::Path,
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

pub type Result<T> = std::result::Result<T, String>;

pub const SCHEMA: usize = 15;
pub struct Database(Mutex<Option<Connection>>);

pub struct DatabaseGuard<'a>(MutexGuard<'a, Option<Connection>>);
impl std::ops::Deref for DatabaseGuard<'_> {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        self.0.as_ref().expect("checked database connection")
    }
}
impl std::ops::DerefMut for DatabaseGuard<'_> {
    fn deref_mut(&mut self) -> &mut Connection {
        self.0.as_mut().expect("checked database connection")
    }
}

impl Database {
    pub fn unavailable() -> Self {
        Self(Mutex::new(None))
    }

    pub fn available(&self) -> bool {
        self.lock().is_ok()
    }

    pub fn install(&self, opened: Self) -> Result<()> {
        let mut slot = self.0.lock().map_err(|_| "Database lock failed.")?;
        if slot.is_some() {
            return Err("The database is already open.".into());
        }
        *slot = opened.0.into_inner().map_err(|_| "Database lock failed.")?;
        Ok(())
    }

    pub fn open_managed(path: &Path, backup_folder: &Path) -> Result<Self> {
        // Normalize platform aliases (for example macOS /var) without ever
        // resolving the primary filename or its sidecars.
        let path = resolve_database_parent(path)?;
        let path = path.as_path();
        for ending in ["-wal", "-shm", "-journal"] {
            let mut sidecar = path.as_os_str().to_owned();
            sidecar.push(ending);
            checked_file(Path::new(&sidecar))?;
        }
        if checked_file(path)? {
            let read = Connection::open_with_flags(
                path,
                OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW,
            )
            .map_err(sql)?;
            crate::health::quick(&read)?;
            let version = schema_version(&read)?;
            if !(1..=SCHEMA).contains(&version) {
                return Err("Unsupported primary database schema.".into());
            }
            verify_schema(&read, version)?;
            if version < SCHEMA {
                backup_from(&read, backup_folder, "safety")?;
            }
        }
        Self::open(path)
    }

    pub fn open(path: &Path) -> Result<Self> {
        let path = resolve_database_parent(path)?;
        let mut connection = Connection::open_with_flags(
            path,
            OpenFlags::default() | OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )
        .map_err(sql)?;
        connection
            .busy_timeout(Duration::from_secs(4))
            .map_err(sql)?;
        connection
            .execute_batch(
                "PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;",
            )
            .map_err(sql)?;
        migrate(&mut connection).map_err(sql)?;
        crate::health::quick(&connection)?;
        verify_schema(&connection, SCHEMA)?;
        let recovery = connection.transaction().map_err(sql)?;
        crate::continuity::reconcile(&recovery)?;
        crate::journal::reconcile(&recovery)?;
        crate::tools::reconcile(&recovery)?;
        crate::intelligence::reconcile(&recovery)?;
        crate::agent::reconcile(&recovery)?;
        crate::execution::runtime::reconcile(&recovery)?;
        recovery.commit().map_err(sql)?;
        Ok(Self(Mutex::new(Some(connection))))
    }

    pub fn lock(&self) -> Result<DatabaseGuard<'_>> {
        let guard = self.0.lock().map_err(|_| "Database lock failed.")?;
        if guard.is_none() {
            return Err("The primary database is unavailable. Open Recovery tools.".into());
        }
        Ok(DatabaseGuard(guard))
    }
}

fn resolve_database_parent(path: &Path) -> Result<std::path::PathBuf> {
    if path == Path::new(":memory:") {
        return Ok(path.to_owned());
    }
    let name = path.file_name().ok_or("Database file unavailable.")?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    Ok(parent
        .canonicalize()
        .map_err(|_| "Database directory unavailable.")?
        .join(name))
}

pub(crate) fn checked_file(path: &Path) -> Result<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if metadata.nlink() != 1 {
                    return Err("Database files must not have shared hard links.".into());
                }
            }
            Ok(true)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        _ => Err("Database paths must be regular files and cannot be links.".into()),
    }
}

pub fn verify(connection: &Connection) -> Result<()> {
    let summary: String = connection
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(sql)?;
    if summary != "ok" {
        return Err("SQLite integrity check reported a problem.".into());
    }
    let mut foreign_keys = connection
        .prepare("PRAGMA foreign_key_check")
        .map_err(sql)?;
    if foreign_keys
        .query([])
        .map_err(sql)?
        .next()
        .map_err(sql)?
        .is_some()
    {
        return Err("Foreign key check reported a problem.".into());
    }
    connection
        .execute(
            "INSERT INTO memory_search(memory_search, rank) VALUES('integrity-check', 1)",
            [],
        )
        .map_err(sql)?;
    Ok(())
}

#[cfg(test)]
pub fn backup(db: &Database, folder: &Path) -> Result<std::path::PathBuf> {
    let source = db.lock()?;
    backup_from(&source, folder, "continuum")
}

pub fn copy(source: &Connection, destination: &mut Connection) -> Result<()> {
    copy_with_busy_limit(source, destination, Duration::from_secs(8))
}

fn copy_with_busy_limit(
    source: &Connection,
    destination: &mut Connection,
    limit: Duration,
) -> Result<()> {
    use rusqlite::backup::{Backup, StepResult};
    let backup = Backup::new(source, destination).map_err(sql)?;
    let mut best_remaining = i32::MAX;
    let mut progress_at = Instant::now();
    loop {
        match backup.step(128).map_err(sql)? {
            StepResult::Done => return Ok(()),
            StepResult::More => {
                let remaining = backup.progress().remaining;
                if remaining < best_remaining {
                    best_remaining = remaining;
                    progress_at = Instant::now();
                }
            }
            StepResult::Busy | StepResult::Locked => {}
            _ => return Err("SQLite did not complete the database copy.".into()),
        }
        if progress_at.elapsed() >= limit {
            return Err(
                "SQLite is busy or the backup stopped progressing. Close other access to this database and retry.".into(),
            );
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

pub fn backup_from(source: &Connection, folder: &Path, prefix: &str) -> Result<std::path::PathBuf> {
    std::fs::create_dir_all(folder).map_err(|_| "Cannot create backup directory.")?;
    let temporary =
        tempfile::NamedTempFile::new_in(folder).map_err(|_| "Cannot prepare backup.")?;
    let mut output = Connection::open(temporary.path()).map_err(sql)?;
    copy(source, &mut output)?;
    output
        .pragma_update(None, "journal_mode", "DELETE")
        .map_err(sql)?;
    verify(&output)?;
    output.close().map_err(|(_, error)| sql(error))?;
    temporary
        .as_file()
        .sync_all()
        .map_err(|_| "Cannot flush backup.")?;
    let path = folder.join(format!("{prefix}-{}.sqlite3", uuid::Uuid::new_v4()));
    temporary
        .persist_noclobber(&path)
        .map_err(|_| "Cannot save backup file.")?;
    crate::backups::write_manifest(&path, schema_version(source)?)?;
    Ok(path)
}

pub fn schema_version(connection: &Connection) -> Result<usize> {
    connection
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(sql)
}

pub fn verify_schema(connection: &Connection, version: usize) -> Result<()> {
    let mut canonical = Connection::open_in_memory().map_err(sql)?;
    migrate_until(&mut canonical, version).map_err(sql)?;
    fn ddl(db: &Connection) -> Result<Vec<(String, String)>> {
        let mut query = db
            .prepare("SELECT name,sql FROM sqlite_schema WHERE sql IS NOT NULL ORDER BY name")
            .map_err(sql)?;
        let rows = query
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(sql)?;
        rows.collect::<rusqlite::Result<_>>().map_err(sql)
    }
    if ddl(&canonical)? != ddl(connection)? {
        return Err("Database schema differs from Continuum’s migrations.".into());
    }
    Ok(())
}

pub fn migrate(connection: &mut Connection) -> rusqlite::Result<()> {
    migrate_until(connection, SCHEMA)
}

fn migrate_until(connection: &mut Connection, target: usize) -> rusqlite::Result<()> {
    let migrations = [
        include_str!("../migrations/001_initial.sql"),
        include_str!("../migrations/002_checkpoints.sql"),
        include_str!("../migrations/003_continuity.sql"),
        include_str!("../migrations/004_memory_integrity.sql"),
        include_str!("../migrations/005_agent_core.sql"),
        include_str!("../migrations/006_execution_engine.sql"),
        include_str!("../migrations/007_runtime.sql"),
        include_str!("../migrations/008_runtime_expansion.sql"),
        include_str!("../migrations/009_planning_attempts.sql"),
        include_str!("../migrations/010_verification_evidence.sql"),
        include_str!("../migrations/011_tool_intelligence.sql"),
        include_str!("../migrations/012_advanced_intelligence.sql"),
        include_str!("../migrations/013_personalities.sql"),
        include_str!("../migrations/014_automatic_memory.sql"),
        include_str!("../migrations/015_memory_source_retirement.sql"),
    ];
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: usize = transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if target > migrations.len() || version > target {
        return Err(rusqlite::Error::InvalidQuery);
    }
    for (index, migration) in migrations.iter().enumerate().take(target).skip(version) {
        transaction.execute_batch(migration)?;
        if index + 1 == 4 {
            let mut query = transaction.prepare("SELECT id,body FROM memory")?;
            let mut rows = query.query([])?;
            let mut update =
                transaction.prepare("UPDATE memory SET normalized_digest=?1 WHERE id=?2")?;
            while let Some(row) = rows.next()? {
                let id: i64 = row.get(0)?;
                let body: String = row.get(1)?;
                update.execute(rusqlite::params![
                    crate::memory::normalized_digest(&body),
                    id
                ])?;
            }
        }
        transaction.pragma_update(None, "user_version", index + 1)?;
    }
    transaction.commit()
}

pub fn sql(error: rusqlite::Error) -> String {
    eprintln!(
        "Continuum database error category: {:?}",
        std::mem::discriminant(&error)
    );
    "Database operation failed.".into()
}

pub fn enabled(db: &Connection, key: &str) -> Result<bool> {
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM settings WHERE key=?1 AND value='true')",
        [key],
        |r| r.get(0),
    )
    .map_err(sql)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_legacy_schema_upgrades_with_verified_backup_and_keeps_history() {
        for version in 1..SCHEMA {
            let folder = tempfile::tempdir().unwrap();
            let primary = folder.path().join("disposable.sqlite3");
            let backups = folder.path().join("backups");
            let mut legacy = Connection::open(&primary).unwrap();
            legacy.execute_batch("PRAGMA foreign_keys=ON").unwrap();
            migrate_until(&mut legacy, version).unwrap();
            legacy.execute_batch(
                "INSERT INTO conversations(id,title,mode) VALUES(1,'Fixture','chat');
                 INSERT INTO messages(conversation_id,role,content,status) VALUES(1,'user','Synthetic history','complete');",
            ).unwrap();
            drop(legacy);

            let db = Database::open_managed(&primary, &backups)
                .unwrap_or_else(|error| panic!("Upgrade from schema {version} failed: {error}"));
            let upgraded = db.lock().unwrap();
            assert_eq!(schema_version(&upgraded).unwrap(), SCHEMA);
            verify(&upgraded).unwrap();
            let message = upgraded
                .query_row("SELECT content FROM messages", [], |row| {
                    row.get::<_, String>(0)
                })
                .unwrap();
            assert_eq!(message, "Synthetic history", "Schema {version}");
            let files: Vec<_> = std::fs::read_dir(&backups)
                .unwrap()
                .map(|entry| entry.unwrap().file_name())
                .filter(|filename| {
                    Path::new(filename)
                        .extension()
                        .is_some_and(|extension| extension == "sqlite3")
                })
                .collect();
            assert_eq!(files.len(), 1, "Schema {version}");
            crate::backups::validate(&backups, files[0].to_str().unwrap()).unwrap();
            let previous = Connection::open_with_flags(
                backups.join(&files[0]),
                OpenFlags::SQLITE_OPEN_READ_ONLY,
            )
            .unwrap();
            assert_eq!(schema_version(&previous).unwrap(), version);
        }
    }

    #[test]
    fn busy_database_copy_ends_without_replacing_the_destination() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("source.sqlite3");
        let source = Connection::open(&path).unwrap();
        source
            .execute_batch("CREATE TABLE source_fixture(value TEXT)")
            .unwrap();
        source.busy_timeout(Duration::ZERO).unwrap();
        let writer = Connection::open(&path).unwrap();
        writer
            .execute_batch("BEGIN EXCLUSIVE; INSERT INTO source_fixture VALUES ('synthetic');")
            .unwrap();
        let mut destination = Connection::open_in_memory().unwrap();
        destination
            .execute_batch(
                "CREATE TABLE original(value TEXT); INSERT INTO original VALUES ('preserved');",
            )
            .unwrap();
        let result = copy_with_busy_limit(&source, &mut destination, Duration::from_millis(25));
        assert!(result.unwrap_err().contains("SQLite is busy"));
        assert_eq!(
            destination
                .query_row("SELECT value FROM original", [], |row| row
                    .get::<_, String>(0))
                .unwrap(),
            "preserved"
        );
        writer.execute_batch("ROLLBACK").unwrap();
        copy_with_busy_limit(&source, &mut destination, Duration::from_millis(25)).unwrap();
        assert_eq!(
            destination
                .query_row("SELECT count(*) FROM source_fixture", [], |row| row
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
    }

    #[cfg(unix)]
    #[test]
    fn managed_open_rejects_dangling_primary_and_linked_sidecar() {
        let folder = tempfile::tempdir().unwrap();
        let primary = folder.path().join("managed.sqlite3");
        let unrelated = folder.path().join("unrelated");
        let backups = folder.path().join("backups");
        std::os::unix::fs::symlink(&unrelated, &primary).unwrap();
        assert!(Database::open_managed(&primary, &backups).is_err());
        assert!(!unrelated.exists());
        std::fs::remove_file(&primary).unwrap();
        drop(Database::open(&primary).unwrap());
        std::fs::write(&unrelated, b"synthetic").unwrap();
        let sidecar = folder.path().join("managed.sqlite3-wal");
        std::os::unix::fs::symlink(&unrelated, &sidecar).unwrap();
        assert!(Database::open_managed(&primary, &backups).is_err());
        assert_eq!(std::fs::read(&unrelated).unwrap(), b"synthetic");
    }

    #[test]
    fn retirement_migrates_schema_014_and_preserves_original_chat_after_memory_delete() {
        let folder = tempfile::tempdir().unwrap();
        let primary = folder.path().join("disposable.sqlite3");
        let mut old = Connection::open(&primary).unwrap();
        old.execute_batch("PRAGMA foreign_keys=ON").unwrap();
        migrate_until(&mut old, 14).unwrap();
        old.execute_batch("INSERT INTO conversations(id,title,mode) VALUES(1,'Synthetic','chat');
            INSERT INTO messages(id,conversation_id,role,content,status) VALUES(1,1,'user','I prefer lavender','complete');").unwrap();
        old.execute(
            "INSERT INTO memory(id,body,normalized_digest) VALUES(1,?1,?2)",
            rusqlite::params![
                "I prefer lavender",
                crate::memory::normalized_digest("I prefer lavender")
            ],
        )
        .unwrap();
        old.execute(
            "INSERT INTO memory_receipts(id,memory_id,conversation_id,message_id,kind,origin)
            VALUES('fixture-receipt',1,1,1,'created','explicit')",
            [],
        )
        .unwrap();
        verify(&old).unwrap();
        let reserve = folder.path().join("backups");
        let backup = backup_from(&old, &reserve, "continuum").unwrap();
        drop(old);
        let upgraded = Database::open_managed(&primary, &reserve).unwrap();
        let conn = upgraded.lock().unwrap();
        assert_eq!(schema_version(&conn).unwrap(), 15);
        conn.execute("DELETE FROM memory WHERE id=1", []).unwrap();
        verify(&conn).unwrap();
        assert_eq!(
            conn.query_row(
                "SELECT message_id FROM forgotten_memory_sources",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            1
        );
        assert_eq!(
            conn.query_row("SELECT content FROM messages WHERE id=1", [], |row| row
                .get::<_, String>(
                0
            ))
            .unwrap(),
            "I prefer lavender"
        );
        assert_eq!(
            conn.query_row("SELECT count(*) FROM memory_receipts", [], |row| row
                .get::<_, i64>(0))
                .unwrap(),
            0
        );
        crate::backups::validate(&reserve, backup.file_name().unwrap().to_str().unwrap()).unwrap();
        let mut restored = Connection::open_in_memory().unwrap();
        copy(
            &Connection::open_with_flags(backup, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap(),
            &mut restored,
        )
        .unwrap();
        assert_eq!(schema_version(&restored).unwrap(), 14);
        verify(&restored).unwrap();
    }

    #[test]
    fn automatic_memory_migrates_verified_schema_013_backup_without_changing_history() {
        let folder = tempfile::tempdir().unwrap();
        let primary = folder.path().join("disposable.sqlite3");
        let mut old = Connection::open(&primary).unwrap();
        old.execute_batch("PRAGMA foreign_keys=ON").unwrap();
        migrate_until(&mut old, 13).unwrap();
        old.execute_batch("INSERT INTO conversations(id,title,mode) VALUES(1,'Synthetic','chat');
            INSERT INTO messages(id,conversation_id,role,content,status) VALUES(1,1,'user','Original fictional history','complete')").unwrap();
        let body = "Synthetic existing memory";
        old.execute(
            "INSERT INTO memory(id,body,normalized_digest) VALUES(1,?1,?2)",
            rusqlite::params![body, crate::memory::normalized_digest(body)],
        )
        .unwrap();
        verify(&old).unwrap();
        let folder_path = folder.path().join("backup");
        let prior = backup_from(&old, &folder_path, "manual").unwrap();
        drop(old);
        let upgraded = Database::open_managed(&primary, &folder_path).unwrap();
        let current = upgraded.lock().unwrap();
        assert_eq!(schema_version(&current).unwrap(), SCHEMA);
        verify(&current).unwrap();
        assert_eq!(
            current
                .query_row(
                    "SELECT body,recall_enabled FROM memory WHERE id=1",
                    [],
                    |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?))
                )
                .unwrap(),
            (body.to_owned(), true)
        );
        let snapshot =
            Connection::open_with_flags(&prior, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert_eq!(schema_version(&snapshot).unwrap(), 13);
        let mut restored = Connection::open_in_memory().unwrap();
        copy(&snapshot, &mut restored).unwrap();
        verify(&restored).unwrap();
        assert_eq!(
            restored
                .query_row("SELECT content FROM messages WHERE id=1", [], |r| r
                    .get::<_, String>(0))
                .unwrap(),
            "Original fictional history"
        );
        assert_eq!(
            std::fs::read_dir(&folder_path)
                .unwrap()
                .filter_map(|item| item.ok())
                .filter(
                    |item| item.file_name().to_string_lossy().starts_with("safety-")
                        && item.path().extension().is_some_and(|ext| ext == "sqlite3")
                )
                .count(),
            1
        );
    }

    #[test]
    fn personality_upgrade_from_twelve_and_profile_backup_restore() {
        let temp = tempfile::tempdir().unwrap();
        let database = temp.path().join("continuum-fixture.sqlite3");
        let backups = temp.path().join("backups");
        {
            let mut old = Connection::open(&database).unwrap();
            migrate_until(&mut old, 12).unwrap();
            old.execute_batch("INSERT INTO conversations(id,title,mode) VALUES(1,'Persisted history','chat');
                INSERT INTO messages(conversation_id,role,content,status) VALUES(1,'user','Original text','complete');").unwrap();
            verify_schema(&old, 12).unwrap();
            verify(&old).unwrap();
            let manual = backup_from(&old, &backups, "continuum").unwrap();
            let copy =
                Connection::open_with_flags(manual, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
            verify_schema(&copy, 12).unwrap();
            assert_eq!(schema_version(&copy).unwrap(), 12);
        }
        let opened = Database::open_managed(&database, &backups).unwrap();
        let custom_id = {
            let mut conn = opened.lock().unwrap();
            verify_schema(&conn, SCHEMA).unwrap();
            verify(&conn).unwrap();
            assert_eq!(
                conn.query_row("SELECT content FROM messages", [], |r| r
                    .get::<_, String>(0))
                    .unwrap(),
                "Original text"
            );
            let exported = crate::personality::export(&conn, "mentor").unwrap();
            let custom = crate::personality::import(&mut conn, &exported).unwrap();
            let encoded = serde_json::to_value(custom).unwrap();
            let id = encoded["id"].as_str().unwrap().to_owned();
            crate::personality::selections(
                &conn,
                crate::personality::Scope::Conversation(1),
                Some(&id),
            )
            .unwrap();
            id
        };
        let saved = backup(&opened, &backups).unwrap();
        crate::personality::delete(&opened.lock().unwrap(), &custom_id, 1).unwrap();
        let name = saved.file_name().unwrap().to_str().unwrap();
        crate::backups::validate(&backups, name).unwrap();
        crate::backups::restore(&opened, &backups, name, true, None).unwrap();
        let conn = opened.lock().unwrap();
        let effective =
            crate::personality::resolve(&conn, crate::personality::Scope::Conversation(1)).unwrap();
        let profile = serde_json::to_value(effective).unwrap();
        assert_eq!(profile["profile"]["id"], custom_id);
        assert_eq!(profile["profile"]["definition"]["name"], "Mentor");
        verify(&conn).unwrap();
    }

    #[test]
    fn intelligence_upgrade_from_eleven_preserves_tool_config_and_restores_backup() {
        let temp = tempfile::tempdir().unwrap();
        let database = temp.path().join("profile.sqlite3");
        let backups = temp.path().join("backups");
        {
            let mut old = Connection::open(&database).unwrap();
            migrate_until(&mut old, 11).unwrap();
            old.execute("INSERT INTO tool_integrations(id,name,endpoint,enabled) VALUES('fixture','Local fixture','http://127.0.0.1:8750/mcp',0)",[]).unwrap();
            verify_schema(&old, 11).unwrap();
            verify(&old).unwrap();
        }
        let opened = Database::open_managed(&database, &backups).unwrap();
        let backup = crate::backups::list(&backups).unwrap().remove(0);
        assert_eq!(backup.schema, Some(11));
        crate::backups::validate(&backups, &backup.name).unwrap();
        crate::backups::restore(&opened, &backups, &backup.name, true, None).unwrap();
        let conn = opened.lock().unwrap();
        assert_eq!(schema_version(&conn).unwrap(), SCHEMA);
        assert_eq!(
            conn.query_row(
                "SELECT count(*) FROM tool_integrations WHERE id='fixture'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            1
        );
        verify(&conn).unwrap();
    }

    #[test]
    fn tools_upgrade_backs_up_schema_ten_and_restores_existing_records() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("primary.sqlite3");
        let backups = temp.path().join("backups");
        let mut old = Connection::open(&path).unwrap();
        migrate_until(&mut old, 10).unwrap();
        let body = "Synthetic requirements from schema ten";
        old.execute(
            "INSERT INTO memory(body,normalized_digest) VALUES(?1,?2)",
            rusqlite::params![body, crate::memory::normalized_digest(body)],
        )
        .unwrap();
        verify_schema(&old, 10).unwrap();
        verify(&old).unwrap();
        drop(old);
        let latest = Database::open_managed(&path, &backups).unwrap();
        let connection = latest.lock().unwrap();
        assert_eq!(schema_version(&connection).unwrap(), SCHEMA);
        verify(&connection).unwrap();
        drop(connection);
        let backup = crate::backups::list(&backups).unwrap().remove(0);
        assert_eq!(backup.schema, Some(10));
        crate::backups::validate(&backups, &backup.name).unwrap();
        crate::backups::restore(&latest, &backups, &backup.name, true, None).unwrap();
        assert_eq!(
            crate::memory::list(&latest, None, "Synthetic")
                .unwrap()
                .len(),
            1
        );
        verify(&latest.lock().unwrap()).unwrap();
    }

    #[test]
    fn verification_upgrade_preserves_legacy_evidence_without_inventing_a_receipt() {
        let folder = tempfile::tempdir().unwrap();
        let primary = folder.path().join("primary.sqlite3");
        let safety = folder.path().join("backups");
        {
            let mut old = Connection::open(&primary).unwrap();
            migrate_until(&mut old, 9).unwrap();
            old.execute("INSERT INTO runtime_commands (id,snapshot,binding,fingerprint,paths_json,limits_json,command_json,backend,state,expires_at,verified,cleanup) VALUES('old','snapshot','approval','fingerprint','[]','{}','{}','vm','completed',0,1,'verified')", []).unwrap();
        }
        let migrated = Database::open_managed(&primary, &safety).unwrap();
        let migrated = migrated.lock().unwrap();
        assert_eq!(schema_version(&migrated).unwrap(), SCHEMA);
        verify(&migrated).unwrap();
        let result: (bool, Option<String>) = migrated
            .query_row(
                "SELECT verified,evidence_json FROM runtime_commands WHERE id='old'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(result, (true, None));
        let backup = std::fs::read_dir(&safety)
            .unwrap()
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .find(|path| path.extension().is_some_and(|ext| ext == "sqlite3"))
            .unwrap();
        let original =
            Connection::open_with_flags(backup, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert_eq!(schema_version(&original).unwrap(), 9);
        verify_schema(&original, 9).unwrap();
        let restore = folder.path().join("restored.sqlite3");
        let mut restored = Connection::open(&restore).unwrap();
        copy(&original, &mut restored).unwrap();
        drop(restored);
        let restored = Database::open(&restore).unwrap();
        assert_eq!(
            restored
                .lock()
                .unwrap()
                .query_row(
                    "SELECT state FROM runtime_commands WHERE id='old'",
                    [],
                    |row| row.get::<_, String>(0)
                )
                .unwrap(),
            "completed"
        );
    }

    #[test]
    fn runtime_expansion_migrates_old_journal_evidence_and_restores_the_backup() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("migration.sqlite3");
        let mut old = Connection::open(&path).unwrap();
        migrate_until(&mut old, 7).unwrap();
        let journal =
            crate::journal::pending(&old, None, None, "sandbox.command", "exact_user_approval")
                .unwrap();
        crate::journal::start(&old, &journal).unwrap();
        crate::journal::finish(&old, &journal, "completed", true, None).unwrap();
        old.execute("INSERT INTO runtime_commands(id,snapshot,binding,fingerprint,paths_json,limits_json,command_json,backend,state,expires_at,journal_id,stdout,cleanup,verified)
            VALUES('historical','snapshot','binding','hash','[]','{}','{}','vm','completed',0,?1,'retained','verified',1)",[&journal]).unwrap();
        let backup = backup_from(&old, &folder.path().join("backups"), "safety").unwrap();
        drop(old);
        let output = Database::open(&path).unwrap();
        let conn = output.lock().unwrap();
        verify(&conn).unwrap();
        let migrated=conn.query_row("SELECT profile,stdout,journal_id,observed_tests FROM runtime_commands WHERE id='historical'",[],
            |r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,Option<u32>>(3)?))).unwrap();
        assert_eq!(
            migrated,
            ("python".into(), "retained".into(), journal, None)
        );
        let source = Connection::open_with_flags(backup, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert_eq!(schema_version(&source).unwrap(), 7);
        let restored_path = folder.path().join("restored.sqlite3");
        let mut restored = Connection::open(&restored_path).unwrap();
        copy(&source, &mut restored).unwrap();
        drop(restored);
        let restored = Database::open(&restored_path).unwrap();
        verify(&restored.lock().unwrap()).unwrap();
        assert_eq!(
            restored
                .lock()
                .unwrap()
                .query_row(
                    "SELECT stdout FROM runtime_commands WHERE id='historical'",
                    [],
                    |r| r.get::<_, String>(0)
                )
                .unwrap(),
            "retained"
        );
    }

    #[test]
    fn migrates_existing_database_and_preserves_history_on_recovery() {
        let file = tempfile::NamedTempFile::new().unwrap();
        {
            let connection = Connection::open(file.path()).unwrap();
            connection
                .execute_batch(include_str!("../migrations/001_initial.sql"))
                .unwrap();
            connection.execute_batch("PRAGMA user_version=1;
                INSERT INTO conversations(title,mode) VALUES('Example','chat');
                INSERT INTO messages(conversation_id,role,content,status) VALUES(1,'assistant','Partial','streaming');").unwrap();
        }
        for _ in 0..2 {
            let db = Database::open(file.path()).unwrap();
            let connection = db.lock().unwrap();
            assert_eq!(
                connection
                    .pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))
                    .unwrap(),
                SCHEMA as i64
            );
            assert_eq!(
                connection
                    .query_row("SELECT content || ':' || status FROM messages", [], |r| {
                        r.get::<_, String>(0)
                    })
                    .unwrap(),
                "Partial:interrupted"
            );
            assert_eq!(
                connection
                    .query_row("SELECT count(*) FROM checkpoints", [], |r| r
                        .get::<_, i64>(0))
                    .unwrap(),
                1
            );
        }
    }

    #[test]
    fn migration_failure_keeps_previous_version_and_rolls_back() {
        let mut db = Connection::open_in_memory().unwrap();
        migrate_until(&mut db, 3).unwrap();
        db.execute("CREATE TABLE operation_journal(fixture)", [])
            .unwrap();
        assert!(migrate(&mut db).is_err());
        assert_eq!(schema_version(&db).unwrap(), 3);
        assert_eq!(
            db.query_row(
                "SELECT count(*) FROM pragma_table_info('memory') WHERE name='normalized_digest'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            0
        );
    }

    #[test]
    fn refuses_newer_schema() {
        let file = tempfile::NamedTempFile::new().unwrap();
        Connection::open(file.path())
            .unwrap()
            .pragma_update(None, "user_version", 99)
            .unwrap();
        assert!(Database::open(file.path()).is_err());
    }
    #[test]
    fn backup_is_a_readable_independent_copy_of_wal_data() {
        let directory = tempfile::tempdir().unwrap();
        let database = Database::open(&directory.path().join("live.sqlite3")).unwrap();
        crate::memory::save(&database, None, None, "Continuum original", true).unwrap();
        let copy = backup(&database, &directory.path().join("backups")).unwrap();
        crate::memory::delete(&database, None, 1).unwrap();
        let restored = Database::open(&copy).unwrap();
        assert_eq!(
            crate::memory::list(&restored, None, "original")
                .unwrap()
                .len(),
            1
        );
        verify(&restored.lock().unwrap()).unwrap();
    }
}
