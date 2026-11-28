use crate::{
    backups,
    db::{self, sql, Database, Result},
};
use rusqlite::Connection;
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
};

const PRIMARY: &str = "continuum.sqlite3";
const MARKER: &str = "recovery-in-progress.json";

#[derive(Serialize)]
pub struct State {
    pub available: bool,
    pub reason: Option<&'static str>,
    pub backup_count: usize,
}

pub fn open(data: &Path) -> Database {
    let result = if data.join(MARKER).exists() {
        Err("prior_recovery_interrupted".to_owned())
    } else {
        db::Database::open_managed(&data.join(PRIMARY), &data.join("backups"))
    };
    match result {
        Ok(db) => db,
        Err(_) => {
            let _ = backups::atomic_json(
                &data.join("last-startup-error.json"),
                &serde_json::json!({
                    "event":"primary_open_failed","schema_expected":db::SCHEMA,"unix":backups::now()
                }),
            );
            Database::unavailable()
        }
    }
}

pub fn status(db: &Database, data: &Path) -> Result<State> {
    let available = db.available();
    Ok(State {
        available,
        reason: if available {
            None
        } else if data.join(MARKER).exists() {
            Some("recovery_interrupted")
        } else {
            Some("primary_open_failed")
        },
        backup_count: backups::list(&data.join("backups"))?.len(),
    })
}

pub fn recover(db: &Database, data: &Path, name: Option<&str>, confirmed: bool) -> Result<()> {
    if !confirmed {
        return Err("Confirm replacing the unavailable database.".into());
    }
    if db.available() {
        return Err("Use normal backup restoration for an open database.".into());
    }
    let folder = data.join("backups");
    let staged = if let Some(name) = name {
        backups::prepare_restore(&folder, name)?
    } else {
        let mut connection = Connection::open_in_memory().map_err(sql)?;
        db::migrate(&mut connection).map_err(sql)?;
        connection
    };
    let staged_file =
        tempfile::NamedTempFile::new_in(data).map_err(|_| "Cannot stage recovery database.")?;
    let mut output = Connection::open(staged_file.path()).map_err(sql)?;
    output
        .pragma_update(None, "synchronous", "FULL")
        .map_err(sql)?;
    db::copy(&staged, &mut output)?;
    output
        .pragma_update(None, "journal_mode", "DELETE")
        .map_err(sql)?;
    db::verify(&output)?;
    db::verify_schema(&output, db::SCHEMA)?;
    output.close().map_err(|(_, err)| sql(err))?;
    staged_file
        .as_file()
        .sync_all()
        .map_err(|_| "Cannot flush replacement database.")?;

    let preserved = preserve(data)?;
    backups::invalidate_integrity_report(&data.join("last-integrity.json"))?;
    let marker = data.join(MARKER);
    backups::atomic_json(
        &marker,
        &serde_json::json!({"event":"replacement_prepared","unix":backups::now()}),
    )?;
    for suffix in ["-wal", "-shm", "-journal"] {
        let sidecar = format!("{PRIMARY}{suffix}");
        let original = data.join(&sidecar);
        if original.exists() {
            fs::rename(&original, preserved.join(format!("retired{suffix}")))
                .map_err(|_| "Cannot detach preserved sidecar.")?;
        }
    }
    backups::sync_folder(&preserved)?;
    // The temporary file and destination are on the same filesystem.
    staged_file
        .persist(data.join(PRIMARY))
        .map_err(|_| "Cannot publish replacement database.")?;
    backups::sync_folder(data)?;
    let opened = db::Database::open_managed(&data.join(PRIMARY), &folder)?;
    {
        let connection = opened.lock()?;
        db::verify(&connection)?;
    }
    fs::remove_file(&marker).map_err(|_| "Cannot finalize recovery marker.")?;
    backups::sync_folder(data)?;
    db.install(opened)
}

fn preserve(data: &Path) -> Result<PathBuf> {
    let root = data.join("recovery");
    fs::create_dir_all(&root).map_err(|_| "Cannot create recovery directory.")?;
    let staged = tempfile::Builder::new()
        .prefix("original-")
        .tempdir_in(&root)
        .map_err(|_| "Cannot stage original database.")?;
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let filename = format!("{PRIMARY}{suffix}");
        let origin = data.join(&filename);
        let info = match fs::symlink_metadata(&origin) {
            Ok(info) => info,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return Err("Cannot inspect the original database.".into()),
        };
        if !info.is_file() {
            return Err("Recovery cannot preserve a non-regular database or sidecar.".into());
        }
        let copy = staged.path().join(filename);
        fs::copy(&origin, &copy)
            .map_err(|_| "Cannot preserve the original database and sidecars.")?;
        fs::File::open(&copy)
            .and_then(|file| file.sync_all())
            .map_err(|_| "Cannot flush preserved database.")?;
        if crate::integrity::digest_file(&origin)? != crate::integrity::digest_file(&copy)? {
            return Err("Could not verify the preserved database bytes.".into());
        }
    }
    backups::sync_folder(staged.path())?;
    let kept = staged.keep();
    backups::sync_folder(&root)?;
    Ok(kept)
}

pub fn diagnostics(data: &Path, db: &Database) -> Result<PathBuf> {
    let state = status(db, data)?;
    let report = db
        .lock()
        .ok()
        .and_then(|connection| crate::health::inspect(&connection, false).ok());
    let path = data
        .join("diagnostics")
        .join(format!("continuum-{}.json", uuid::Uuid::new_v4()));
    backups::atomic_json(
        &path,
        &serde_json::json!({
            "app_version":env!("CARGO_PKG_VERSION"), "expected_schema":db::SCHEMA,"storage":state,
            "health":report,"exported_unix":backups::now()
        }),
    )?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn corrupted_primary_opens_recovery_and_original_survives_restore() {
        let data = tempfile::tempdir().unwrap();
        let data = data.path();
        let primary = data.join(PRIMARY);
        let original = open(data);
        crate::memory::save(&original, None, None, "surviving backup", false).unwrap();
        let backup = backups::manual(&original, &data.join("backups")).unwrap();
        drop(original);
        fs::write(&primary, b"damaged SQLite fixture").unwrap();
        fs::write(data.join("continuum.sqlite3-wal"), b"damaged WAL fixture").unwrap();
        let db = open(data);
        assert!(!db.available());
        let exported = diagnostics(data, &db).unwrap();
        assert!(!fs::read_to_string(exported)
            .unwrap()
            .contains("damaged SQLite fixture"));
        let name = backup.file_name().unwrap().to_str().unwrap();
        assert_eq!(
            backups::latest_verified(&data.join("backups"))
                .unwrap()
                .as_deref(),
            Some(name)
        );
        assert!(recover(&db, data, Some(name), false).is_err());
        assert_eq!(fs::read(&primary).unwrap(), b"damaged SQLite fixture");
        recover(&db, data, Some(name), true).unwrap();
        assert_eq!(
            crate::memory::list(&db, None, "surviving").unwrap().len(),
            1
        );
        let archived = fs::read_dir(data.join("recovery"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(
            fs::read(archived.join(PRIMARY)).unwrap(),
            b"damaged SQLite fixture"
        );
        assert_eq!(
            fs::read(archived.join("continuum.sqlite3-wal")).unwrap(),
            b"damaged WAL fixture"
        );
        assert!(!data.join(MARKER).exists());
    }

    #[test]
    fn explicitly_creates_empty_database_after_interrupted_recovery() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        fs::write(root.join(MARKER), b"pending").unwrap();
        fs::write(root.join(PRIMARY), b"corrupt").unwrap();
        let db = open(root);
        assert!(!db.available());
        recover(&db, root, None, true).unwrap();
        assert!(db.available());
        assert_eq!(db::schema_version(&db.lock().unwrap()).unwrap(), db::SCHEMA);
    }
}
