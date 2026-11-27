pub(crate) mod input;
pub mod runtime;
pub mod sandbox;

use crate::{agent_workspace as workspace, db::Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    pub executable: String,
    pub args: Vec<String>,
    pub working_directory: String,
}

impl Command {
    pub fn validate(&self, root: &cap_std::fs::Dir) -> Result<()> {
        if self.executable.is_empty()
            || self.executable.len() > 80
            || !self.executable.as_bytes()[0].is_ascii_alphanumeric()
            || !self
                .executable
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            || workspace::sensitive(&self.executable)
            || self.args.len() > 24
            || self.args.iter().any(|arg| {
                arg.len() > 250 || arg.chars().any(char::is_control) || workspace::sensitive(arg)
            })
        {
            return Err("Invalid structured command proposal.".into());
        }
        if self.working_directory != "." {
            let path = workspace::validate_path(&self.working_directory)?;
            workspace::ensure_visible(root, path, true)?;
            let (dir, name) = workspace::parent(root, path)?;
            if !dir.symlink_metadata(name).is_ok_and(|meta| meta.is_dir()) {
                return Err("Command working directory is not an allowed project folder.".into());
            }
        }
        Ok(())
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Unavailable,
    Unverified,
}

#[derive(Serialize)]
pub struct Candidate {
    pub name: &'static str,
    pub availability: Availability,
    pub note: &'static str,
}

#[derive(Serialize)]
pub struct Report {
    pub can_execute: bool,
    pub host_platform: &'static str,
    pub architecture: &'static str,
    pub reason: &'static str,
    pub candidates: Vec<Candidate>,
}

trait BackendDiscovery {
    fn indicators(&self, name: &str, locations: &[&str]) -> bool;
}

struct System;

impl BackendDiscovery for System {
    fn indicators(&self, name: &str, locations: &[&str]) -> bool {
        locations.iter().any(|path| Path::new(path).is_file())
            || std::env::var_os("PATH").is_some_and(|paths| {
                std::env::split_paths(&paths)
                    .filter(|path| path.is_absolute())
                    .any(|dir| dir.join(name).is_file())
            })
    }
}

fn probe(system: &impl BackendDiscovery) -> Report {
    let specifications: &[(&str, &str, &[&str], &str)] = &[
        (
            "Apple containers",
            "container",
            &["/usr/local/bin/container", "/opt/homebrew/bin/container"],
            "Requires a supported disposable guest, image policy, no network, and isolation tests.",
        ),
        (
            "Docker",
            "docker",
            &[
                "/Applications/Docker.app/Contents/Resources/bin/docker",
                "/opt/homebrew/bin/docker",
            ],
            "Client detection cannot verify the daemon, guest policy or cleanup.",
        ),
        (
            "Podman",
            "podman",
            &["/opt/homebrew/bin/podman"],
            "Requires a verified local guest and restrictive execution configuration.",
        ),
        (
            "Lima / Colima",
            "limactl",
            &["/opt/homebrew/bin/limactl", "/opt/homebrew/bin/colima"],
            "Default mounts and guest settings require explicit verification.",
        ),
        (
            "Tart",
            "tart",
            &["/opt/homebrew/bin/tart"],
            "Requires an approved VM image and verified offline guest lifecycle.",
        ),
        (
            "macOS sandbox-exec",
            "sandbox-exec",
            &["/usr/bin/sandbox-exec"],
            "Presence alone does not establish the required guest and process isolation.",
        ),
    ];
    let candidates = specifications
        .iter()
        .map(|(name, executable, paths, note)| Candidate {
            name,
            availability: if system.indicators(executable, paths) {
                Availability::Unverified
            } else {
                Availability::Unavailable
            },
            note,
        })
        .collect();
    Report {
        can_execute: false,
        host_platform: std::env::consts::OS,
        architecture: std::env::consts::ARCH,
        reason: "Detection results for alternative backends. See Sandbox Manager for the bundled Apple Virtualization runtime.",
        candidates,
    }
}

pub fn report() -> Report {
    probe(&System)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detection_always_fails_closed_without_a_verified_adapter() {
        struct Detected;
        impl BackendDiscovery for Detected {
            fn indicators(&self, name: &str, _: &[&str]) -> bool {
                name == "docker"
            }
        }
        let report = probe(&Detected);
        assert!(!report.can_execute);
        assert!(matches!(
            report.candidates[1].availability,
            Availability::Unverified
        ));
        assert!(matches!(
            report.candidates[0].availability,
            Availability::Unavailable
        ));
    }

    #[test]
    fn command_validation_rejects_paths_and_unstructured_executables() {
        let tmp = tempfile::tempdir().unwrap();
        let root =
            cap_std::fs::Dir::open_ambient_dir(tmp.path(), cap_std::ambient_authority()).unwrap();
        let mut command = Command {
            executable: "python3".into(),
            args: vec!["-m".into(), "unittest".into()],
            working_directory: ".".into(),
        };
        assert!(command.validate(&root).is_ok());
        command.working_directory = "../".into();
        assert!(command.validate(&root).is_err());
        command.working_directory = ".".into();
        command.executable = "python3 -m unittest".into();
        assert!(command.validate(&root).is_err());
    }
}
