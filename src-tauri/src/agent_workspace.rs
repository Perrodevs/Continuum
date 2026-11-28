use crate::db::{sql, Result};
use cap_std::{
    ambient_authority,
    fs::{Dir, Metadata, OpenOptions},
};
use ignore::gitignore::GitignoreBuilder;
use rusqlite::Connection;
use serde::Serialize;
use std::{
    io::{Read, Write},
    path::{Component, Path, PathBuf},
};

pub const MAX_FILE: usize = 96 * 1024;
const MAX_ENTRIES: usize = 1_500;

pub struct Access {
    pub dir: Dir,
    pub identity: String,
    pub write: bool,
}

pub fn access(db: &Connection, id: i64) -> Result<Access> {
    let (root, read, write): (String, bool, bool) = db
        .query_row(
            "SELECT w.root,p.read_enabled,p.agent_write FROM workspaces w
        JOIN permissions p ON w.id=p.workspace_id WHERE w.id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(sql)?;
    if !read {
        return Err("Workspace read permission is disabled.".into());
    }
    let path = Path::new(&root);
    if path.canonicalize().ok().as_deref() != Some(path) {
        return Err("Workspace root moved or contains a symbolic link.".into());
    }
    if std::env::var_os("HOME").is_some_and(|home| Path::new(&home).starts_with(path)) {
        return Err("Register a project folder below the home directory.".into());
    }
    let dir =
        Dir::open_ambient_dir(path, ambient_authority()).map_err(|_| "Workspace unavailable.")?;
    let info = dir
        .dir_metadata()
        .map_err(|_| "Cannot verify workspace identity.")?;
    #[cfg(unix)]
    let identity = {
        use cap_std::fs::MetadataExt;
        use std::os::unix::fs::MetadataExt as _;
        let observed =
            std::fs::symlink_metadata(path).map_err(|_| "Workspace moved while opening.")?;
        if path.canonicalize().ok().as_deref() != Some(path)
            || !observed.is_dir()
            || (observed.dev(), observed.ino()) != (info.dev(), info.ino())
        {
            return Err("Workspace changed while opening.".into());
        }
        format!("{}:{}:{}", root, info.dev(), info.ino())
    };
    #[cfg(not(unix))]
    let identity = {
        let _ = info;
        root
    };
    Ok(Access {
        dir,
        identity,
        write: write && cfg!(unix),
    })
}

fn allowed_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let compact: String = name.chars().filter(char::is_ascii_alphanumeric).collect();
    !name.starts_with('.')
        && !sensitive(&name)
        && !matches!(
            name.as_str(),
            "node_modules"
                | "target"
                | "dist"
                | "build"
                | "venv"
                | "env"
                | "vendor"
                | "__pycache__"
                | "deriveddata"
        )
        && !["secret", "credential", "password", "id_rsa", "id_ed25519"]
            .iter()
            .any(|term| name.contains(term))
        && !matches!(
            name.as_str(),
            "auth.json" | "key.json" | "keys.json" | "env.json" | "config.env"
        )
        && ![
            "netrc",
            "npmrc",
            "htpasswd",
            "keychain",
            "keystore",
            "kubeconfig",
            "tfstate",
        ]
        .iter()
        .any(|term| name.contains(term))
        && ![
            "apikey",
            "accesskey",
            "privatekey",
            "accesstoken",
            "refreshtoken",
            "authtoken",
            "oauthtoken",
            "serviceaccount",
        ]
        .iter()
        .any(|term| compact.contains(term))
        && (!name.contains("token")
            || name.rsplit_once('.').is_some_and(|(stem, ext)| {
                !matches!(stem, "token" | "tokens" | "oauth-token" | "oauth_token")
                    && matches!(
                        ext,
                        "ts" | "tsx"
                            | "mts"
                            | "cts"
                            | "js"
                            | "jsx"
                            | "mjs"
                            | "cjs"
                            | "rs"
                            | "py"
                            | "go"
                            | "java"
                            | "swift"
                    )
            }))
        && ![
            ".pem",
            ".key",
            ".jks",
            ".kdbx",
            ".pfx",
            ".p12",
            ".sqlite",
            ".sqlite3",
            ".sqlite3-wal",
            ".sqlite3-shm",
            ".db",
            ".gguf",
            ".safetensors",
            ".onnx",
        ]
        .iter()
        .any(|ext| name.ends_with(ext))
}

pub fn validate_path(path: &str) -> Result<&Path> {
    if path.is_empty()
        || path.len() > 320
        || path.contains(['\\', ':', '\0'])
        || path.split('/').count() > 12
        || path
            .split('/')
            .any(|part| matches!(part, "" | "." | "..") || part.chars().any(char::is_control))
        || !Path::new(path)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err("Use a normalized workspace-relative path without absolute roots, dot components, or traversal.".into());
    }
    if !path.split('/').all(allowed_name) {
        return Err("Path is excluded by workspace policy. Choose a visible source path outside credential, private, and generated locations.".into());
    }
    Ok(Path::new(path))
}

pub fn sensitive(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    [
        "-----begin private key",
        "-----begin rsa private key",
        "-----begin openssh private key",
        "-----begin ec private key",
        "ghp_",
        "github_pat_",
        "xoxb-",
        "sk-proj-",
        "aws_secret_access_key",
        "bearer ",
    ]
    .iter()
    .any(|pattern| lower.contains(pattern))
}

pub fn parent(root: &Dir, path: &Path) -> Result<(Dir, PathBuf)> {
    let name = path.file_name().ok_or("Missing file name.")?;
    let mut dir = root.try_clone().map_err(|_| "Cannot access workspace.")?;
    for component in path.parent().into_iter().flat_map(Path::components) {
        let part = Path::new(component.as_os_str());
        if !dir
            .symlink_metadata(part)
            .is_ok_and(|info| info.is_dir() && !info.file_type().is_symlink())
        {
            return Err("Parent must be a real, existing directory.".into());
        }
        dir = dir
            .open_dir(part)
            .map_err(|_| "Cannot access workspace parent.")?;
    }
    Ok((dir, name.into()))
}

pub fn open_read(dir: &Dir, name: &Path) -> std::io::Result<cap_std::fs::File> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use cap_std::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    dir.open_with(name, &options)
}

fn checked_text(dir: &Dir, name: &Path) -> Result<Option<(String, Metadata)>> {
    checked_text_limit(dir, name, MAX_FILE)
}

fn checked_text_limit(dir: &Dir, name: &Path, max: usize) -> Result<Option<(String, Metadata)>> {
    let info = match dir.symlink_metadata(name) {
        Ok(info) => info,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err("Cannot inspect workspace file.".into()),
    };
    if !info.is_file() || info.len() > max as u64 {
        return Err(format!(
            "Expected a regular workspace text file up to {} KiB.",
            max / 1024
        ));
    }
    let file = open_read(dir, name).map_err(|_| "Cannot open workspace file.")?;
    let info = file
        .metadata()
        .map_err(|_| "Cannot verify workspace file.")?;
    if !info.is_file() {
        return Err("Expected a regular workspace text file.".into());
    }
    #[cfg(unix)]
    {
        use cap_std::fs::MetadataExt;
        if info.nlink() != 1 {
            return Err("Shared hard-linked files are outside the Agent scope.".into());
        }
    }
    let mut bytes = Vec::new();
    file.take(max as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Cannot read workspace file.")?;
    if bytes.len() > max || bytes.contains(&0) {
        return Err("Expected bounded UTF-8 text.".into());
    }
    let text = String::from_utf8(bytes).map_err(|_| "Expected UTF-8 text.")?;
    if sensitive(&text) {
        return Err("File contents match a sensitive-data pattern.".into());
    }
    Ok(Some((text, info)))
}

pub fn text(root: &Dir, path: &str) -> Result<Option<String>> {
    let path = validate_path(path)?;
    ensure_visible(root, path, false)?;
    let (dir, name) = parent(root, path)?;
    Ok(checked_text(&dir, &name)?.map(|(text, _)| text))
}

pub fn preview_text(root: &Dir, path: &str) -> Result<String> {
    let path = validate_path(path)?;
    ensure_visible(root, path, false)?;
    let (dir, name) = parent(root, path)?;
    checked_text_limit(&dir, &name, 256 * 1024)?
        .map(|(text, _)| text)
        .ok_or_else(|| "This workspace file no longer exists.".into())
}

fn read_rules(dir: &Dir, name: &str) -> ignore::gitignore::Gitignore {
    let mut builder = GitignoreBuilder::new("");
    if let Ok(Some((body, _))) = checked_text(dir, Path::new(name)) {
        for line in body.lines().take(1500) {
            let _ = builder.add_line(None, line);
        }
    }
    builder
        .build()
        .unwrap_or_else(|_| ignore::gitignore::Gitignore::empty())
}

pub fn ensure_visible(root: &Dir, path: &Path, is_dir: bool) -> Result<()> {
    validate_path(
        path.to_str()
            .ok_or("Use a UTF-8 workspace-relative path.")?,
    )?;

    let exclusions = read_rules(root, ".continuumignore");
    if exclusions
        .matched_path_or_any_parents(path, is_dir)
        .is_ignore()
    {
        return Err("Path is excluded by .continuumignore.".into());
    }
    let mut dir = root.try_clone().map_err(|_| "Workspace unavailable.")?;
    let mut remaining = path;
    for segment in path.components() {
        if read_rules(&dir, ".gitignore")
            .matched_path_or_any_parents(remaining, is_dir)
            .is_ignore()
        {
            return Err("Path is excluded by a workspace .gitignore.".into());
        }
        let part = Path::new(segment.as_os_str());
        remaining = remaining
            .strip_prefix(part)
            .map_err(|_| "Invalid relative path.")?;
        if remaining.as_os_str().is_empty() {
            break;
        }
        if !dir.symlink_metadata(part).is_ok_and(|info| info.is_dir()) {
            return Err("Parent must be a real, existing directory.".into());
        }
        dir = dir
            .open_dir(part)
            .map_err(|_| "Cannot access workspace parent.")?;
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Entry {
    pub path: String,
    pub directory: bool,
    pub bytes: u64,
}

pub fn index(root: &Dir) -> Result<Vec<Entry>> {
    let mut out = Vec::new();
    let mut examined = 0;
    walk(root, root, Path::new(""), &mut out, &mut examined)?;
    out.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(out)
}

fn walk(
    root: &Dir,
    dir: &Dir,
    base: &Path,
    out: &mut Vec<Entry>,
    examined: &mut usize,
) -> Result<()> {
    if base.components().count() >= 5 {
        return Ok(());
    }
    for item in dir
        .entries()
        .map_err(|_| "Cannot list workspace.")?
        .flatten()
    {
        if *examined >= MAX_ENTRIES {
            break;
        }
        *examined += 1;
        let name = item.file_name();
        if !name.to_str().is_some_and(allowed_name) {
            continue;
        }
        let path = base.join(&name);
        let Some(name) = path.to_str() else {
            continue;
        };
        if validate_path(name).is_err() {
            continue;
        }
        let Ok(info) = dir.symlink_metadata(name_for_path(&path)) else {
            continue;
        };
        if !(info.is_dir() || info.is_file()) || ensure_visible(root, &path, info.is_dir()).is_err()
        {
            continue;
        }
        out.push(Entry {
            path: name.into(),
            directory: info.is_dir(),
            bytes: info.len(),
        });
        if info.is_dir() {
            if let Ok(child) = dir.open_dir(name_for_path(&path)) {
                walk(root, &child, &path, out, examined)?;
            }
        }
    }
    Ok(())
}

fn name_for_path(path: &Path) -> PathBuf {
    path.file_name().map(PathBuf::from).unwrap_or_default()
}

pub fn git_metadata(root: &Dir) -> serde_json::Value {
    let git = Path::new(".git");
    if !root.symlink_metadata(git).is_ok_and(|info| info.is_dir()) {
        return serde_json::json!({"repository":false});
    }
    let Ok(dir) = root.open_dir(git) else {
        return serde_json::json!({"repository":false});
    };
    let head = checked_text(&dir, Path::new("HEAD"))
        .ok()
        .flatten()
        .map(|(head, _)| head);
    let branch = head
        .as_deref()
        .and_then(|head| head.trim().strip_prefix("ref: refs/heads/"));
    let commit = if let Some(branch) = branch.filter(|branch| validate_path(branch).is_ok()) {
        let fixed = format!("refs/heads/{branch}");
        let commit = parent(&dir, Path::new(&fixed))
            .ok()
            .and_then(|(parent, name)| {
                checked_text(&parent, &name)
                    .ok()
                    .flatten()
                    .map(|(id, _)| id)
            });
        commit.or_else(|| {
            checked_text(&dir, Path::new("packed-refs"))
                .ok()
                .flatten()
                .and_then(|(packed, _)| {
                    packed.lines().find_map(|line| {
                        line.split_once(' ')
                            .filter(|(_, name)| *name == fixed)
                            .map(|(hash, _)| hash.to_owned())
                    })
                })
        })
    } else {
        head.clone()
    };
    let commit = commit.as_deref().map(str::trim).filter(|id| {
        matches!(id.len(), 40 | 64) && id.bytes().all(|byte| byte.is_ascii_hexdigit())
    });
    serde_json::json!({"repository":true,"branch":branch.filter(|branch|branch.len()<=240 && !sensitive(branch)),"head":commit})
}

fn file_matches(dir: &Dir, name: &Path, expected: Option<&str>) -> Result<Option<Metadata>> {
    let current = checked_text(dir, name)?;
    if current
        .as_ref()
        .map(|(text, _)| crate::integrity::digest(text))
        .as_deref()
        != expected
    {
        return Err("Workspace contents changed since preview.".into());
    }
    Ok(current.map(|(_, metadata)| metadata))
}

pub struct Staged {
    dir: Dir,
    name: PathBuf,
    temporary: PathBuf,
}

impl Staged {
    pub fn publish(&self, before: Option<&str>, after: &str) -> Result<String> {
        file_matches(&self.dir, &self.name, before)?;
        file_matches(&self.dir, &self.temporary, Some(after))?;
        if before.is_none() {
            self.dir
                .hard_link(&self.temporary, &self.dir, &self.name)
                .map_err(|_| "File already exists or exclusive publication failed.")?;
            self.dir
                .remove_file(&self.temporary)
                .map_err(|_| "Cannot unlink the temporary file after publication.")?;
        } else {
            self.dir
                .rename(&self.temporary, &self.dir, &self.name)
                .map_err(|_| "Cannot replace workspace file.")?;
        }
        self.dir
            .open(".")
            .and_then(|dir| dir.sync_all())
            .map_err(|_| "Cannot flush the published directory entry.")?;
        file_matches(&self.dir, &self.name, Some(after))?;
        Ok(after.to_owned())
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        let _ = self.dir.remove_file(&self.temporary);
    }
}

fn staging_name(id: uuid::Uuid) -> PathBuf {
    format!(".continuum-agent-{id}.tmp").into()
}

pub fn stage(
    root: &Dir,
    path: &str,
    before: Option<&str>,
    after: &str,
    stage_id: uuid::Uuid,
) -> Result<Staged> {
    if after.len() > MAX_FILE || after.contains('\0') || sensitive(after) {
        return Err("Proposed text failed size or sensitive-content validation.".into());
    }
    let path = validate_path(path)?;
    ensure_visible(root, path, false)?;
    let (dir, name) = parent(root, path)?;
    let original = file_matches(&dir, &name, before)?;
    let temporary = staging_name(stage_id);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use cap_std::fs::{MetadataExt, OpenOptionsExt};
        options.mode(original.as_ref().map_or(0o644, |info| info.mode() & 0o777));
    }
    #[cfg(not(unix))]
    let _ = original;
    let mut file = dir
        .open_with(&temporary, &options)
        .map_err(|_| "Cannot stage workspace file.")?;
    let staged = Staged {
        dir,
        name,
        temporary,
    };
    file.write_all(after.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|_| "Cannot flush proposed contents.")?;
    staged
        .dir
        .open(".")
        .and_then(|dir| dir.sync_all())
        .map_err(|_| "Cannot flush the staged directory entry.")?;
    Ok(staged)
}

pub fn apply_text(root: &Dir, path: &str, before: Option<&str>, after: &str) -> Result<String> {
    stage(root, path, before, after, uuid::Uuid::new_v4())?
        .publish(before, &crate::integrity::digest(after))
}

pub fn create_directory(root: &Dir, path: &str) -> Result<()> {
    let path = validate_path(path)?;
    ensure_visible(root, path, true)?;
    let (dir, name) = parent(root, path)?;
    dir.create_dir(&name)
        .map_err(|_| "Cannot create directory exclusively.")?;
    if !dir.symlink_metadata(&name).is_ok_and(|info| info.is_dir()) {
        return Err("Created directory could not be verified.".into());
    }
    Ok(())
}

#[cfg(test)]
mod path_tests {
    use super::*;

    #[test]
    fn source_names_are_distinct_from_credential_paths() {
        for path in [
            "tests/token-label.test.mts",
            "src/auth.ts",
            "src/key-format.rs",
            "src/tokenizer.rs",
        ] {
            assert!(validate_path(path).is_ok(), "{path}");
        }
        for path in [
            "tokens.txt",
            "token.ts",
            "access_token.ts",
            "accessToken.ts",
            "apiKey.ts",
            "auth.json",
            "credentials.ts",
            "app.env/.env.local",
            ".git/config",
            "src/private-key.ts",
            "src/service-account.json",
            "home/ssh.pem",
            "node_modules/x.ts",
            "/src/main.ts",
            "a/../private.ts",
            "a/./file.ts",
            "a//file.ts",
        ] {
            assert!(validate_path(path).is_err(), "{path}");
        }
    }
}
