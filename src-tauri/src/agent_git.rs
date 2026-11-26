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
    output["modified"] = json!(modified);
    output["untracked"] = json!(untracked);
    output["recent_loose_commits"] = json!(commits);
    output["working_tree"] =
        json!("Visible files compared with index; staged state and filters are not evaluated");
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
    #[test]
    fn reports_visible_changes_and_diff_without_git_process() {
        let temp = tempfile::tempdir().unwrap();
        let root = Dir::open_ambient_dir(temp.path(), cap_std::ambient_authority()).unwrap();
        let git = temp.path().join(".git");
        std::fs::create_dir_all(git.join("objects")).unwrap();
        let original = "value = 1\n";
        let blob = format!("blob {}\0{}", original.len(), original);
        let hash = Sha1::digest(blob.as_bytes());
        let id = format!("{hash:x}");
        std::fs::create_dir(git.join("objects").join(&id[..2])).unwrap();
        use std::io::Write;
        let mut encoded = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
        encoded.write_all(blob.as_bytes()).unwrap();
        std::fs::write(
            git.join("objects").join(&id[..2]).join(&id[2..]),
            encoded.finish().unwrap(),
        )
        .unwrap();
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
        assert!(diff(&root, "calc.py").unwrap()["diff"]
            .as_str()
            .unwrap()
            .contains("+value = 2"));
    }
}
