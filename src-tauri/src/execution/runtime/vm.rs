use super::{Command as RequestedCommand, Profile};
use crate::db::Result;
use crate::execution::{input::Captured, sandbox::Limits};
use std::path::Path;

pub(super) struct Workload<'a> {
    pub limits: Limits,
    pub profile: Profile,
    pub command: &'a RequestedCommand,
    pub captured: &'a Captured,
}
#[derive(Default)]
pub(super) struct Progress {
    pub phase: &'static str,
    pub stdout: String,
    pub stderr: String,
    pub truncated: bool,
}

pub(super) struct Outcome {
    pub exit_code: Option<i32>,
    pub cleanup: &'static str,
    verdict: &'static str,
    pub diagnostic: Option<String>,
}

impl Outcome {
    pub fn state(&self) -> &'static str {
        self.verdict
    }
}

#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
pub(super) fn identity(_: Profile) -> &'static str {
    "unsupported"
}

#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
pub(super) fn verify_assets(_: &Path, _: Profile) -> Result<()> {
    Err("The guest runtime requires Apple Silicon macOS.".into())
}

#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
pub(super) fn execute(
    _: &Path,
    _: &str,
    _: Workload<'_>,
    _: impl Fn() -> bool,
    _: impl FnMut(&Progress) -> Result<()>,
) -> Outcome {
    Outcome {
        exit_code: None,
        cleanup: "not_started",
        verdict: "failed",
        diagnostic: Some("Execution backend unavailable.".into()),
    }
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod apple {
    use super::*;
    use crate::{execution::runtime::Event, integrity::digest};
    use std::{
        collections::BTreeSet,
        fs::{self, OpenOptions},
        io::{BufRead, BufReader, Read, Write},
        os::unix::fs::{OpenOptionsExt, PermissionsExt},
        path::PathBuf,
        process::{Command, Stdio},
        sync::{mpsc, OnceLock},
        time::{Duration, Instant},
    };
    const HELPER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/continuum-vz"));
    const KERNEL: &str = "a2cecb9b6fdbd83e87bd43c8040de67300d5b8dde1fc50c34714faa272888f17";
    const NODE: &str = "4a38ca194d8ef53219a0bd5f0c9a83b5e1208c2bf445428a526154d540e2cb6b";
    const TYPESCRIPT: &str = "a8cd613ff9e4543a2fbd3a668eba6794c1cdd23c5c1efc88d4a3bf1bd9427333";
    const BASE: &str = "a7ec7d0b75d7e017284c379b61fa5b1f1c31e1296b4428cf7be161e04d0d6c7a";
    const INIT: &[u8] = include_bytes!("../../../../tools/sandbox/runtime-init.sh");
    const SUPERVISOR: &[u8] = include_bytes!("../../../../tools/sandbox/runtime-workload.py");
    const MAX_ARTIFACT: u64 = 64 * 1024 * 1024;

    pub(in super::super) fn identity(profile: Profile) -> &'static str {
        static PYTHON_ID: OnceLock<String> = OnceLock::new();
        static NODE_ID: OnceLock<String> = OnceLock::new();
        static TYPESCRIPT_ID: OnceLock<String> = OnceLock::new();
        let (cache, addon, compiler) = match profile {
            Profile::Python => (&PYTHON_ID, "", ""),
            Profile::Node => (&NODE_ID, NODE, ""),
            Profile::TypeScript => (&TYPESCRIPT_ID, NODE, TYPESCRIPT),
        };
        cache.get_or_init(|| {
            digest(
                [
                    digest(HELPER),
                    digest(INIT),
                    digest(SUPERVISOR),
                    KERNEL.into(),
                    BASE.into(),
                    addon.into(),
                    compiler.into(),
                ]
                .join(":"),
            )
        })
    }

    fn assets(data: &Path, profile: Profile) -> Result<(Vec<u8>, Vec<u8>)> {
        if !crate::execution::sandbox::host_has_hypervisor() {
            return Err("Apple Virtualization is unavailable on this host.".into());
        }
        let dir = data.join("sandbox-artifacts/alpine-3.24.4-arm64");
        let kernel = pinned(&dir.join("Image"), KERNEL)?;
        let mut initrd = pinned(&dir.join("base.initramfs.gz"), BASE)?;
        if profile != Profile::Python {
            initrd.resize(initrd.len().next_multiple_of(4), 0);
            initrd.extend(pinned(&dir.join("node.initramfs.gz"), NODE)?);
        }
        if profile == Profile::TypeScript {
            initrd.resize(initrd.len().next_multiple_of(4), 0);
            initrd.extend(pinned(&dir.join("typescript.initramfs.gz"), TYPESCRIPT)?);
        }
        Ok((kernel, initrd))
    }

    fn pinned(path: &Path, expected: &str) -> Result<Vec<u8>> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)
            .map_err(|_| "Pinned Alpine artifact is unavailable.")?;
        let meta = file
            .metadata()
            .map_err(|_| "Cannot inspect the boot artifact.")?;
        if !meta.is_file() || meta.len() > MAX_ARTIFACT {
            return Err("Invalid Alpine boot artifact type or size.".into());
        }
        let mut bytes = Vec::with_capacity(meta.len() as usize);
        file.take(MAX_ARTIFACT + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "Cannot read the boot artifact.")?;
        if bytes.len() as u64 > MAX_ARTIFACT || digest(&bytes) != expected {
            return Err("Alpine boot artifact failed its SHA-256 check.".into());
        }
        Ok(bytes)
    }

    pub(in super::super) fn verify_assets(data: &Path, profile: Profile) -> Result<()> {
        assets(data, profile).map(|_| ())
    }

    fn archive_entry(archive: &mut Vec<u8>, inode: u32, mode: u32, name: &str, bytes: &[u8]) {
        let fields = [
            inode,
            mode,
            0,
            0,
            1,
            0,
            bytes.len() as u32,
            0,
            0,
            0,
            0,
            name.len() as u32 + 1,
            0,
        ];
        archive.extend_from_slice(b"070701");
        for field in fields {
            archive.extend_from_slice(format!("{field:08x}").as_bytes());
        }
        archive.extend_from_slice(name.as_bytes());
        archive.push(0);
        archive.resize(archive.len().next_multiple_of(4), 0);
        archive.extend_from_slice(bytes);
        archive.resize(archive.len().next_multiple_of(4), 0);
    }

    fn overlay(base: &mut Vec<u8>, work: &Workload<'_>) -> Result<()> {
        let captured = work.captured;
        let mut archive = Vec::new();
        archive_entry(&mut archive, 1, 0o100755, "init", INIT);
        archive_entry(
            &mut archive,
            2,
            0o100644,
            "continuum-runtime.py",
            SUPERVISOR,
        );
        let mut dirs = BTreeSet::from([PathBuf::from("workspace")]);
        for (name, _) in captured.files() {
            let full = Path::new("workspace").join(name);
            dirs.extend(
                full.ancestors()
                    .skip(1)
                    .take_while(|p| !p.as_os_str().is_empty())
                    .map(Path::to_path_buf),
            );
        }
        let args =
            serde_json::to_vec(work.command).map_err(|_| "Cannot encode the guest command.")?;
        archive_entry(&mut archive, 3, 0o100400, "continuum-command.json", &args);
        let mut ino = 4;
        for dir in dirs {
            archive_entry(
                &mut archive,
                ino,
                0o040555,
                dir.to_str().expect("UTF-8 input"),
                b"",
            );
            ino += 1;
        }
        for (path, text) in captured.files() {
            archive_entry(
                &mut archive,
                ino,
                0o100444,
                &format!("workspace/{path}"),
                text.as_bytes(),
            );
            ino += 1;
        }
        archive_entry(&mut archive, ino, 0, "TRAILER!!!", b"");
        base.resize(base.len().next_multiple_of(4), 0);
        base.extend(archive);
        Ok(())
    }

    fn put(path: &Path, mode: u32, bytes: &[u8]) -> Result<()> {
        OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(mode)
            .open(path)
            .and_then(|mut f| f.write_all(bytes))
            .map_err(|_| "Cannot stage the private guest bundle.".into())
    }

    #[derive(Default)]
    struct Protocol {
        phase: u8,
        exit: Option<i32>,
        stopped: bool,
        cancelled: bool,
        timed_out: bool,
        failure: bool,
        seen: usize,
    }

    impl Protocol {
        fn apply(&mut self, id: &str, event: Event, out: &mut Output) -> Option<()> {
            if event.id != id || self.stopped {
                return None;
            }
            let payload = event.data.as_deref();
            match (event.kind.as_str(), payload, self.phase) {
                ("initializing", None, 0) => self.phase = 1,
                ("started", None, 1) => self.phase = 2,
                ("isolated", None, 2) => self.phase = 3,
                ("running", None, 3) => {
                    self.phase = 4;
                    out.progress.phase = "running";
                }
                ("exit", Some(text), 4) => {
                    let exit = text
                        .parse::<i32>()
                        .ok()
                        .filter(|code| (-255..=255).contains(code))?;
                    self.exit = Some(exit);
                    self.phase = 5;
                    out.progress.phase = "stopping";
                }
                ("start_failed", None, 1) | ("isolation_failed", None, 2) if !self.failure => {
                    self.failure = true;
                    self.phase = 5;
                    out.progress.phase = "stopping";
                }
                ("stdout" | "stderr", Some(hex), 4) => {
                    if hex.is_empty() || hex.len() > 1024 || hex.len() % 2 != 0 {
                        return None;
                    }
                    let mut bytes = Vec::with_capacity(hex.len() / 2);
                    for pair in hex.as_bytes().as_chunks::<2>().0 {
                        let n = |v: u8| match v {
                            b'0'..=b'9' => Some(v - b'0'),
                            b'a'..=b'f' => Some(v - b'a' + 10),
                            _ => None,
                        };
                        bytes.push(n(pair[0])? * 16 + n(pair[1])?);
                    }
                    self.seen += bytes.len();
                    if self.seen > out.limit {
                        return None;
                    }
                    out.push(event.kind == "stderr", &bytes);
                }
                ("truncated", None, 4) if !out.progress.truncated => out.progress.truncated = true,
                ("cancelled" | "timed_out", None, 1..=5) if !self.cancelled && !self.timed_out => {
                    self.cancelled = event.kind == "cancelled";
                    self.timed_out = event.kind == "timed_out";
                    out.progress.phase = "stopping";
                }
                ("stopped", None, 1..=5) => self.stopped = true,
                _ => return None,
            }
            Some(())
        }
    }

    struct Output {
        progress: Progress,
        limit: usize,
        pending: [Vec<u8>; 2],
        discard: [bool; 2],
    }
    impl Output {
        fn new(limit: usize) -> Self {
            Self {
                progress: Progress {
                    phase: "starting",
                    ..Default::default()
                },
                limit,
                pending: Default::default(),
                discard: [false; 2],
            }
        }
        fn line(&mut self, i: usize) {
            let pending = std::mem::take(&mut self.pending[i]);
            let target = if i == 0 {
                &mut self.progress.stdout
            } else {
                &mut self.progress.stderr
            };
            let text = String::from_utf8_lossy(&pending);
            let safe = if self.discard[i] || crate::agent_workspace::sensitive(&text) {
                "[output redacted]\n".into()
            } else {
                text.chars()
                    .filter(|c| !c.is_control() || matches!(c, '\t' | '\n'))
                    .collect::<String>()
            };
            if target.len() + safe.len() <= self.limit {
                target.push_str(&safe);
            } else {
                self.progress.truncated = true;
            }
            self.discard[i] = false;
        }
        fn push(&mut self, stderr: bool, bytes: &[u8]) {
            let i = usize::from(stderr);
            for b in bytes {
                if self.pending[i].len() < 4096 {
                    self.pending[i].push(*b);
                } else {
                    self.discard[i] = true;
                }
                if *b == b'\n' {
                    self.line(i);
                }
            }
        }
        fn flush(&mut self) {
            for i in 0..2 {
                if !self.pending[i].is_empty() {
                    self.line(i);
                }
            }
        }
    }

    fn run(
        data: &Path,
        id: &str,
        work: Workload<'_>,
        cancel: impl Fn() -> bool,
        mut save: impl FnMut(&Progress) -> Result<()>,
    ) -> Result<Outcome> {
        let limits = work.limits;
        let (kernel, mut ramdisk) = assets(data, work.profile)?;
        overlay(&mut ramdisk, &work)?;
        let scratch = tempfile::Builder::new()
            .prefix(&format!("continuum-guest-{id}-"))
            .tempdir_in(data)
            .map_err(|_| "Cannot allocate disposable guest files.")?;
        fs::set_permissions(scratch.path(), fs::Permissions::from_mode(0o700))
            .map_err(|_| "Cannot secure guest files.")?;
        let root = scratch
            .path()
            .canonicalize()
            .map_err(|_| "Invalid scratch path.")?;
        let (image, initrd, helper) = (
            root.join("Image"),
            root.join("initramfs"),
            root.join("continuum-vz"),
        );
        put(&image, 0o400, &kernel)?;
        put(&initrd, 0o400, &ramdisk)?;
        put(&helper, 0o500, HELPER)?;
        if digest(fs::read(&helper).map_err(|_| "Cannot reread the embedded helper.")?)
            != digest(HELPER)
            || !Command::new("/usr/bin/codesign")
                .args(["--verify", "--strict"])
                .arg(&helper)
                .env_clear()
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|s| s.success())
        {
            return Err("Embedded helper signature or identity verification failed.".into());
        }
        let limit = usize::from(limits.output_kib) * 1024;
        let mut out = Output::new(limit);
        save(&out.progress)?;
        if cancel() {
            return Ok(Outcome {
                exit_code: None,
                cleanup: if scratch.close().is_ok() {
                    "verified"
                } else {
                    "uncertain"
                },
                verdict: "cancelled",
                diagnostic: None,
            });
        }
        let mut child = Command::new(&helper)
            .env_clear()
            .current_dir(&root)
            .args(["runtime", id])
            .arg(&image)
            .arg(&initrd)
            .args([
                KERNEL,
                &digest(&ramdisk),
                &limits.cpus.to_string(),
                &limits.memory_mib.to_string(),
                &limits.timeout_seconds.to_string(),
                &limit.to_string(),
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "Trusted guest helper could not launch.")?;
        let mut input = child.stdin.take();
        let output = child.stdout.take().expect("piped stdout");
        let (sender, receiver) = mpsc::sync_channel(32);
        let reader = std::thread::spawn(move || {
            let mut buffered = BufReader::new(output);
            loop {
                let mut line = Vec::new();
                match (&mut buffered).take(2049).read_until(b'\n', &mut line) {
                    Ok(0) => break,
                    Ok(_) if line.len() <= 2048 && line.last() == Some(&b'\n') => {
                        if sender
                            .send(serde_json::from_slice::<Event>(&line).ok())
                            .is_err()
                        {
                            break;
                        }
                    }
                    _ => {
                        let _ = sender.send(None);
                        break;
                    }
                }
            }
        });
        let began = Instant::now();
        let mut last_saved = Instant::now();
        let mut last_scope = Instant::now();
        let mut local_cancel = false;
        let mut malformed = false;
        let mut protocol = Protocol::default();
        loop {
            if last_scope.elapsed() >= Duration::from_millis(100) {
                last_scope = Instant::now();
                if cancel() && !protocol.stopped {
                    local_cancel = true;
                    input.take();
                    out.progress.phase = "stopping";
                }
            }
            match receiver.recv_timeout(Duration::from_millis(40)) {
                Ok(Some(event)) if !malformed => {
                    if protocol.apply(id, event, &mut out).is_none() {
                        malformed = true;
                    }
                }
                Ok(None) => malformed = true,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                _ => {}
            }
            if last_saved.elapsed() >= Duration::from_millis(175) {
                malformed |= save(&out.progress).is_err();
                last_saved = Instant::now();
            }
            if malformed {
                input.take();
            }
            if began.elapsed() >= Duration::from_secs(u64::from(limits.timeout_seconds) + 6) {
                malformed = true;
                let _ = child.kill();
                break;
            }
        }
        drop(receiver);
        drop(input);
        // Stdout may have closed without process exit. Bound the final wait.
        let child_done = {
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                match child.try_wait() {
                    Ok(Some(status)) => break status.success(),
                    Ok(None) if Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(20))
                    }
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        break false;
                    }
                }
            }
        };
        let _ = reader.join();
        out.flush();
        let output_saved = save(&out.progress).is_ok();
        let files_removed = if protocol.stopped && child_done && !malformed {
            scratch.close().is_ok()
        } else {
            // Preserve scoped recovery evidence when helper shutdown is uncertain.
            let _ = scratch.keep();
            false
        };
        let cleanup = if protocol.stopped && child_done && !malformed && files_removed {
            "verified"
        } else {
            "uncertain"
        };
        let verdict = if cleanup != "verified" || !output_saved {
            "interrupted"
        } else if protocol.timed_out {
            "timed_out"
        } else if local_cancel || protocol.cancelled {
            "cancelled"
        } else if protocol.exit == Some(0) && !protocol.failure {
            "completed"
        } else {
            "failed"
        };
        Ok(Outcome {
            exit_code: protocol.exit,
            cleanup,
            verdict,
            diagnostic: if malformed {
                Some("Runtime protocol or evidence storage failed.".into())
            } else if !protocol.stopped {
                Some("Guest stop was not verified.".into())
            } else if !files_removed {
                Some("Scratch cleanup could not be verified.".into())
            } else if protocol.failure {
                Some("Guest startup or mandatory isolation check failed.".into())
            } else if protocol.exit.is_none()
                && !local_cancel
                && !protocol.cancelled
                && !protocol.timed_out
            {
                Some("Guest stopped without a command result.".into())
            } else {
                None
            },
        })
    }

    pub(in super::super) fn execute(
        data: &Path,
        id: &str,
        work: Workload<'_>,
        cancel: impl Fn() -> bool,
        save: impl FnMut(&Progress) -> Result<()>,
    ) -> Outcome {
        run(data, id, work, cancel, save).unwrap_or_else(|diagnostic| Outcome {
            exit_code: None,
            cleanup: "uncertain",
            verdict: "failed",
            diagnostic: Some(diagnostic),
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn protocol_requires_matching_identity_order_and_actual_exit() {
            let mut p = Protocol::default();
            let mut out = Output::new(4096);
            let ev = |kind: &str, data: Option<&str>| Event {
                id: "op".into(),
                kind: kind.into(),
                data: data.map(str::to_owned),
            };
            assert!(p
                .apply("other", ev("initializing", None), &mut out)
                .is_none());
            assert!(p.apply("op", ev("exit", Some("0")), &mut out).is_none());
            for event in ["initializing", "started", "isolated", "running"] {
                assert!(p.apply("op", ev(event, None), &mut out).is_some());
            }
            assert!(p
                .apply("op", ev("stdout", Some("68690a")), &mut out)
                .is_some());
            assert_eq!(out.progress.stdout, "hi\n");
            assert!(p.apply("op", ev("stdout", Some("gg")), &mut out).is_none());
            assert!(p.apply("op", ev("exit", Some("0")), &mut out).is_some());
            assert!(p.apply("op", ev("stopped", None), &mut out).is_some());
            assert!(p.apply("op", ev("stopped", None), &mut out).is_none());
        }

        #[test]
        fn pinned_assets_reject_wrong_hash_and_symlink() {
            let temp = tempfile::tempdir().unwrap();
            let path = temp.path().join("fixture");
            fs::write(&path, b"fixture").unwrap();
            assert!(pinned(&path, "incorrect").is_err());
            let hash = digest(b"fixture");
            assert!(pinned(&path, &hash).is_ok());
            let alias = temp.path().join("alias");
            std::os::unix::fs::symlink(path, &alias).unwrap();
            assert!(pinned(&alias, &hash).is_err());
        }

        #[test]
        fn output_redacts_fragmented_tokens_and_long_lines() {
            let mut out = Output::new(8192);
            out.push(false, b"Bearer");
            out.push(false, b" test\n");
            out.push(true, &[b'x'; 4097]);
            out.flush();
            assert_eq!(out.progress.stdout, "[output redacted]\n");
            assert_eq!(out.progress.stderr, "[output redacted]\n");
        }
    }
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub(super) use apple::{execute, identity, verify_assets};
