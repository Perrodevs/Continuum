use super::{native, Language};
use crate::db::Result;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_util::sync::CancellationToken;
use zeroize::Zeroizing;

pub(crate) const MODEL: &str = "ggml-base.bin";
pub(crate) const SIZE: u64 = 147_951_465;
pub(crate) const SHA256: &str = "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe";

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupStatus {
    RuntimeMissing,
    ModelMissing,
    ReadyToVerify,
}

pub(super) trait Recognizer {
    async fn transcribe(
        &self,
        pcm: &[u8],
        language: Language,
        cancel: &CancellationToken,
    ) -> Result<String>;
}

pub(super) struct Whisper {
    runtime: PathBuf,
    model: PathBuf,
}

pub(crate) fn executable() -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    [
        (
            "/opt/homebrew/bin/whisper-cli",
            "/opt/homebrew/Cellar/whisper.cpp",
        ),
        (
            "/usr/local/bin/whisper-cli",
            "/usr/local/Cellar/whisper.cpp",
        ),
    ]
    .into_iter()
    .find_map(|(binary, cellar)| {
        let real = Path::new(binary).canonicalize().ok()?;
        (real.starts_with(cellar) && real.is_file() && Path::new("/usr/bin/sandbox-exec").is_file())
            .then_some(real)
    })
}

fn model_path(data: &Path) -> Option<PathBuf> {
    let dir = data.join("voice-models");
    if !dir.symlink_metadata().is_ok_and(|entry| entry.is_dir()) {
        return None;
    }
    let file = dir.join(MODEL);
    let meta = file.symlink_metadata().ok()?;
    (meta.is_file() && meta.len() == SIZE).then_some(file)
}

pub fn status(data: &Path) -> SetupStatus {
    if executable().is_none() {
        SetupStatus::RuntimeMissing
    } else if model_path(data).is_none() {
        SetupStatus::ModelMissing
    } else {
        SetupStatus::ReadyToVerify
    }
}

impl Whisper {
    pub(super) async fn verified(data: &Path) -> Result<Self> {
        let runtime =
            executable().ok_or("Install the supported whisper.cpp CLI before recording.")?;
        let model =
            model_path(data).ok_or("The approved multilingual Whisper Base model is missing.")?;
        let source = model.clone();
        tokio::task::spawn_blocking(move || verify_model(&source))
            .await
            .map_err(|_| "Cannot verify the Whisper model.")??;
        Ok(Self { runtime, model })
    }
}

fn verify_model(path: &Path) -> Result<()> {
    let mut file = std::fs::File::open(path).map_err(|_| "Cannot open the local Whisper model.")?;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 65_536];
    let mut total = 0;
    loop {
        let bytes = file
            .read(&mut buffer)
            .map_err(|_| "Cannot read the local Whisper model.")?;
        if bytes == 0 {
            break;
        }
        total += bytes as u64;
        if total > SIZE {
            return Err("Whisper model size does not match.".into());
        }
        hash.update(&buffer[..bytes]);
    }
    if total != SIZE
        || hash
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
            != SHA256
    {
        return Err("The local Whisper model does not match the approved SHA-256.".into());
    }
    Ok(())
}

fn wave_header(bytes: u32) -> Vec<u8> {
    let mut header = b"RIFF".to_vec();
    header.extend((bytes + 36).to_le_bytes());
    header.extend(b"WAVEfmt ");
    header.extend(16_u32.to_le_bytes());
    header.extend(1_u16.to_le_bytes()); // PCM
    header.extend(1_u16.to_le_bytes()); // mono
    header.extend(16_000_u32.to_le_bytes());
    header.extend(32_000_u32.to_le_bytes());
    header.extend(2_u16.to_le_bytes());
    header.extend(16_u16.to_le_bytes());
    header.extend(b"data");
    header.extend(bytes.to_le_bytes());
    header
}

impl Recognizer for Whisper {
    async fn transcribe(
        &self,
        pcm: &[u8],
        language: Language,
        cancel: &CancellationToken,
    ) -> Result<String> {
        if pcm.len() < 3200 || pcm.len() > super::MAX_PCM || !pcm.len().is_multiple_of(2) {
            return Err("There is no usable audio to transcribe.".into());
        }
        let mut process = native::local_command(&self.runtime, true)
            .args(["-m"])
            .arg(&self.model)
            .args([
                "-f",
                "-",
                "-l",
                language.code(),
                "-t",
                "4",
                "-nt",
                "-np",
                // stdin has output name "-" in whisper.cpp 1.9.5. Select
                // its text writer explicitly so stdout carries only the result.
                "-otxt",
                "-of",
                "-",
                "-ng",
                "-bs",
                "1",
            ])
            .spawn()
            .map_err(|_| "Cannot start offline recognition.")?;
        let mut input = process
            .stdin
            .take()
            .ok_or("Invalid recognition input pipe.")?;
        let stdout = process
            .stdout
            .take()
            .ok_or("Invalid recognition output pipe.")?;
        let header = wave_header(pcm.len() as u32);
        let mut transcript = Zeroizing::new(Vec::new());
        let result = tokio::select! {
            biased;
            _ = cancel.cancelled() => Err("Recognition cancelled."),
            result = tokio::time::timeout(Duration::from_secs(60), async {
                let send = async {
                    input.write_all(&header).await?;
                    input.write_all(pcm).await?;
                    drop(input);
                    Ok::<_, std::io::Error>(())
                };
                let mut bounded = stdout.take(16_385);
                tokio::try_join!(send, bounded.read_to_end(&mut transcript))?;
                if transcript.len() > 16_384 { return Err(std::io::Error::other("bounded transcript")); }
                process.wait().await
            }) => match result {
                Ok(Ok(status)) if status.success() => Ok(()),
                Ok(_) => Err("Offline recognition failed."),
                Err(_) => Err("Offline recognition timed out."),
            }
        };
        if let Err(error) = result {
            native::stop(&mut process).await;
            return Err(error.into());
        }
        let raw = std::str::from_utf8(&transcript).map_err(|_| "Invalid transcript encoding.")?;
        let cleaned = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        if cleaned.is_empty() || cleaned.chars().any(char::is_control) {
            return Err("No usable speech was recognized.".into());
        }
        Ok(cleaned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_bounded_mono_pcm_header_and_rejects_wrong_model() {
        let header = wave_header(6400);
        assert_eq!(&header[..4], b"RIFF");
        assert_eq!(&header[24..28], &16_000_u32.to_le_bytes());
        assert_eq!(&header[40..44], &6400_u32.to_le_bytes());
        let unknown = tempfile::NamedTempFile::new().unwrap();
        assert!(verify_model(unknown.path()).is_err());
    }
}

#[cfg(all(test, target_os = "macos"))]
#[tokio::test]
#[ignore = "Requires the verified model in the disposable voice profile and synthetic Apple speech"]
async fn bilingual_synthetic_dictation() {
    let data = std::env::var_os("CONTINUUM_VOICE_FIXTURE_PROFILE").unwrap();
    let profile = Path::new(&data);
    assert_eq!(
        profile.file_name().unwrap(),
        crate::validation_profile::IDENTIFIER
    );
    let scratch = tempfile::tempdir().unwrap();
    let recognizer = Whisper::verified(profile).await.unwrap();
    for (language, voice, expected) in [
        (
            Language::En,
            "Samantha",
            "The library opens at nine on Monday morning.",
        ),
        (
            Language::Es,
            "Monica",
            "La biblioteca abre a las nueve el lunes por la mañana.",
        ),
    ] {
        let pcm = synthetic_pcm(&scratch.path().join("fixture.wav"), voice, expected);
        let cancellation = CancellationToken::new();
        let started = std::time::Instant::now();
        let actual = recognizer
            .transcribe(&pcm, language, &cancellation)
            .await
            .unwrap();
        let normalize = |text: &str| {
            text.split(|c: char| !c.is_alphanumeric())
                .filter(|word| !word.is_empty())
                .map(str::to_lowercase)
                .collect::<Vec<_>>()
        };
        let reference = normalize(expected);
        let observed = normalize(&actual);
        let mut costs = (0..=observed.len()).collect::<Vec<_>>();
        for (i, word) in reference.iter().enumerate() {
            let mut diagonal = costs[0];
            costs[0] = i + 1;
            for (j, actual) in observed.iter().enumerate() {
                let old = costs[j + 1];
                costs[j + 1] = (old + 1)
                    .min(costs[j] + 1)
                    .min(diagonal + usize::from(word != actual));
                diagonal = old;
            }
        }
        let word_errors = costs[observed.len()];
        println!("VOICE_ASR {voice}: {} ms audio, {} ms recognition, {word_errors}/{} word errors, {actual}", pcm.len() / 32, started.elapsed().as_millis(), reference.len());
        assert!(word_errors * 4 <= reference.len());
        let interrupted = CancellationToken::new();
        let trigger = interrupted.clone();
        let cancel = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(25)).await;
            trigger.cancel();
        });
        let cancel_start = std::time::Instant::now();
        let result = recognizer.transcribe(&pcm, language, &interrupted).await;
        cancel.await.unwrap();
        assert_eq!(result.unwrap_err(), "Recognition cancelled.");
        println!(
            "VOICE_CANCEL {voice} {} ms including the 25 ms delay",
            cancel_start.elapsed().as_millis()
        );
    }
    assert!(!profile.join("voice-models/fixture.wav").exists());
}

#[cfg(all(test, target_os = "macos"))]
fn synthetic_pcm(wave: &Path, voice: &str, expected: &str) -> Vec<u8> {
    assert!(std::process::Command::new("/usr/bin/say")
        .args([
            "-v",
            voice,
            "--file-format=WAVE",
            "--data-format=LEI16@16000",
            "-o"
        ])
        .arg(wave)
        .arg(expected)
        .status()
        .unwrap()
        .success());
    let bytes = std::fs::read(wave).unwrap();
    assert_eq!(&bytes[..4], b"RIFF");
    let mut format_verified = false;
    let mut offset = 12;
    let pcm = loop {
        let name = &bytes[offset..offset + 4];
        let size = u32::from_le_bytes(bytes[offset + 4..offset + 8].try_into().unwrap()) as usize;
        let value = &bytes[offset + 8..offset + 8 + size];
        if name == b"fmt " {
            assert_eq!(&value[..8], &[1, 0, 1, 0, 128, 62, 0, 0]);
            assert_eq!(&value[14..16], &[16, 0]);
            format_verified = true;
        }
        if name == b"data" {
            break value;
        }
        offset += 8 + size + size % 2;
    };
    assert!(format_verified);
    pcm.to_vec()
}

#[cfg(all(test, target_os = "macos"))]
#[tokio::test]
#[ignore = "Uses a disposable DB, the pinned model, the signed Apple audio worker and a loaded loopback Chat model"]
async fn live_fixture_to_chat_and_local_synthesis() {
    use crate::{
        chat,
        db::Database,
        provider::{ModelConfig, ProviderManager},
    };
    let data = std::env::var_os("CONTINUUM_VOICE_FIXTURE_PROFILE").unwrap();
    let profile = Path::new(&data);
    assert_eq!(
        profile.file_name().unwrap(),
        crate::validation_profile::IDENTIFIER
    );
    let worker = std::path::PathBuf::from(std::env::var_os("CONTINUUM_AUDIO_VALIDATION").unwrap());
    let scratch = tempfile::tempdir().unwrap();
    let db = Database::open(&scratch.path().join("continuum.sqlite3")).unwrap();
    let pcm = synthetic_pcm(
        &scratch.path().join("fixture.wav"),
        "Samantha",
        "Please reply with only these words. The sky is blue.",
    );
    let recognizer = Whisper::verified(profile).await.unwrap();
    let started = std::time::Instant::now();
    let text = recognizer
        .transcribe(&pcm, Language::En, &CancellationToken::new())
        .await
        .unwrap();
    let recognition = started.elapsed();
    assert!(text.to_lowercase().contains("the sky is blue"));
    let manager = ProviderManager::new().unwrap();
    let generation = chat::Generation::default();
    let config = ModelConfig {
        model: std::env::var("CONTINUUM_MEMORY_VALIDATION_MODEL").unwrap(),
        output_limit: Some(128),
        ..Default::default()
    };
    let session = chat::create(&db, "chat", None).unwrap();
    let response = std::cell::Cell::new(None);
    let first = std::cell::Cell::new(None);
    let chat_start = std::time::Instant::now();
    let status = chat::generate(
        &db,
        &manager,
        &generation,
        |event| {
            match event {
                chat::Event::Started { assistant_id, .. } => response.set(Some(assistant_id)),
                chat::Event::Text { .. } if first.get().is_none() => {
                    first.set(Some(chat_start.elapsed()))
                }
                _ => (),
            };
            Ok(())
        },
        session,
        Some(text),
        config,
    )
    .await
    .unwrap();
    assert_eq!(status, "complete");
    let (actual_session, phrases) =
        super::speech::approved_reply(&db, response.get().unwrap()).unwrap();
    assert_eq!(actual_session, session);
    assert_eq!(
        phrases.join(" ").trim_end_matches('.').to_lowercase(),
        "the sky is blue"
    );
    let mut child = native::local_command(&worker, true)
        .arg("probe")
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(&serde_json::to_vec(&serde_json::json!({
        "voice":super::settings::EN_VOICE,"text":phrases.join(" "),"rate":1,"volume":1,"pitch":1
    })).unwrap()).await.unwrap();
    let mut out = tokio::io::BufReader::new(child.stdout.take().unwrap());
    let event = tokio::time::timeout(
        Duration::from_secs(10),
        native::event(&mut out, &mut Vec::new()),
    )
    .await
    .unwrap()
    .unwrap();
    assert!(child.wait().await.unwrap().success());
    let Some(native::NativeEvent::Probe {
        frames,
        sample_rate,
        peak,
    }) = event
    else {
        panic!("No PCM came from the local speech engine");
    };
    assert!(frames > 1000 && peak > 0.01);
    assert_eq!(chat::messages(&db, session).unwrap().len(), 2);
    println!("VOICE_LIVE audio_ms={} recognition_ms={} first_token_ms={} synthesized_frames={frames} sample_rate={sample_rate} full_pcm_ms={}",
        pcm.len()/32,recognition.as_millis(),first.get().unwrap().as_millis(),started.elapsed().as_millis());
}
