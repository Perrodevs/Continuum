use crate::db::Result;
use serde::Deserialize;
use std::{path::Path, process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    process::{Child, Command},
};

pub(super) const NO_NETWORK: &str = "(version 1) (allow default) (deny network*)";

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum NativeEvent {
    Inventory {
        permission: super::Permission,
        devices: Vec<super::Device>,
        voices: Vec<super::Voice>,
    },
    RequestingPermission,
    Listening,
    Samples {
        pcm: String,
    },
    Speaking,
    Finished,
    #[cfg(test)]
    Probe {
        frames: usize,
        sample_rate: f64,
        peak: f64,
    },
    Error {
        code: String,
    },
}

pub(super) fn local_command(binary: &Path, restricted: bool) -> Command {
    let mut command = if restricted {
        let mut wrapped = Command::new("/usr/bin/sandbox-exec");
        wrapped.args(["-p", NO_NETWORK]).arg(binary);
        wrapped
    } else {
        Command::new(binary)
    };
    command
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    command
}

pub(super) async fn worker(mode: &str, request: Option<serde_json::Value>) -> Result<Child> {
    if !cfg!(target_os = "macos") {
        return Err("Native audio is currently available on macOS only.".into());
    }
    let binary = std::env::current_exe()
        .map_err(|_| "Cannot identify the audio application.")?
        .with_file_name("continuum-audio");
    if !binary.symlink_metadata().is_ok_and(|info| info.is_file()) {
        return Err("The signed application audio helper is missing.".into());
    }
    let mut child = local_command(&binary, matches!(mode, "speak" | "probe"))
        .arg(mode)
        .spawn()
        .map_err(|_| "Cannot launch the native audio helper.")?;
    if let Some(request) = request {
        child
            .stdin
            .take()
            .ok_or("Invalid audio input pipe.")?
            .write_all(&serde_json::to_vec(&request).map_err(|_| "Invalid audio settings.")?)
            .await
            .map_err(|_| "The audio helper closed its input.")?;
    }
    Ok(child)
}

pub(super) async fn event<R: tokio::io::AsyncRead + Unpin>(
    input: &mut BufReader<R>,
    buffer: &mut Vec<u8>,
) -> Result<Option<NativeEvent>> {
    use zeroize::Zeroize;
    buffer.zeroize();
    let size = input
        .take(32_769)
        .read_until(b'\n', buffer)
        .await
        .map_err(|_| "The native audio stream disconnected.")?;
    if size == 0 {
        return Ok(None);
    }
    if size > 32_768 || buffer.last() != Some(&b'\n') {
        return Err("The native audio event exceeded its size limit.".into());
    }
    serde_json::from_slice(buffer)
        .map(Some)
        .map_err(|_| "Invalid native audio event.".into())
}

pub(super) async fn inventory() -> Result<(super::Permission, Vec<super::Device>, Vec<super::Voice>)>
{
    let mut child = worker("inventory", None).await?;
    let stdout = child.stdout.take().ok_or("Invalid audio output pipe.")?;
    let result = tokio::time::timeout(Duration::from_secs(4), async {
        let value = event(&mut BufReader::new(stdout), &mut Vec::new()).await?;
        if !child.wait().await.is_ok_and(|status| status.success()) {
            return Err("Native audio inventory failed.".into());
        }
        match value {
            Some(NativeEvent::Inventory {
                permission,
                devices,
                voices,
            }) => Ok((permission, devices, voices)),
            _ => Err("Invalid native audio inventory.".into()),
        }
    })
    .await
    .map_err(|_| "Audio inventory timed out.")?;
    result
}

pub(super) fn failure(code: &str) -> &'static str {
    match code {
        "permission_denied" => {
            "Microphone permission is unavailable. You can review it in System Settings."
        }
        "device_unavailable" => "The selected microphone is unavailable.",
        "device_changed" => "The microphone disconnected or changed. Start a new recording.",
        "voice_unavailable" => "The selected offline voice is unavailable.",
        "playback_interrupted" => "Native playback was interrupted.",
        _ => "The native audio helper could not complete the operation.",
    }
}

pub(super) async fn stop(child: &mut Child) {
    let _ = child.start_kill();
    let _ = tokio::time::timeout(Duration::from_secs(2), child.wait()).await;
}

#[cfg(all(test, target_os = "macos"))]
#[tokio::test]
#[ignore = "Uses the installed compact Apple voices from the isolated signed bundle"]
async fn offline_apple_synthesis_yields_nonempty_pcm_for_english_and_spanish() {
    let binary = std::path::PathBuf::from(std::env::var_os("CONTINUUM_AUDIO_VALIDATION").unwrap());
    for (voice, text) in [
        (
            super::settings::EN_VOICE,
            "The weather is clear this morning.",
        ),
        (
            super::settings::ES_VOICE,
            "Buenos días. El cielo está despejado.",
        ),
    ] {
        let mut child = local_command(&binary, true).arg("probe").spawn().unwrap();
        let started = std::time::Instant::now();
        let request =
            serde_json::json!({ "voice":voice, "text":text, "rate":1, "volume":1, "pitch":1 });
        child
            .stdin
            .take()
            .unwrap()
            .write_all(&serde_json::to_vec(&request).unwrap())
            .await
            .unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let sample =
            tokio::time::timeout(Duration::from_secs(10), event(&mut stdout, &mut Vec::new()))
                .await
                .unwrap()
                .unwrap();
        assert!(child.wait().await.unwrap().success());
        match sample {
            Some(NativeEvent::Probe {
                frames,
                sample_rate,
                peak,
            }) => {
                assert!(frames > 1000 && sample_rate >= 16_000.0 && peak > 0.01);
                println!(
                    "VOICE_PCM {voice} {frames} {sample_rate} {peak:.3} {}",
                    started.elapsed().as_millis()
                );
            }
            _ => panic!("No verified PCM from the built-in voice"),
        }
    }
}
