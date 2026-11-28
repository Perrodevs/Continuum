use crate::db::{sql, Database, Result};
use cap_std::{ambient_authority, fs::Dir};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
use std::{
    io::Read,
    path::{Component, Path},
};

#[derive(Serialize)]
pub struct Workspace {
    pub id: i64,
    pub name: String,
    pub root: String,
    pub read_enabled: bool,
}

#[derive(Serialize)]
pub struct Audit {
    id: i64,
    workspace_id: Option<i64>,
    operation: String,
    outcome: String,
    created_at: String,
}

#[derive(Serialize)]
pub struct Entry {
    name: String,
    directory: bool,
}

pub fn register(db: &Database, path: &str) -> Result<i64> {
    let root = Path::new(path)
        .canonicalize()
        .map_err(|_| "Cannot open this folder.")?;
    if !root.is_dir() || root.parent().is_none() {
        return Err("Choose a project folder.".into());
    }
    let name = root
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or("Unsupported folder name.")?;
    let root = root.to_str().ok_or("Unsupported folder path.")?;
    let mut connection = db.lock()?;
    let transaction = connection.transaction().map_err(sql)?;
    transaction
        .execute(
            "INSERT INTO workspaces(name,root) VALUES(?1,?2) ON CONFLICT(root) DO NOTHING",
            params![name, root],
        )
        .map_err(sql)?;
    let id = transaction
        .query_row("SELECT id FROM workspaces WHERE root=?1", [root], |r| {
            r.get(0)
        })
        .map_err(sql)?;
    transaction
        .execute(
            "INSERT INTO permissions(workspace_id) VALUES(?1) ON CONFLICT DO NOTHING",
            [id],
        )
        .map_err(sql)?;
    transaction.commit().map_err(sql)?;
    Ok(id)
}

pub fn list(db: &Database) -> Result<Vec<Workspace>> {
    let connection = db.lock()?;
    let mut query = connection.prepare("SELECT w.id,w.name,w.root,p.read_enabled FROM workspaces w JOIN permissions p ON p.workspace_id=w.id ORDER BY w.id").map_err(sql)?;
    let rows = query
        .query_map([], |r| {
            Ok(Workspace {
                id: r.get(0)?,
                name: r.get(1)?,
                root: r.get(2)?,
                read_enabled: r.get(3)?,
            })
        })
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

pub fn grant(db: &Database, id: i64, enabled: bool) -> Result<()> {
    let mut connection = db.lock()?;
    let transaction = connection.transaction().map_err(sql)?;
    if transaction
        .execute(
            "UPDATE permissions SET read_enabled=?1, agent_write=CASE WHEN ?1=0 THEN 0 ELSE agent_write END WHERE workspace_id=?2",
            params![enabled, id],
        )
        .map_err(sql)?
        != 1
    {
        return Err("Workspace not found.".into());
    }
    if !enabled {
        crate::agent::invalidate_approvals(&transaction, id)?;
        crate::tools::revoke_workspace(&transaction, id)?;
    }
    transaction.execute("INSERT INTO audit(workspace_id,operation,outcome) VALUES(?1,'workspace.read.permission',?2)",
        params![id, if enabled { "granted" } else { "revoked" }]).map_err(sql)?;
    transaction.commit().map_err(sql)
}

pub fn audit(db: &Database) -> Result<Vec<Audit>> {
    let connection = db.lock()?;
    let mut query = connection.prepare("SELECT id,workspace_id,operation,outcome,created_at FROM audit ORDER BY id DESC LIMIT 100").map_err(sql)?;
    let rows = query
        .query_map([], |r| {
            Ok(Audit {
                id: r.get(0)?,
                workspace_id: r.get(1)?,
                operation: r.get(2)?,
                outcome: r.get(3)?,
                created_at: r.get(4)?,
            })
        })
        .map_err(sql)?;
    rows.collect::<rusqlite::Result<_>>().map_err(sql)
}

fn scoped<T>(
    db: &Database,
    id: i64,
    path: &str,
    action: &str,
    operation: impl FnOnce(&Dir, &Path) -> Result<T>,
) -> Result<T> {
    let connection = db.lock()?;
    let Some(allowed) = connection.query_row(
        "SELECT p.read_enabled FROM workspaces w JOIN permissions p ON p.workspace_id=w.id WHERE w.id=?1",
        [id], |r| r.get::<_,bool>(0),
    ).optional().map_err(sql)? else { return Err("Workspace not found.".into()); };
    connection
        .execute(
            "INSERT INTO audit(workspace_id,operation,outcome) VALUES(?1,?2,'started')",
            params![id, action],
        )
        .map_err(sql)?;
    let audit_id = connection.last_insert_rowid();
    let journal = crate::journal::pending(
        &connection,
        Some(id),
        None,
        action,
        if allowed { "granted" } else { "denied" },
    )?;
    crate::journal::start(&connection, &journal)?;
    let result = (|| {
        if !allowed {
            return Err("Workspace read permission is disabled.".into());
        }
        let path = Path::new(path);
        if path
            .components()
            .any(|part| !matches!(part, Component::Normal(_) | Component::CurDir))
        {
            return Err("Only workspace-relative paths are allowed.".into());
        }
        let directory = crate::agent_workspace::access(&connection, id)?;
        operation(&directory.dir, path)
    })();
    let outcome = if result.is_ok() {
        "allowed"
    } else if !allowed {
        "denied"
    } else {
        "failed"
    };
    connection
        .execute(
            "UPDATE audit SET outcome=?1 WHERE id=?2",
            params![outcome, audit_id],
        )
        .map_err(sql)?;
    crate::journal::finish(
        &connection,
        &journal,
        if result.is_ok() {
            "completed"
        } else {
            "failed"
        },
        result.is_ok(),
        None,
    )?;
    result
}

pub fn entries(db: &Database, id: i64, path: &str) -> Result<Vec<Entry>> {
    scoped(db, id, path, "workspace.list", |directory, path| {
        let root = directory;
        let folder = if path == Path::new(".") || path.as_os_str().is_empty() {
            root.try_clone().map_err(|_| "Cannot list this folder.")?
        } else {
            crate::agent_workspace::ensure_visible(root, path, true)?;
            let (parent, name) = crate::agent_workspace::parent(root, path)?;
            if !parent
                .symlink_metadata(&name)
                .is_ok_and(|item| item.is_dir())
            {
                return Err("Only real workspace folders can be listed.".into());
            }
            parent
                .open_dir(&name)
                .map_err(|_| "Cannot list this folder.")?
        };
        let mut entries = Vec::new();
        for item in folder
            .entries()
            .map_err(|_| "Cannot list this folder.")?
            .take(500)
        {
            let item = item.map_err(|_| "Cannot inspect this entry.")?;
            let kind = item.file_type().map_err(|_| "Cannot inspect this entry.")?;
            if !(kind.is_dir() || kind.is_file()) {
                continue;
            }
            let leaf = item.file_name();
            let Some(name) = leaf.to_str() else {
                continue;
            };
            let relative = if path == Path::new(".") {
                Path::new(name).to_owned()
            } else {
                path.join(name)
            };
            if crate::agent_workspace::ensure_visible(root, &relative, kind.is_dir()).is_ok() {
                entries.push(Entry {
                    name: name.into(),
                    directory: kind.is_dir(),
                });
            }
        }
        entries.sort_by(|a, b| {
            b.directory
                .cmp(&a.directory)
                .then_with(|| a.name.cmp(&b.name))
        });
        Ok(entries)
    })
}

pub fn read(db: &Database, id: i64, path: &str) -> Result<String> {
    scoped(db, id, path, "workspace.read", |directory, path| {
        crate::agent_workspace::preview_text(
            directory,
            path.to_str()
                .ok_or("Use a UTF-8 workspace-relative path.")?,
        )
    })
}

#[derive(Clone, Debug, serde::Deserialize, PartialEq, Serialize)]
pub struct FileFingerprint {
    pub path: String,
    pub sha256: Option<String>,
}

#[derive(Clone, Debug, serde::Deserialize, PartialEq, Serialize)]
pub struct Fingerprint {
    pub available: bool,
    pub git_head: Option<String>,
    pub git_index: Option<String>,
    pub files: Vec<FileFingerprint>,
}

pub fn fingerprint(db: &rusqlite::Connection, scope: i64, paths: &[String]) -> Result<Fingerprint> {
    let root = db.query_row(
        "SELECT root FROM workspaces w JOIN permissions p ON p.workspace_id=w.id WHERE w.id=?1 AND p.read_enabled=1",
        [scope],|r|r.get::<_,String>(0)).optional().map_err(sql)?;
    let directory = root.and_then(|root| {
        let path = Path::new(&root);
        (path.canonicalize().ok().as_deref() == Some(path))
            .then(|| Dir::open_ambient_dir(path, ambient_authority()).ok())
            .flatten()
    });
    let Some(directory) = directory else {
        db.execute("INSERT INTO audit(workspace_id,operation,outcome) VALUES(?1,'workspace.fingerprint','unavailable')",[scope]).map_err(sql)?;
        return Ok(Fingerprint {
            available: false,
            git_head: None,
            git_index: None,
            files: Vec::new(),
        });
    };
    let mut paths = paths.to_vec();
    paths.sort_unstable();
    paths.dedup();
    let files = paths
        .into_iter()
        .map(|path| {
            let sha256 = read_fingerprint_file(&directory, &path, 8 * 1024 * 1024)
                .map(crate::integrity::digest);
            FileFingerprint { path, sha256 }
        })
        .collect();
    let git_head = read_fingerprint_file(&directory, ".git/HEAD", 4096).map(|mut bytes| {
        if let Some(reference) = std::str::from_utf8(&bytes)
            .ok()
            .and_then(|head| head.trim().strip_prefix("ref: refs/"))
        {
            let path = format!(".git/refs/{reference}");
            if let Some(commit) = read_fingerprint_file(&directory, &path, 4096)
                .or_else(|| read_fingerprint_file(&directory, ".git/packed-refs", 2 * 1024 * 1024))
            {
                bytes.extend_from_slice(&commit);
            }
        }
        crate::integrity::digest(bytes)
    });
    let git_index = read_fingerprint_file(&directory, ".git/index", 8 * 1024 * 1024)
        .map(crate::integrity::digest);
    db.execute("INSERT INTO audit(workspace_id,operation,outcome) VALUES(?1,'workspace.fingerprint','allowed')",[scope]).map_err(sql)?;
    Ok(Fingerprint {
        available: true,
        git_head,
        git_index,
        files,
    })
}

fn read_fingerprint_file(directory: &Dir, path: &str, max: u64) -> Option<Vec<u8>> {
    let path = Path::new(path);
    if !path
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
        || !directory.symlink_metadata(path).ok()?.is_file()
    {
        return None;
    }
    let file = directory.open(path).ok()?;
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > max {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(max + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= max).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    #[test]
    fn preview_uses_workspace_exclusions_and_rejects_linked_files() {
        let temp = tempfile::tempdir().unwrap();
        let project = temp.path().join("project");
        std::fs::create_dir(&project).unwrap();
        std::fs::write(project.join("normal.txt"), "fixture").unwrap();
        std::fs::write(project.join("ignored.txt"), "fixture").unwrap();
        std::fs::write(project.join(".gitignore"), "ignored.txt\n").unwrap();
        std::fs::write(project.join(".env"), "fixture").unwrap();
        std::fs::write(temp.path().join("outside.txt"), "fictional").unwrap();
        std::fs::hard_link(temp.path().join("outside.txt"), project.join("linked.txt")).unwrap();
        let db = Database::open(Path::new(":memory:")).unwrap();
        let id = register(&db, project.to_str().unwrap()).unwrap();
        grant(&db, id, true).unwrap();
        assert_eq!(read(&db, id, "normal.txt").unwrap(), "fixture");
        assert!(!entries(&db, id, ".")
            .unwrap()
            .iter()
            .any(|entry| entry.name == "ignored.txt" || entry.name == ".env"));
        for path in ["ignored.txt", ".env", "linked.txt", "../outside.txt"] {
            assert!(read(&db, id, path).is_err(), "{path}");
        }
    }

    #[test]
    fn denies_unapproved_traversal_and_revoked_access() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("readme"), "example").unwrap();
        let db = Database::open(Path::new(":memory:")).unwrap();
        let id = register(&db, folder.path().to_str().unwrap()).unwrap();
        assert!(read(&db, id, "readme").is_err());
        grant(&db, id, true).unwrap();
        assert_eq!(read(&db, id, "readme").unwrap(), "example");
        assert!(read(&db, id, "../readme").is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/etc", folder.path().join("escape")).unwrap();
            assert!(read(&db, id, "escape/hosts").is_err());
        }
        grant(&db, id, false).unwrap();
        assert!(read(&db, id, "readme").is_err());
        assert!(audit(&db)
            .unwrap()
            .iter()
            .any(|item| item.outcome == "denied"));
    }
}
