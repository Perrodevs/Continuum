use crate::{db::Result, voice::whisper};
use cap_std::{
    ambient_authority,
    fs::{Dir, File, OpenOptions},
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    io::{ErrorKind, Read, Write},
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

pub(super) const SOURCE: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/fb5ed9369c26eaf08392504d8446da431e0fffb9/ggml-base.bin";
const FOLDER: &str = "voice-models";

#[derive(Default)]
pub struct Manager {
    active: Mutex<Option<Active>>,
    closing: AtomicBool,
}

#[derive(Clone, Copy, Serialize)]
pub struct Progress {
    received_bytes: u64,
    total_bytes: u64,
}

struct Active {
    cancel: CancellationToken,
    published: bool,
}

struct Download<'a> {
    owner: &'a Manager,
    cancel: CancellationToken,
}

impl Drop for Download<'_> {
    fn drop(&mut self) {
        if let Ok(mut active) = self.owner.active.lock() {
            active.take();
        }
    }
}

impl Manager {
    fn start(&self, consent: &str) -> Result<Download<'_>> {
        if consent != whisper::SHA256 {
            return Err("Confirm the exact Whisper Base download before continuing.".into());
        }
        let mut active = self
            .active
            .lock()
            .map_err(|_| "Download state is unavailable.")?;
        if self.closing.load(Ordering::Acquire) {
            return Err("Continuum is closing the download manager.".into());
        }
        if active.is_some() {
            return Err("A dependency download is already in progress.".into());
        }
        let cancel = CancellationToken::new();
        *active = Some(Active {
            cancel: cancel.clone(),
            published: false,
        });
        Ok(Download {
            owner: self,
            cancel,
        })
    }

    pub fn cancel(&self) -> Result<bool> {
        let active = self
            .active
            .lock()
            .map_err(|_| "Download state is unavailable.")?;
        let Some(download) = active.as_ref().filter(|download| !download.published) else {
            return Ok(false);
        };
        download.cancel.cancel();
        Ok(true)
    }

    pub fn begin_shutdown(&self) -> bool {
        self.closing.store(true, Ordering::Release);
        let Ok(active) = self.active.lock() else {
            return false;
        };
        if let Some(active) = active.as_ref() {
            if !active.published {
                active.cancel.cancel();
            }
            true
        } else {
            false
        }
    }

    pub async fn wait_for_idle(&self, limit: Duration) {
        let _ = tokio::time::timeout(limit, async {
            while self.active.lock().is_ok_and(|item| item.is_some()) {
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
        })
        .await;
    }

    pub async fn install(
        &self,
        data: &Path,
        consent_sha256: &str,
        report: impl Fn(Progress) -> Result<()>,
    ) -> Result<()> {
        if !cfg!(target_os = "macos") {
            return Err("This recognition component requires macOS.".into());
        }
        let download = self.start(consent_sha256)?;
        let dir = open_folder(data, true)?.ok_or("The model directory is unavailable.")?;
        match dir.symlink_metadata(whisper::MODEL) {
            Err(error) if error.kind() == ErrorKind::NotFound => (),
            Err(_) => return Err("The model destination could not be checked.".into()),
            Ok(_) => {
                return Err(
                    "A model destination already exists. Verify or remove it before retrying."
                        .into(),
                )
            }
        }
        // The instance lock and the download lease exclude another writer for
        // this profile. Recover only matching app-owned staging names on retry.
        discard_staging(&dir)?;
        let (staging, mut output) = Staging::create(dir)?;
        let mut transfer = Transfer::new(whisper::SIZE);
        report(transfer.progress())?;
        let client = reqwest::Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::custom(|attempt| {
                if attempt.previous().len() < 5 && approved_host(attempt.url()) {
                    attempt.follow()
                } else {
                    attempt.error("The artifact redirected outside the approved source.")
                }
            }))
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(Duration::from_secs(25))
            .timeout(Duration::from_secs(600))
            .build()
            .map_err(|_| "The secure download client could not start.")?;
        let mut response = tokio::select! {
            biased;
            _ = download.cancel.cancelled() => return Err("Download cancelled.".into()),
            response = client.get(SOURCE).send() => response.map_err(|_| "Cannot reach the verified artifact source. Check your connection and retry.")?,
        };
        if response.status() != reqwest::StatusCode::OK
            || response
                .content_length()
                .is_some_and(|size| size != whisper::SIZE)
        {
            return Err("The artifact source returned an unexpected response. Try again.".into());
        }
        let mut notified = Instant::now();
        loop {
            let next = tokio::select! {
                biased;
                _ = download.cancel.cancelled() => return Err("Download cancelled.".into()),
                chunk = response.chunk() => chunk.map_err(|_| "The download stopped early. Check your connection and retry.")?,
            };
            let Some(chunk) = next else {
                break;
            };
            transfer.write(&mut output, &chunk, &download.cancel)?;
            if notified.elapsed() >= Duration::from_millis(120) {
                report(transfer.progress())?;
                notified = Instant::now();
            }
        }
        transfer.verify(whisper::SHA256)?;
        output
            .sync_all()
            .map_err(|_| "The verified download could not be saved. Check disk space and retry.")?;
        drop(output);
        report(Progress {
            received_bytes: whisper::SIZE,
            total_bytes: whisper::SIZE,
        })?;
        let mut commit = self
            .active
            .lock()
            .map_err(|_| "Download state is unavailable.")?;
        let active = commit.as_mut().ok_or("Download state is unavailable.")?;
        // Cancellation and publication share the same lock, so cancel cannot
        // interleave between the last check and the fixed-name publication.
        if active.cancel.is_cancelled() {
            return Err("Download cancelled.".into());
        }
        staging.publish()?;
        active.published = true;
        Ok(())
    }

    // The caller also holds the generation idle guard, which excludes offline
    // recognition while its CLI is using the model.
    pub fn remove(&self, data: &Path) -> Result<bool> {
        let active = self
            .active
            .lock()
            .map_err(|_| "Download state is unavailable.")?;
        if active.is_some() {
            return Err("Cancel or finish the active download before removing the model.".into());
        }
        let Some(dir) = open_folder(data, false)? else {
            return Ok(false);
        };
        match dir.symlink_metadata(whisper::MODEL) {
            Ok(metadata) if regular_single_link(&metadata) => {
                dir.remove_file(whisper::MODEL)
                    .map_err(|_| "The optional model could not be removed.")?;
                Ok(true)
            }
            Ok(_) => Err("The model file is linked or is not a regular file. Remove it manually after reviewing it.".into()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(_) => Err("The optional model could not be checked.".into()),
        }
    }
}

fn approved_host(url: &reqwest::Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port_or_known_default() == Some(443)
        && matches!(
            url.host_str(),
            Some(
                "huggingface.co"
                    | "cas-bridge.xethub.hf.co"
                    | "us.aws.cdn.hf.co"
                    | "cdn-lfs.hf.co"
                    | "cdn-lfs-us-1.hf.co"
                    | "cdn-lfs-eu-1.hf.co"
                    | "cdn-lfs.huggingface.co"
                    | "cdn-lfs-us-1.huggingface.co"
                    | "cdn-lfs-eu-1.huggingface.co"
            )
        )
}

fn open_folder(data: &Path, create: bool) -> Result<Option<Dir>> {
    if !data.symlink_metadata().is_ok_and(|meta| meta.is_dir()) {
        return Err("The application data folder could not be verified.".into());
    }
    let root = Dir::open_ambient_dir(data, ambient_authority())
        .map_err(|_| "The application data folder is unavailable.")?;
    match root.symlink_metadata(FOLDER) {
        Ok(metadata) if metadata.is_dir() => (),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            if !create {
                return Ok(None);
            }
            let mut builder = cap_std::fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use cap_std::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            root.create_dir_with(FOLDER, &builder)
                .map_err(|_| "The private model directory could not be created.")?;
        }
        _ => return Err("The model directory is linked or unavailable.".into()),
    }
    #[cfg(unix)]
    {
        use cap_std::fs::OpenOptionsExt;
        let mut options = OpenOptions::new();
        options
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW);
        root.open_with(FOLDER, &options)
            .map(|file| Some(Dir::from_std_file(file.into_std())))
            .map_err(|_| "The private model directory could not be opened.".into())
    }
    #[cfg(not(unix))]
    root.open_dir(FOLDER)
        .map(Some)
        .map_err(|_| "The private model directory could not be opened.".into())
}

fn regular_single_link(metadata: &cap_std::fs::Metadata) -> bool {
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use cap_std::fs::MetadataExt;
        metadata.nlink() == 1
    }
    #[cfg(not(unix))]
    false
}

pub(super) async fn status(data: &Path) -> (&'static str, &'static str) {
    let data = data.to_owned();
    tokio::task::spawn_blocking(move || verify_installed(&data))
        .await
        .unwrap_or(("unknown", "The model check did not finish. Try refreshing."))
}

fn verify_installed(data: &Path) -> (&'static str, &'static str) {
    let invalid = (
        "invalid",
        "The model cannot be verified. Review the existing file before removing or replacing it.",
    );
    let dir = match open_folder(data, false) {
        Ok(Some(dir)) => dir,
        Ok(None) => {
            return (
                "missing",
                "Optional weights enable offline microphone transcription.",
            )
        }
        Err(_) => return invalid,
    };
    let expected = match dir.symlink_metadata(whisper::MODEL) {
        Ok(meta) if regular_single_link(&meta) && meta.len() == whisper::SIZE => meta,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return (
                "missing",
                "Optional weights enable offline microphone transcription.",
            )
        }
        _ => return invalid,
    };
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use cap_std::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    let Ok(file) = dir.open_with(whisper::MODEL, &options) else {
        return invalid;
    };
    let Ok(actual) = file.metadata() else {
        return invalid;
    };
    if !regular_single_link(&actual) || actual.len() != expected.len() {
        return invalid;
    }
    if checked_hash(file, whisper::SIZE, whisper::SHA256) {
        (
            "verified",
            "The installed multilingual weights match the approved size and SHA-256.",
        )
    } else {
        invalid
    }
}

fn checked_hash(mut input: impl Read, size: u64, hash: &str) -> bool {
    let mut capped = input.by_ref().take(size.saturating_add(1));
    let mut digest = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    let mut length = 0;
    loop {
        match capped.read(&mut buffer) {
            Ok(0) => break,
            Ok(bytes) => {
                length += bytes as u64;
                digest.update(&buffer[..bytes]);
            }
            Err(_) => return false,
        }
    }
    length == size && hex_digest(digest) == hash
}

fn hex_digest(hash: Sha256) -> String {
    use std::fmt::Write as _;
    hash.finalize()
        .iter()
        .fold(String::with_capacity(64), |mut encoded, byte| {
            let _ = write!(encoded, "{byte:02x}");
            encoded
        })
}

fn discard_staging(dir: &Dir) -> Result<()> {
    for entry in dir
        .entries()
        .map_err(|_| "Cannot inspect partial downloads.")?
        .take(256)
    {
        let entry = entry.map_err(|_| "Cannot inspect a partial download.")?;
        let name = entry.file_name();
        let Some(id) = name
            .to_str()
            .and_then(|name| name.strip_prefix(".whisper-"))
            .and_then(|name| name.strip_suffix(".part"))
            .filter(|id| id.len() == 36)
            .and_then(|id| uuid::Uuid::parse_str(id).ok())
        else {
            continue;
        };
        if id.get_version_num() != 4
            || !dir
                .symlink_metadata(&name)
                .is_ok_and(|meta| regular_single_link(&meta))
        {
            continue;
        }
        dir.remove_file(&name)
            .map_err(|_| "Cannot clear a prior partial voice download.")?;
    }
    Ok(())
}

struct Staging {
    dir: Dir,
    name: String,
}

impl Staging {
    fn create(dir: Dir) -> Result<(Self, File)> {
        let name = format!(".whisper-{}.part", uuid::Uuid::new_v4());
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use cap_std::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let file = dir.open_with(&name, &options).map_err(|_| {
            "The private download could not be started. Check disk space and retry."
        })?;
        Ok((Self { dir, name }, file))
    }

    #[cfg(target_os = "macos")]
    fn publish(&self) -> Result<()> {
        use std::os::fd::AsRawFd;
        let from =
            std::ffi::CString::new(self.name.as_str()).map_err(|_| "Invalid staging name.")?;
        let destination =
            std::ffi::CString::new(whisper::MODEL).map_err(|_| "Invalid model name.")?;
        let fd = self.dir.as_raw_fd();
        // Both NUL-terminated names are single components relative to the open
        // directory. RENAME_EXCL fails if another file appeared at the destination.
        let status = unsafe {
            libc::renameatx_np(
                fd,
                from.as_ptr(),
                fd,
                destination.as_ptr(),
                libc::RENAME_EXCL,
            )
        };
        if status == 0 {
            Ok(())
        } else {
            Err("The model destination changed or could not be saved. The existing file was preserved.".into())
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn publish(&self) -> Result<()> {
        self.dir.hard_link(&self.name, &self.dir, whisper::MODEL)
            .map_err(|_| "The model destination changed or could not be saved. The existing file was preserved.".into())
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = self.dir.remove_file(&self.name);
    }
}

struct Transfer {
    hash: Sha256,
    received: u64,
    expected: u64,
}

impl Transfer {
    fn new(expected: u64) -> Self {
        Self {
            hash: Sha256::new(),
            received: 0,
            expected,
        }
    }

    fn progress(&self) -> Progress {
        Progress {
            received_bytes: self.received,
            total_bytes: self.expected,
        }
    }

    fn write(
        &mut self,
        output: &mut impl Write,
        chunk: &[u8],
        cancel: &CancellationToken,
    ) -> Result<()> {
        if cancel.is_cancelled() {
            return Err("Download cancelled.".into());
        }
        let next = self.received.saturating_add(chunk.len() as u64);
        if next > self.expected {
            return Err("The response exceeded the approved download size.".into());
        }
        output
            .write_all(chunk)
            .map_err(|_| "The download could not be saved. Check disk space and retry.")?;
        self.hash.update(chunk);
        self.received = next;
        Ok(())
    }

    fn verify(self, digest: &str) -> Result<()> {
        if self.received != self.expected || hex_digest(self.hash) != digest {
            return Err("The download did not match the approved SHA-256 and size. The partial file was discarded.".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn quit_cancels_the_owned_transfer_and_closes_new_admissions() {
        let manager = Manager::default();
        let active = manager.start(whisper::SHA256).unwrap();
        assert!(manager.begin_shutdown());
        assert!(active.cancel.is_cancelled());
        drop(active);
        manager.wait_for_idle(Duration::from_millis(50)).await;
        assert!(!manager.begin_shutdown());
        assert!(manager.start(whisper::SHA256).is_err());
    }

    #[test]
    fn enforces_explicit_single_download_consent_and_drops_cancelled_staging() {
        let manager = Manager::default();
        assert!(manager.start("another artifact").is_err());
        assert!(!manager.cancel().unwrap());
        let download = manager.start(whisper::SHA256).unwrap();
        assert!(manager.start(whisper::SHA256).is_err());
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path();
        let (staging, mut output) =
            Staging::create(open_folder(path, true).unwrap().unwrap()).unwrap();
        let mut transfer = Transfer::new(4);
        transfer
            .write(&mut output, b"ok", &download.cancel)
            .unwrap();
        assert!(manager.cancel().unwrap());
        assert!(transfer
            .write(&mut output, b"no", &download.cancel)
            .is_err());
        assert_eq!(transfer.progress().received_bytes, 2);
        drop(output);
        drop(staging);
        drop(download);
        assert_eq!(std::fs::read_dir(path.join(FOLDER)).unwrap().count(), 0);
        assert!(!manager.cancel().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn retry_clears_only_private_staging_names_and_preserves_links() {
        let data = tempfile::tempdir().unwrap();
        let path = data.path();
        let dir = open_folder(path, true).unwrap().unwrap();
        let model_dir = path.join(FOLDER);
        let stale = model_dir.join(format!(".whisper-{}.part", uuid::Uuid::new_v4()));
        let link = model_dir.join(format!(".whisper-{}.part", uuid::Uuid::new_v4()));
        let unrelated = model_dir.join("personal.part");
        std::fs::write(&stale, b"interrupted download").unwrap();
        std::fs::write(&unrelated, b"leave in place").unwrap();
        std::os::unix::fs::symlink(&unrelated, &link).unwrap();
        discard_staging(&dir).unwrap();
        assert!(!stale.exists());
        assert!(link.is_symlink());
        assert_eq!(std::fs::read(unrelated).unwrap(), b"leave in place");
    }

    #[test]
    fn checks_length_and_digest_and_preserves_existing_destination() {
        let correct = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(checked_hash(&b"abc"[..], 3, correct));
        assert!(!checked_hash(&b"abcd"[..], 3, correct));
        assert!(!checked_hash(&b"bad"[..], 3, correct));
        let cancel = CancellationToken::new();
        let mut output = Vec::new();
        let mut transfer = Transfer::new(3);
        assert!(transfer.write(&mut output, b"long", &cancel).is_err());
        assert!(output.is_empty());
        transfer.write(&mut output, b"ab", &cancel).unwrap();
        assert!(transfer.verify(correct).is_err());
        let mut valid = Transfer::new(3);
        valid.write(&mut output, b"abc", &cancel).unwrap();
        valid.verify(correct).unwrap();

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        let (staging, mut file) =
            Staging::create(open_folder(path, true).unwrap().unwrap()).unwrap();
        file.write_all(b"expected").unwrap();
        let target = path.join(FOLDER).join(whisper::MODEL);
        std::fs::write(&target, b"existing").unwrap();
        assert!(staging.publish().is_err());
        assert_eq!(std::fs::read(target).unwrap(), b"existing");
    }

    #[test]
    fn permits_only_explicit_https_artifact_hosts() {
        let allowed = |url| approved_host(&reqwest::Url::parse(url).unwrap());
        assert!(allowed("https://us.aws.cdn.hf.co/verified-asset"));
        assert!(allowed(SOURCE));
        assert!(allowed(
            "https://cas-bridge.xethub.hf.co/resource?signature=synthetic"
        ));
        assert!(!allowed("http://huggingface.co/a"));
        assert!(!allowed("https://huggingface.co.evil.invalid/a"));
        assert!(!allowed("https://user@huggingface.co/a"));
        assert!(!allowed("https://huggingface.co:444/a"));
        assert!(!allowed("https://127.0.0.1/"));
    }

    #[cfg(unix)]
    #[test]
    fn removal_refuses_symlinks_and_hard_links_and_only_unlinks_managed_leaf() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path();
        let other = path.join("other");
        std::fs::write(&other, b"keep").unwrap();
        std::os::unix::fs::symlink(path, path.join(FOLDER)).unwrap();
        assert!(open_folder(path, false).is_err());
        std::fs::remove_file(path.join(FOLDER)).unwrap();
        open_folder(path, true).unwrap();
        let target = path.join(FOLDER).join(whisper::MODEL);
        let manager = Manager::default();
        std::os::unix::fs::symlink(&other, &target).unwrap();
        assert!(manager.remove(path).is_err());
        std::fs::remove_file(&target).unwrap();
        std::fs::hard_link(&other, &target).unwrap();
        assert!(manager.remove(path).is_err());
        std::fs::remove_file(&target).unwrap();
        std::fs::write(&target, b"invalid artifact").unwrap();
        assert!(manager.remove(path).unwrap());
        assert!(!target.exists());
        assert_eq!(std::fs::read(other).unwrap(), b"keep");
    }
}
