use super::{input::Captured, Command, Result};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Profile {
    Python,
    Node,
    TypeScript,
}
pub(super) const PROFILES: [Profile; 3] = [Profile::Python, Profile::Node, Profile::TypeScript];

#[derive(Serialize)]
pub struct Info {
    id: &'static str,
    language: &'static str,
    pub(super) version: &'static str,
    min_memory_mib: u16,
    operations: &'static [&'static str],
    dependency: &'static str,
}

impl Profile {
    pub(super) fn info(self) -> Info {
        match self {
            Self::Python => Info {
                id: self.id(),
                language: "Python",
                version: "3.14.10-r2",
                min_memory_mib: 512,
                operations: &["python3 -m unittest", "python3 -I -m ast <file.py>"],
                dependency: "Pinned Alpine Python base initramfs",
            },
            Self::Node => Info {
                id: self.id(),
                language: "JavaScript",
                version: "24.22.3-r0",
                min_memory_mib: 768,
                operations: &[
                    "node --check <file>",
                    "node --test --test-reporter=tap <file>",
                ],
                dependency: "Signed Alpine Node.js ARM64 supplement",
            },
            Self::TypeScript => Info {
                id: self.id(),
                language: "TypeScript",
                version: "5.9.3",
                min_memory_mib: 768,
                operations: &[
                    "tsc --noEmit --strict --target es2022 <file>",
                    "tsc --noEmit --strict --target es2022 --module nodenext --allowImportingTsExtensions <file>",
                    "node --test --test-reporter=tap <typed file>",
                ],
                dependency: "Signed Node APKs and integrity-pinned TypeScript compiler",
            },
        }
    }
    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Python => "python",
            Self::Node => "node",
            Self::TypeScript => "typescript",
        }
    }
    pub(super) fn storage_bytes(self) -> u64 {
        match self {
            Self::Python => 52_008_320,
            Self::Node => 80_854_558,
            Self::TypeScript => 84_723_871,
        }
    }
    pub(super) fn minimum_memory(self) -> u16 {
        self.info().min_memory_mib
    }

    pub(super) fn operation(command: &Command) -> Result<(Self, Option<&str>)> {
        let args: Vec<_> = command.args.iter().map(String::as_str).collect();
        let js = &["js", "mjs", "cjs"][..];
        let ts = &["ts", "mts", "cts"][..];
        let (profile, file) = match (
            command.executable.as_str(),
            args.as_slice(),
            command.working_directory.as_str(),
        ) {
            ("python3", ["-m", "unittest"], ".") => (Self::Python, None),
            ("python3", ["-I", "-m", "ast", path], ".") => {
                (Self::Python, Some((*path, &["py"][..])))
            }
            (
                "tsc",
                ["--noEmit", "--strict", "--target", "es2022", path]
                | ["--noEmit", "--strict", "--target", "es2022", "--module", "nodenext", "--allowImportingTsExtensions", path],
                ".",
            ) => (Self::TypeScript, Some((*path, ts))),
            ("node", ["--test", "--test-reporter=tap", path], ".")
                if path
                    .rsplit_once('.')
                    .is_some_and(|(_, ext)| ts.contains(&ext)) =>
            {
                (Self::TypeScript, Some((*path, ts)))
            }
            ("node", ["--check", path] | ["--test", "--test-reporter=tap", path], ".") => {
                (Self::Node, Some((*path, js)))
            }
            _ => {
                return Err(
                    "This command is outside the supported offline runtime operations.".into(),
                )
            }
        };
        if let Some((path, extensions)) = file {
            crate::agent_workspace::validate_path(path)?;
            let safe = path
                .bytes()
                .all(|ch| ch.is_ascii_alphanumeric() || b"_-. /".contains(&ch))
                && !path.starts_with('-')
                && path
                    .rsplit_once('.')
                    .is_some_and(|(_, ext)| extensions.contains(&ext));
            if !safe {
                return Err(
                    "Runtime input requires a supported source extension and a safe relative path."
                        .into(),
                );
            }
        }
        Ok((profile, file.map(|(path, _)| path)))
    }

    pub(super) fn validate(command: &Command, captured: &Captured) -> Result<Self> {
        let (profile, file) = Self::operation(command)?;
        if file.is_some_and(|path| !captured.files().any(|(selected, _)| selected == path)) {
            return Err(
                "Select the exact source or test file as a reviewed snapshot input.".into(),
            );
        }
        Ok(profile)
    }

    pub(super) fn missing_expected(
        self,
        command: &Command,
        expected: Option<u32>,
    ) -> Result<Option<u32>> {
        let test = matches!(
            (self, command.args.first().map(String::as_str)),
            (Self::Python, Some("-m")) | (Self::Node | Self::TypeScript, Some("--test"))
        );
        match (test, expected) {
            (true, Some(n @ 1..=10000)) => Ok(Some(n)),
            (true, None) => Ok(Some(1)),
            (false, None) => Ok(None),
            _ => {
                Err("Use an expected test minimum from 1 to 10000 on test operations only.".into())
            }
        }
    }

    pub(super) fn observed_tests(
        self,
        stdout: &str,
        stderr: &str,
        node_file: Option<&str>,
    ) -> Option<u32> {
        let line = match self {
            Self::Python => {
                let mut lines = stderr.lines().rev().filter(|line| !line.is_empty());
                match lines.next()? {
                    "OK" => {}
                    "NO TESTS RAN" if lines.next()?.starts_with("Ran 0 tests in ") => {
                        return Some(0)
                    }
                    _ => return None,
                }
                let (count, remainder) = lines.next()?.strip_prefix("Ran ")?.split_once(" test")?;
                if !remainder.starts_with(" in ") && !remainder.starts_with("s in ") {
                    return None;
                }
                count
            }
            Self::Node | Self::TypeScript => {
                let mut lines = stdout.lines().rev().filter(|line| !line.is_empty());
                lines.next()?.strip_prefix("# duration_ms ")?;
                lines.next()?.strip_prefix("# todo ")?;
                lines.next()?.strip_prefix("# skipped ")?;
                if lines.next()? != "# cancelled 0" || lines.next()? != "# fail 0" {
                    return None;
                }
                lines.next()?.strip_prefix("# pass ")?
            }
        };
        let count = line.parse::<u32>().ok().filter(|n| *n <= 1_000_000)?;
        // Node reports one passing synthetic file subtest for a module that defines no tests.
        if self != Self::Python
            && count == 1
            && node_file.is_some_and(|file| {
                let mut tests = stdout
                    .lines()
                    .filter_map(|line| line.strip_prefix("# Subtest: "));
                tests.next().is_some_and(|name| {
                    name.strip_prefix("/workspace/")
                        .unwrap_or(name)
                        .trim_start_matches("./")
                        == file
                }) && tests.next().is_none()
            })
        {
            return Some(0);
        }
        Some(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_only_reviewed_file_arguments_and_fixed_compiler_options() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(
            temp.path().join("module.mts"),
            "export const item: number = 4;",
        )
        .unwrap();
        std::fs::write(temp.path().join("test.mjs"), "export const item = 4;").unwrap();
        let root =
            cap_std::fs::Dir::open_ambient_dir(temp.path(), cap_std::ambient_authority()).unwrap();
        let mut command = Command {
            executable: "tsc".into(),
            args: ["--noEmit", "--strict", "--target", "es2022", "module.mts"]
                .map(String::from)
                .to_vec(),
            working_directory: ".".into(),
        };
        let selected =
            crate::execution::input::capture(&root, &command, "digest", vec!["module.mts".into()])
                .unwrap();
        assert_eq!(
            Profile::validate(&command, &selected).unwrap(),
            Profile::TypeScript
        );
        command.args[3] = "esnext".into();
        assert!(Profile::validate(&command, &selected).is_err());
        command.executable = "node".into();
        command.args = vec!["--check".into(), "test.mjs".into()];
        assert!(Profile::validate(&command, &selected).is_err());
        command.args = vec!["--import".into(), "module.mts".into()];
        assert!(Profile::validate(&command, &selected).is_err());
    }

    #[test]
    fn detects_empty_truncated_and_real_runner_summaries() {
        assert_eq!(
            Profile::Python.observed_tests("", "Ran 0 tests in 0s\n\nOK\n", None),
            Some(0)
        );
        assert_eq!(
            Profile::Python.observed_tests("", "Ran 1 test in 0s\n\nOK\n", None),
            Some(1)
        );
        assert_eq!(
            Profile::Python.observed_tests("", "Ran 12 tests in 0s", None),
            None
        );
        assert_eq!(Profile::Node.observed_tests("# pass 4\n", "", None), None);
        assert_eq!(
            Profile::Node.observed_tests(
                "# pass 4\n# fail 0\n# cancelled 0\n# skipped 0\n# todo 0\n# duration_ms 10\n",
                "",
                None
            ),
            Some(4)
        );
    }
}
