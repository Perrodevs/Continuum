use crate::{agent_workspace as fs, db::Result, execution::Command};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub(crate) struct Requirements {
    pub files: Vec<String>,
    pub commands: Vec<Command>,
}

impl Requirements {
    pub fn extract(objective: &str, limit: u8) -> Result<Self> {
        let mut registry = Self::default();
        for sentence in objective
            .lines()
            .flat_map(|line| line.split_inclusive(". "))
        {
            let sentence =
                sentence.trim_start_matches(|ch: char| ch.is_whitespace() || "-*`".contains(ch));
            let Some((verb, rest)) = sentence.split_once(char::is_whitespace) else {
                continue;
            };
            if !verb.eq_ignore_ascii_case("propose") {
                continue;
            }
            let rest = rest.trim_start_matches([' ', '`', '"']);
            if let Some(path) = rest.strip_prefix("exactly one create_file for ") {
                let path = first_path(path);
                fs::validate_path(path)?;
                if !registry.files.iter().any(|file| file == path) {
                    if !registry.files.is_empty() {
                        return Err("Conflicting exact single-file requirements. Specify one creation target.".into());
                    }
                    registry.files.push(path.into());
                }
                continue;
            }
            if let Some((executable, args)) = parse_command(rest)? {
                let command = Command {
                    executable: executable.into(),
                    args: args.into_iter().map(str::to_owned).collect(),
                    working_directory: ".".into(),
                };
                crate::execution::runtime::validate_operation(&command)?;
                if !registry.commands.contains(&command) {
                    registry.commands.push(command);
                }
            }
        }
        if registry.files.len() + registry.commands.len() > usize::from(limit) {
            return Err("Explicit requirements exceed the maximum proposals. Raise the limit or narrow the objective.".into());
        }
        Ok(registry)
    }
}

fn parse_command(rest: &str) -> Result<Option<(&str, Vec<&str>)>> {
    const WITH_TARGET: &[(&str, &str, &[&str])] = &[
        (
            "node --test --test-reporter=tap ",
            "node",
            &["--test", "--test-reporter=tap"],
        ),
        (
            "node with args [--test, --test-reporter=tap, ",
            "node",
            &["--test", "--test-reporter=tap"],
        ),
        ("node --check ", "node", &["--check"]),
        ("python3 -I -m ast ", "python3", &["-I", "-m", "ast"]),
        (
            "tsc --noEmit --strict --target es2022 --module nodenext --allowImportingTsExtensions ",
            "tsc",
            &[
                "--noEmit",
                "--strict",
                "--target",
                "es2022",
                "--module",
                "nodenext",
                "--allowImportingTsExtensions",
            ],
        ),
        (
            "tsc --noEmit --strict --target es2022 ",
            "tsc",
            &["--noEmit", "--strict", "--target", "es2022"],
        ),
    ];
    for (prefix, executable, argv) in WITH_TARGET {
        if let Some(tail) = rest.strip_prefix(prefix) {
            let tail = tail.trim_start_matches([' ', '`', '"', '\'']);
            let (path, suffix) = tail.split_at(
                tail.find(|ch: char| {
                    ch.is_whitespace() || ['`', '"', '\'', ']', ',', ';'].contains(&ch)
                })
                .unwrap_or(tail.len()),
            );
            validate_suffix(suffix)?;
            let mut args = argv.to_vec();
            args.push(path.trim_end_matches('.'));
            return Ok(Some((executable, args)));
        }
    }
    if let Some(suffix) = rest.strip_prefix("python3 -m unittest") {
        validate_suffix(suffix)?;
        return Ok(Some(("python3", vec!["-m", "unittest"])));
    }
    if ["node ", "python3 ", "tsc ", "bash ", "sh "]
        .iter()
        .any(|prefix| rest.starts_with(prefix))
    {
        return Err("Unrecognized explicit command. Use a supported offline command form.".into());
    }
    Ok(None)
}

fn validate_suffix(suffix: &str) -> Result<()> {
    let suffix = suffix.trim_start_matches(['`', '"', '\'', ']', ' ', '.']);
    if suffix.is_empty()
        || ([
            "from the workspace root",
            "with working_directory set to the single dot",
        ]
        .iter()
        .any(|phrase| {
            suffix
                .trim()
                .trim_end_matches('.')
                .eq_ignore_ascii_case(phrase)
        }))
    {
        return Ok(());
    }
    Err("The explicit offline command has extra arguments or text. End the command before adding other instructions.".into())
}

fn first_path(text: &str) -> &str {
    text.trim_start_matches([' ', '`', '"', '\''])
        .split(|ch: char| ch.is_whitespace() || ['`', '"', '\'', ']', ',', ';'].contains(&ch))
        .next()
        .unwrap_or_default()
        .trim_end_matches('.')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_operations_preserve_exact_arguments_and_reject_extra_syntax() {
        let registry = Requirements::extract("Propose node --check src/example.mjs. Propose python3 -I -m ast code.py. Propose tsc --noEmit --strict --target es2022 src/example.ts.",3).unwrap();
        assert_eq!(registry.commands.len(), 3);
        assert_eq!(
            registry.commands[2].args,
            [
                "--noEmit",
                "--strict",
                "--target",
                "es2022",
                "src/example.ts"
            ]
        );
        for objective in [
            "Propose python3 -m unittest -k selected",
            "Propose node --check src/example.mjs; echo text",
            "Propose node --test --test-reporter=tap tests/x.mts extra.mts",
        ] {
            assert!(Requirements::extract(objective, 1).is_err(), "{objective}");
        }
    }
}
