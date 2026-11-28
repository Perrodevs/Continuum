use crate::db::{self, sql, Database, Result};
use rusqlite::{Connection, OpenFlags, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[derive(Serialize)]
pub struct Backup {
    pub name: String,
    pub kind: String,
    bytes: u64,
    pub created_unix: u64,
    pub schema: Option<usize>,
    pub checksum: Option<String>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct Policy {
    pub interval_hours: u64,
    pub keep: usize,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            interval_hours: 0,
            keep: 7,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    version: u8,
    name: String,
    schema: usize,
    created_unix: u64,
    bytes: u64,
    sha256: String,
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn atomic_json(path: &Path, data: &impl Serialize) -> Result<()> {
    use std::io::Write;
    let folder = path.parent().ok_or("Invalid metadata location.")?;
    fs::create_dir_all(folder).map_err(|_| "Cannot prepare metadata directory.")?;
    let mut file =
        tempfile::NamedTempFile::new_in(folder).map_err(|_| "Cannot prepare metadata.")?;
    let bytes = serde_json::to_vec_pretty(data).map_err(|_| "Cannot serialize metadata.")?;
    file.write_all(&bytes)
        .map_err(|_| "Cannot write metadata.")?;
    file.as_file()
        .sync_all()
        .map_err(|_| "Cannot flush metadata.")?;
    file.persist(path).map_err(|_| "Cannot publish metadata.")?;
    sync_folder(folder)
}

pub fn sync_folder(path: &Path) -> Result<()> {
    #[cfg(unix)]
    fs::File::open(path)
        .and_then(|file| file.sync_all())
        .map_err(|_| "Cannot flush filesystem directory.")?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

fn manifest_path(path: &Path) -> PathBuf {
    path.with_extension("manifest.json")
}

pub fn write_manifest(path: &Path, schema: usize) -> Result<()> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("Invalid backup name.")?
        .to_owned();
    let bytes = fs::metadata(path)
        .map_err(|_| "Cannot read backup size.")?
        .len();
    let manifest = Manifest {
        version: 1,
        name,
        schema,
        created_unix: now(),
        bytes,
        sha256: crate::integrity::digest_file(path)?,
    };
    atomic_json(&manifest_path(path), &manifest)
}

fn read_manifest(path: &Path) -> Result<Option<Manifest>> {
    let path = manifest_path(path);
    let info = match fs::symlink_metadata(&path) {
        Ok(info) => info,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("Could not read backup manifest.".into()),
    };
    if !info.is_file() || info.len() > 4096 {
        return Err("Invalid backup manifest.".into());
    }
    let bytes = fs::read(&path).map_err(|_| "Could not read backup manifest.")?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|_| "Invalid backup manifest.".into())
}

fn kind(name: &str) -> Option<&'static str> {
    let (prefix, id) = name.strip_suffix(".sqlite3")?.split_once('-')?;
    uuid::Uuid::parse_str(id).ok()?;
    match prefix {
        "continuum" => Some("manual"),
        "auto" => Some("automatic"),
        "safety" => Some("safety"),
        _ => None,
    }
}

pub fn list(folder: &Path) -> Result<Vec<Backup>> {
    if !folder.exists() {
        return Ok(Vec::new());
    }
    let mut records = Vec::new();
    for entry in fs::read_dir(folder).map_err(|_| "Cannot read backup history.")? {
        let entry = entry.map_err(|_| "Cannot inspect backup entry.")?;
        if !entry
            .file_type()
            .map_err(|_| "Cannot inspect backup entry.")?
            .is_file()
        {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(kind) = kind(&name) else {
            continue;
        };
        let metadata = entry
            .metadata()
            .map_err(|_| "Cannot inspect backup metadata.")?;
        let created_unix = metadata
            .created()
            .or_else(|_| metadata.modified())
            .unwrap_or(UNIX_EPOCH)
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let manifest = read_manifest(&entry.path()).unwrap_or(None);
        records.push(Backup {
            name,
            kind: kind.into(),
            bytes: metadata.len(),
            created_unix: manifest
                .as_ref()
                .map_or(created_unix, |item| item.created_unix),
            schema: manifest.as_ref().map(|item| item.schema),
            checksum: manifest.map(|item| item.sha256),
        });
    }
    records.sort_by(|a, b| {
        b.created_unix
            .cmp(&a.created_unix)
            .then_with(|| b.name.cmp(&a.name))
    });
    Ok(records)
}

pub fn policy(connection: &Connection) -> Result<Policy> {
    let raw: Option<String> = connection
        .query_row(
            "SELECT value FROM settings WHERE key='backup_policy'",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql)?;
    raw.map_or(Ok(Policy::default()), |raw| {
        serde_json::from_str(&raw).map_err(|_| "Invalid backup policy.".into())
    })
}

pub fn save_policy(db: &Database, value: Policy) -> Result<()> {
    if value.interval_hours > 720 || !(1..=50).contains(&value.keep) {
        return Err("Use 0–720 hours and retain 1–50 automatic copies.".into());
    }
    let raw = serde_json::to_string(&value).map_err(|_| "Invalid backup policy.")?;
    db.lock()?.execute("INSERT INTO settings(key,value) VALUES('backup_policy',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value",[raw]).map_err(sql)?;
    Ok(())
}

pub fn tick(db: &Database, folder: &Path) -> Result<()> {
    let connection = db.lock()?;
    let policy = policy(&connection)?;
    if policy.interval_hours == 0 {
        return Ok(());
    }
    let autos = list(folder)?
        .into_iter()
        .filter(|item| item.kind == "automatic")
        .collect::<Vec<_>>();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    if autos.first().is_none_or(|last| {
        now.saturating_sub(last.created_unix)
            >= Duration::from_secs(policy.interval_hours * 3600).as_secs()
    }) {
        let new = db::backup_from(&connection, folder, "auto")?;
        let new_name = new
            .file_name()
            .and_then(|value| value.to_str())
            .ok_or("Invalid backup path.")?;
        validate(folder, new_name)?;
        for item in list(folder)?
            .into_iter()
            .filter(|item| item.kind == "automatic" && item.name != new_name)
            .skip(policy.keep.saturating_sub(1))
        {
            let path = folder.join(item.name);
            fs::remove_file(&path).map_err(|_| "Cannot prune an automatic backup.")?;
            let metadata = manifest_path(&path);
            if metadata.exists() {
                fs::remove_file(metadata).map_err(|_| "Cannot prune backup manifest.")?;
            }
        }
    }
    Ok(())
}

pub fn open_copy(folder: &Path, name: &str) -> Result<Connection> {
    if kind(name).is_none() {
        return Err("Select a backup from Continuum’s history.".into());
    }
    let origin = folder
        .canonicalize()
        .map_err(|_| "Backup folder is unavailable.")?
        .join(name);
    if !db::checked_file(&origin)? {
        return Err("Backup file is unavailable.".into());
    }
    for suffix in ["-wal", "-shm", "-journal"] {
        match fs::symlink_metadata(origin.with_file_name(format!("{name}{suffix}"))) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Ok(_) => return Err("Backup is not a standalone database.".into()),
            Err(_) => return Err("Cannot verify the backup’s standalone files.".into()),
        }
    }
    let manifest = read_manifest(&origin)?;
    if let Some(info) = &manifest {
        if info.version != 1
            || info.name != name
            || fs::metadata(&origin).map_err(|_| "Backup missing.")?.len() != info.bytes
            || crate::integrity::digest_file(&origin)? != info.sha256
        {
            return Err("Backup checksum verification failed.".into());
        }
    }
    let read = Connection::open_with_flags(
        &origin,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )
    .map_err(sql)?;
    let version = db::schema_version(&read)?;
    if !(1..=db::SCHEMA).contains(&version) || manifest.is_some_and(|meta| meta.schema != version) {
        return Err("Unsupported or inconsistent backup schema.".into());
    }
    db::verify_schema(&read, version)?;
    let mut staged = Connection::open_in_memory().map_err(sql)?;
    db::copy(&read, &mut staged)?;
    db::migrate(&mut staged).map_err(sql)?;
    db::verify_schema(&staged, db::SCHEMA)?;
    db::verify(&staged)?;
    Ok(staged)
}

pub fn validate(folder: &Path, name: &str) -> Result<()> {
    open_copy(folder, name).map(|_| ())
}

pub fn manual(db: &Database, folder: &Path) -> Result<PathBuf> {
    let connection = db.lock()?;
    db::backup_from(&connection, folder, "continuum")
}

pub fn invalidate_integrity_report(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("Cannot retire the integrity report before replacing the database.".into()),
    }
}

pub fn restore(
    db: &Database,
    folder: &Path,
    name: &str,
    confirmed: bool,
    prior_health: Option<&Path>,
) -> Result<PathBuf> {
    if !confirmed {
        return Err("Confirm replacing the local database.".into());
    }
    let staged = prepare_restore(folder, name)?;
    let mut live = db.lock()?;
    let safety = db::backup_from(&live, folder, "safety")?;
    if let Some(path) = prior_health {
        invalidate_integrity_report(path)?;
    }
    db::copy(&staged, &mut live)?;
    Ok(safety)
}

pub fn prepare_restore(folder: &Path, name: &str) -> Result<Connection> {
    let mut staged = open_copy(folder, name)?;
    staged
        .pragma_update(None, "foreign_keys", true)
        .map_err(sql)?;
    let tx = staged.transaction().map_err(sql)?;
    tx.execute("UPDATE permissions SET read_enabled=0,agent_write=0", [])
        .map_err(sql)?;
    tx.execute("DELETE FROM settings WHERE key IN ('backup_policy','include_pins','retrieve_memory','embedding_model','automatic_memory')",[]).map_err(sql)?;
    crate::continuity::reconcile(&tx)?;
    crate::journal::reconcile(&tx)?;
    crate::tools::reconcile(&tx)?;
    crate::intelligence::reconcile(&tx)?;
    crate::agent::reconcile(&tx)?;
    crate::execution::runtime::reconcile(&tx)?;
    tx.commit().map_err(sql)?;
    db::verify(&staged)?;
    Ok(staged)
}

pub fn latest_verified(folder: &Path) -> Result<Option<String>> {
    for item in list(folder)? {
        if validate(folder, &item.name).is_ok() {
            return Ok(Some(item.name));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restoration_validates_and_saves_safety_copy_before_replacement() {
        let sandbox = tempfile::tempdir().unwrap();
        let db = Database::open(&sandbox.path().join("live.sqlite3")).unwrap();
        let folder = sandbox.path().join("backups");
        crate::memory::save(&db, None, None, "Before archive", false).unwrap();
        crate::automatic_memory::set_enabled(&db, true).unwrap();
        let backup = manual(&db, &folder).unwrap();
        crate::memory::save(&db, None, None, "After archive", false).unwrap();
        let name = backup.file_name().unwrap().to_str().unwrap();
        assert!(restore(&db, &folder, name, false, None).is_err());
        assert!(restore(&db, &folder, "../../live.sqlite3", true, None).is_err());
        let prior_health = sandbox.path().join("last-integrity.json");
        std::fs::write(&prior_health, b"synthetic old report").unwrap();
        let safety = restore(&db, &folder, name, true, Some(&prior_health)).unwrap();
        assert!(!prior_health.exists());
        assert!(!crate::automatic_memory::enabled(&db.lock().unwrap()).unwrap());
        assert_eq!(crate::memory::list(&db, None, "After").unwrap().len(), 0);
        let safe = Database::open(&safety).unwrap();
        assert_eq!(crate::memory::list(&safe, None, "After").unwrap().len(), 1);
        validate(&folder, name).unwrap();
        let modified = Connection::open(&backup).unwrap();
        modified.execute("CREATE TABLE unexpected(x)", []).unwrap();
        assert!(restore(&db, &folder, name, true, None).is_err());
        assert_eq!(crate::memory::list(&db, None, "Before").unwrap().len(), 1);
    }

    #[test]
    fn verifies_checksum_before_accepting_an_otherwise_readable_backup() {
        let folder = tempfile::tempdir().unwrap();
        let db = Database::open(Path::new(":memory:")).unwrap();
        let backup = manual(&db, folder.path()).unwrap();
        let name = backup.file_name().unwrap().to_str().unwrap();
        validate(folder.path(), name).unwrap();
        let metadata = list(folder.path()).unwrap().remove(0);
        assert_eq!(metadata.schema, Some(db::SCHEMA));
        assert_eq!(metadata.checksum.as_ref().unwrap().len(), 64);
        let modified = Connection::open(&backup).unwrap();
        modified
            .execute("INSERT INTO settings VALUES('test','changed')", [])
            .unwrap();
        drop(modified);
        assert!(validate(folder.path(), name)
            .unwrap_err()
            .contains("checksum"));
        assert_eq!(latest_verified(folder.path()).unwrap(), None);
    }

    #[cfg(unix)]
    #[test]
    fn rejects_linked_backups_and_dangling_sidecars_before_restoration() {
        let folder = tempfile::tempdir().unwrap();
        let db = Database::open(Path::new(":memory:")).unwrap();
        crate::memory::save(&db, None, None, "Archived fixture", false).unwrap();
        let backup = manual(&db, folder.path()).unwrap();
        let name = backup.file_name().unwrap().to_str().unwrap();
        validate(folder.path(), name).unwrap();
        crate::memory::save(&db, None, None, "Keep current fixture", false).unwrap();

        let target = folder.path().join("absent.sqlite3");
        let sidecar = backup.with_file_name(format!("{name}-wal"));
        std::os::unix::fs::symlink(&target, &sidecar).unwrap();
        assert!(restore(&db, folder.path(), name, true, None)
            .unwrap_err()
            .contains("standalone"));
        assert!(!target.exists());
        fs::remove_file(&sidecar).unwrap();

        let linked_copy = folder.path().join("shared.sqlite3");
        fs::hard_link(&backup, &linked_copy).unwrap();
        assert!(validate(folder.path(), name)
            .unwrap_err()
            .contains("hard links"));
        assert_eq!(
            crate::memory::list(&db, None, "Keep current")
                .unwrap()
                .len(),
            1
        );
        assert_eq!(list(folder.path()).unwrap().len(), 1);
    }

    #[test]
    fn automatic_backups_are_opt_in_and_do_not_prune_manual_copies() {
        let folder = tempfile::tempdir().unwrap();
        let db = Database::open(Path::new(":memory:")).unwrap();
        tick(&db, folder.path()).unwrap();
        assert!(list(folder.path()).unwrap().is_empty());
        let manual = manual(&db, folder.path()).unwrap();
        save_policy(
            &db,
            Policy {
                interval_hours: 12,
                keep: 1,
            },
        )
        .unwrap();
        tick(&db, folder.path()).unwrap();
        tick(&db, folder.path()).unwrap();
        assert_eq!(list(folder.path()).unwrap().len(), 2);
        assert!(manual.is_file());
    }
}
