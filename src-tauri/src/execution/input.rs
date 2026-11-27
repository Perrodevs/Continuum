use super::Command;
use crate::{agent_workspace as workspace, db::Result, integrity::digest};
use cap_std::fs::Dir;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::Path};
use unicode_normalization::UnicodeNormalization;

const MAX_FILES: usize = 64;
const MAX_TOTAL: usize = 512 * 1024;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct File {
    pub(crate) path: String,
    bytes: usize,
    pub(crate) sha256: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Manifest {
    pub fingerprint: String,
    pub files: Vec<File>,
    pub total_bytes: usize,
}

pub fn prepare(
    root: &Dir,
    command: &Command,
    proposal_digest: &str,
    paths: Vec<String>,
) -> Result<Manifest> {
    Ok(capture(root, command, proposal_digest, paths)?.manifest)
}

#[derive(Clone)]
pub struct Captured {
    pub manifest: Manifest,
    content: Vec<String>,
}

impl Captured {
    pub fn files(&self) -> impl Iterator<Item = (&str, &str)> {
        self.manifest
            .files
            .iter()
            .zip(&self.content)
            .map(|(file, body)| (file.path.as_str(), body.as_str()))
    }

    #[cfg(test)]
    pub(crate) fn save_calculator_fixture(&self, directory: &Path) -> Result<()> {
        use std::io::Write;
        let expected = ["calculator.py", "test_calculator.py"];
        if !self.verify()
            || !self
                .manifest
                .files
                .iter()
                .map(|file| file.path.as_str())
                .eq(expected)
        {
            return Err("Expected exactly the two calculator fixtures.".into());
        }
        for (file, body) in self.manifest.files.iter().zip(&self.content) {
            std::fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(directory.join(&file.path))
                .and_then(|mut file| file.write_all(body.as_bytes()))
                .map_err(|_| "Cannot write the disposable calculator fixture.")?;
        }
        let json = serde_json::to_vec(&self.manifest)
            .map_err(|_| "Cannot serialize the fixture manifest.")?;
        std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(directory.join("manifest.json"))
            .and_then(|mut file| file.write_all(&json))
            .map_err(|_| "Cannot write the disposable fixture manifest.")?;
        Ok(())
    }

    pub fn verify(&self) -> bool {
        self.manifest.files.len() == self.content.len()
            && self
                .manifest
                .files
                .iter()
                .zip(&self.content)
                .all(|(file, text)| file.bytes == text.len() && file.sha256 == digest(text))
    }
}

pub fn capture(
    root: &Dir,
    command: &Command,
    proposal_digest: &str,
    mut paths: Vec<String>,
) -> Result<Captured> {
    command.validate(root)?;
    if !(1..=MAX_FILES).contains(&paths.len()) {
        return Err("Select 1 to 64 explicit workspace input files.".into());
    }
    paths.sort_unstable();
    let mut aliases = HashSet::new();
    let mut files = Vec::with_capacity(paths.len());
    let mut total_bytes = 0;
    let mut contents = Vec::with_capacity(paths.len());
    let cwd = Path::new(&command.working_directory);
    let mut includes_cwd = cwd == Path::new(".");
    for path in paths {
        let relative = workspace::validate_path(&path)?;
        if !aliases.insert(path.nfc().flat_map(char::to_lowercase).collect::<String>()) {
            return Err("Input paths include a duplicate or a filesystem alias.".into());
        }
        includes_cwd |= relative.starts_with(cwd);
        let content = workspace::text(root, &path)?.ok_or("A selected input file is missing.")?;
        total_bytes += content.len();
        if total_bytes > MAX_TOTAL {
            return Err("Selected inputs exceed the 512 KiB total limit.".into());
        }
        files.push(File {
            path,
            bytes: content.len(),
            sha256: digest(&content),
        });
        contents.push(content);
    }
    if !includes_cwd {
        return Err("Select a file inside the command working directory.".into());
    }
    let canonical = serde_json::to_vec(&(
        "continuum-command-input-v1",
        proposal_digest,
        command,
        &files,
    ))
    .map_err(|_| "Cannot encode the command input manifest.")?;
    Ok(Captured {
        manifest: Manifest {
            fingerprint: digest(canonical),
            files,
            total_bytes,
        },
        content: contents,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (tempfile::TempDir, Dir, Command) {
        let tmp = tempfile::tempdir().unwrap();
        let root = Dir::open_ambient_dir(tmp.path(), cap_std::ambient_authority()).unwrap();
        let command = Command {
            executable: "python3".into(),
            args: vec!["-m".into(), "unittest".into()],
            working_directory: ".".into(),
        };
        (tmp, root, command)
    }

    #[test]
    fn binds_exact_command_and_file_bytes_without_persisting_contents() {
        let (tmp, root, mut command) = fixture();
        std::fs::write(tmp.path().join("module.py"), "value = 42\n").unwrap();
        std::fs::write(tmp.path().join("test_module.py"), "sample test\n").unwrap();
        let paths = vec!["module.py".into(), "test_module.py".into()];
        let baseline = prepare(&root, &command, "proposal", paths.clone()).unwrap();
        assert_eq!(baseline.total_bytes, 23);
        let mut reverse = paths.clone();
        reverse.reverse();
        assert_eq!(
            baseline.fingerprint,
            prepare(&root, &command, "proposal", reverse)
                .unwrap()
                .fingerprint
        );
        assert!(!serde_json::to_string(&baseline)
            .unwrap()
            .contains("value = 42"));
        assert_ne!(
            baseline.fingerprint,
            prepare(&root, &command, "other", paths.clone())
                .unwrap()
                .fingerprint
        );
        command.args.push("-v".into());
        let previous = prepare(&root, &command, "proposal", paths.clone()).unwrap();
        assert_ne!(baseline.fingerprint, previous.fingerprint);
        std::fs::write(tmp.path().join("module.py"), "value = 43\n").unwrap();
        assert_ne!(
            previous.fingerprint,
            prepare(&root, &command, "proposal", paths)
                .unwrap()
                .fingerprint
        );
    }

    #[test]
    fn captured_input_bytes_are_detached_from_subsequent_workspace_writes() {
        let (tmp, root, command) = fixture();
        let path = tmp.path().join("selected.txt");
        std::fs::write(&path, "approved bytes").unwrap();
        let selection = vec!["selected.txt".into()];
        let captured = capture(&root, &command, "proposal", selection.clone()).unwrap();
        std::fs::write(&path, "different bytes").unwrap();
        assert!(captured.verify());
        assert_ne!(
            captured.manifest.fingerprint,
            prepare(&root, &command, "proposal", selection)
                .unwrap()
                .fingerprint
        );
        assert!(!serde_json::to_string(&captured.manifest)
            .unwrap()
            .contains("approved bytes"));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_links_hidden_files_ignored_files_and_limits() {
        let (tmp, root, command) = fixture();
        let outside = tempfile::NamedTempFile::new().unwrap();
        std::os::unix::fs::symlink(outside.path(), tmp.path().join("outside.txt")).unwrap();
        std::fs::hard_link(outside.path(), tmp.path().join("hard.txt")).unwrap();
        std::fs::write(tmp.path().join(".gitignore"), "ignored.txt\n").unwrap();
        std::fs::write(tmp.path().join("ignored.txt"), "data").unwrap();
        std::fs::write(tmp.path().join(".env"), "data").unwrap();
        for path in [
            "outside.txt",
            "hard.txt",
            "ignored.txt",
            ".env",
            "../other.txt",
            "missing",
        ] {
            assert!(
                prepare(&root, &command, "proposal", vec![path.into()]).is_err(),
                "{path}"
            );
        }
        let paths: Vec<_> = (0..6)
            .map(|n| {
                let path = format!("input-{n}.txt");
                std::fs::write(tmp.path().join(&path), vec![b'x'; 96 * 1024]).unwrap();
                path
            })
            .collect();
        assert!(prepare(&root, &command, "proposal", paths).is_err());
        assert!(prepare(&root, &command, "proposal", vec!["one".into(); 65]).is_err());
        std::fs::write(tmp.path().join("one.txt"), "text").unwrap();
        assert!(prepare(
            &root,
            &command,
            "proposal",
            vec!["one.txt".into(), "ONE.TXT".into()]
        )
        .is_err());
    }
}
