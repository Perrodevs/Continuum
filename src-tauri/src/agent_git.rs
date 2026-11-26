use crate::{agent_workspace as workspace, db::Result};
use cap_std::fs::Dir;
use serde_json::{json, Value};
use sha1::{Digest, Sha1};
use std::{collections::BTreeMap, io::Read, path::Path};

const LIMIT: usize = 4 * 1024 * 1024;

fn git(root: &Dir) -> Option<Dir> {
    root.symlink_metadata(".git")
        .ok()
        .filter(|info| info.is_dir())?;
    root.open_dir(".git").ok()
}

fn binary(dir: &Dir, path: &Path, limit: usize) -> Option<Vec<u8>> {
    let (parent, name) = workspace::parent(dir, path).ok()?;
    let info = parent.symlink_metadata(&name).ok()?;
    if !info.is_file() || info.len() > limit as u64 {
        return None;
    }
    let file = workspace::open_read(&parent, &name).ok()?;
    if !file.metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() <= limit).then_some(bytes)
}

fn index(dir: &Dir) -> Option<BTreeMap<String, String>> {
    if dir
        .symlink_metadata("index")
        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
    {
        return Some(BTreeMap::new());
    }
    let bytes = binary(dir, Path::new("index"), LIMIT)?;
    parse_index(&bytes)
}

fn parse_index(bytes: &[u8]) -> Option<BTreeMap<String, String>> {
    if bytes.len() < 32 || bytes.get(..4)? != b"DIRC" || bytes.get(4..8)? != [0, 0, 0, 2] {
        return None;
    }
    let end = bytes.len() - 20;
    let digest = Sha1::digest(&bytes[..end]);
    if digest[..] != bytes[end..] {
        return None;
    }
    let n = u32::from_be_bytes(bytes[8..12].try_into().ok()?) as usize;
    if n > 20_000 {
        return None;
    }
    let mut result = BTreeMap::new();
    let mut start = 12;
    for _ in 0..n {
        let header = bytes.get(start..start + 62)?;
        let flags = u16::from_be_bytes(header[60..62].try_into().ok()?);
        if flags & 0x4000 != 0 {
            return None;
        }
        let rest = bytes.get(start + 62..end)?;
        let length = rest.iter().position(|byte| *byte == 0)?;
        let name = std::str::from_utf8(&rest[..length]).ok()?;
        let mode = u32::from_be_bytes(header[24..28].try_into().ok()?);
        let hash = header[40..60]
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        if mode & 0xf000 == 0x8000 && flags & 0x3000 == 0 && workspace::validate_path(name).is_ok()
        {
            result.insert(name.to_owned(), hash);
        }
        start += (62 + length + 1).next_multiple_of(8);
    }
    if start > end {
        return None;
    }
    // A split index has a required lower-case link extension and an external baseline.
    if bytes[start..end].windows(4).any(|part| part == b"link") {
        return None;
    }
    Some(result)
}

fn object(dir: &Dir, id: &str, kind: &str) -> Option<Vec<u8>> {
    if id.len() != 40 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let path = format!("objects/{}/{}", &id[..2], &id[2..]);
    let bytes = binary(dir, Path::new(&path), LIMIT)?;
    let mut expanded = Vec::new();
    flate2::read::ZlibDecoder::new(bytes.as_slice())
        .take(LIMIT as u64 + 1)
        .read_to_end(&mut expanded)
        .ok()?;
    if expanded.len() > LIMIT || format!("{:x}", Sha1::digest(&expanded)) != id {
        return None;
    }
    let divider = expanded.iter().position(|b| *b == 0)?;
    let header = std::str::from_utf8(&expanded[..divider]).ok()?;
    let (actual, size) = header.split_once(' ')?;
    if actual != kind || size.parse::<usize>().ok()? != expanded.len() - divider - 1 {
        return None;
    }
    Some(expanded.split_off(divider + 1))
}

fn head_tree(dir: &Dir, root: &Dir, head: &str) -> Option<BTreeMap<String, String>> {
    let raw = object(dir, head, "commit")?;
    let header = std::str::from_utf8(raw.split(|&byte| byte == b'\n').next()?).ok()?;
    let mut pending = vec![(String::new(), header.strip_prefix("tree ")?.to_owned())];
    let mut files = BTreeMap::new();
    let mut remaining = 1_500u32;
    let mut expanded = 0usize;
    while let Some((parent, oid)) = pending.pop() {
        let bytes = object(dir, &oid, "tree")?;
        expanded += bytes.len();
        if expanded > LIMIT || parent.matches('/').count() > 12 {
            return None;
        }
        let mut cursor = bytes.as_slice();
        while !cursor.is_empty() {
            remaining = remaining.checked_sub(1)?;
            let space = cursor.iter().position(|&byte| byte == b' ')?;
            let nul = cursor[space + 1..].iter().position(|&byte| byte == 0)? + space + 1;
            let mode = std::str::from_utf8(&cursor[..space]).ok()?;
            let name = std::str::from_utf8(&cursor[space + 1..nul]).ok()?;
            let id = cursor.get(nul + 1..nul + 21)?;
            cursor = &cursor[nul + 21..];
            if name.contains('/') {
                return None;
            }
            let path = if parent.is_empty() {
                name.to_owned()
            } else {
                format!("{parent}/{name}")
            };
            let directory = mode == "40000";
            if workspace::validate_path(&path).is_err()
                || workspace::ensure_visible(root, Path::new(&path), directory).is_err()
            {
                continue;
            }
            let hash = id
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            if directory {
                pending.push((path, hash));
            } else if matches!(mode, "100644" | "100755") {
                files.insert(path, hash);
            }
        }
    }
    Some(files)
}

pub fn status(root: &Dir) -> Result<Value> {
    let mut output = workspace::git_metadata(root);
    let Some(dir) = git(root) else {
        return Ok(output);
    };
    let Some(tracked) = index(&dir) else {
        output["working_tree"] = json!("Index format or scope unsupported");
        return Ok(output);
    };
    let entries = workspace::index(root)?;
    let mut modified = Vec::new();
    let mut untracked = Vec::new();
    for entry in entries.iter().filter(|item| !item.directory).take(350) {
        let Some(baseline) = tracked.get(&entry.path) else {
            untracked.push(&entry.path);
            continue;
        };
        if let Ok(Some(raw)) = workspace::text(root, &entry.path) {
            let mut sha = Sha1::new();
            sha.update(format!("blob {}\0", raw.len()));
            sha.update(raw.as_bytes());
            if format!("{:x}", sha.finalize()) != *baseline {
                modified.push(&entry.path);
            }
        }
    }
    let mut commits = Vec::new();
    let mut next = output["head"].as_str().map(str::to_owned);
    for _ in 0..6 {
        let Some(id) = next else {
            break;
        };
        let Some(commit) = object(&dir, &id, "commit").and_then(|raw| String::from_utf8(raw).ok())
        else {
            break;
        };
        let Some((headers, message)) = commit.split_once("\n\n") else {
            break;
        };
        let title = message
            .lines()
            .next()
            .unwrap_or("")
            .chars()
            .take(180)
            .collect::<String>();
        commits.push(
            json!({"id":id,"summary":if workspace::sensitive(&title){"[redacted]"}else{&title}}),
        );
        next = headers
            .lines()
            .find_map(|line| line.strip_prefix("parent ").map(str::to_owned));
    }
    let staged = output["head"]
        .as_str()
        .and_then(|id| head_tree(&dir, root, id))
        .map(|baseline| {
            let added_or_modified: Vec<_> = tracked
                .iter()
                .filter(|(path, oid)| {
                    workspace::ensure_visible(root, Path::new(path), false).is_ok()
                        && baseline.get(*path) != Some(*oid)
                })
                .map(|(path, _)| path)
                .collect();
            let removed: Vec<_> = baseline
                .keys()
                .filter(|path| !tracked.contains_key(*path))
                .collect();
            json!({"added_or_modified":added_or_modified,"removed":removed})
        });
    let missing: Vec<_> = tracked
        .keys()
        .take(350)
        .filter(|path| {
            let Ok(scoped) = workspace::validate_path(path) else {
                return false;
            };
            workspace::ensure_visible(root, scoped, false).is_ok()
                && workspace::parent(root, scoped)
                    .ok()
                    .is_some_and(|(dir, name)| {
                        dir.symlink_metadata(name)
                            .is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound)
                    })
        })
        .collect();
    output["modified"] = json!(modified);
    output["missing_visible_files"] = json!(missing);
    output["staged_content_changes"] = json!(staged);
    output["untracked"] = json!(untracked);
    output["recent_loose_commits"] = json!(commits);
    output["working_tree"] =
        json!("Visible files compared with index; staged content requires a readable loose HEAD tree; mode changes and filters are excluded");
    Ok(output)
}

pub fn diff(root: &Dir, path: &str) -> Result<Value> {
    let current = workspace::text(root, path)?.ok_or("File not found.")?;
    let dir = git(root).ok_or("Repository metadata is unavailable.")?;
    let index = index(&dir).ok_or("Git index format is unsupported.")?;
    let previous = if let Some(id) = index.get(path) {
        object(&dir, id, "blob")
            .filter(|bytes| bytes.len() <= workspace::MAX_FILE)
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .filter(|text| !workspace::sensitive(text))
            .ok_or("Indexed contents are packed, sensitive, or unavailable.")?
    } else {
        String::new()
    };
    let diff = similar::TextDiff::configure()
        .timeout(std::time::Duration::from_millis(250))
        .diff_lines(&previous, &current)
        .unified_diff()
        .header(
            if index.contains_key(path) {
                path
            } else {
                "/dev/null"
            },
            path,
        )
        .to_string();
    Ok(json!({"diff":diff,"baseline":"git_index"}))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn put_object(git: &Path, bytes: &[u8]) -> String {
        use std::io::Write;
        let id = format!("{:x}", Sha1::digest(bytes));
        let folder = git.join("objects").join(&id[..2]);
        std::fs::create_dir_all(&folder).unwrap();
        let mut encoded = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        encoded.write_all(bytes).unwrap();
        std::fs::write(folder.join(&id[2..]), encoded.finish().unwrap()).unwrap();
        id
    }

    #[test]
    fn reports_visible_changes_and_diff_without_git_process() {
        let temp = tempfile::tempdir().unwrap();
        let root = Dir::open_ambient_dir(temp.path(), cap_std::ambient_authority()).unwrap();
        let git = temp.path().join(".git");
        std::fs::create_dir_all(git.join("objects")).unwrap();
        let original = "value = 1\n";
        let blob = format!("blob {}\0{}", original.len(), original);
        let hash = Sha1::digest(blob.as_bytes());
        put_object(&git, blob.as_bytes());
        let mut tree = b"100644 calc.py\0".to_vec();
        tree.extend([0x11; 20]);
        let mut raw_tree = format!("tree {}\0", tree.len()).into_bytes();
        raw_tree.extend(tree);
        let tree_id = put_object(&git, &raw_tree);
        let commit = format!("tree {tree_id}\n\nFixture commit\n");
        let raw_commit = format!("commit {}\0{commit}", commit.len());
        let head = put_object(&git, raw_commit.as_bytes());
        std::fs::create_dir_all(git.join("refs/heads")).unwrap();
        std::fs::write(git.join("refs/heads/main"), head).unwrap();
        let mut index = b"DIRC\0\0\0\x02\0\0\0\x01".to_vec();
        let mut header = [0u8; 62];
        header[24..28].copy_from_slice(&0o100644u32.to_be_bytes());
        header[40..60].copy_from_slice(&hash);
        index.extend(header);
        index.extend(b"calc.py\0\0\0");
        index.extend(Sha1::digest(&index));
        std::fs::write(git.join("index"), index).unwrap();
        std::fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(temp.path().join("calc.py"), "value = 2\n").unwrap();
        std::fs::write(temp.path().join("new.py"), "value = 3\n").unwrap();
        let data = status(&root).unwrap();
        assert_eq!(data["branch"], "main");
        assert_eq!(data["modified"], json!(["calc.py"]));
        assert_eq!(data["untracked"], json!(["new.py"]));
        assert_eq!(
            data["staged_content_changes"]["added_or_modified"],
            json!(["calc.py"])
        );
        assert!(diff(&root, "calc.py").unwrap()["diff"]
            .as_str()
            .unwrap()
            .contains("+value = 2"));
    }
}
