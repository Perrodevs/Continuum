mod native;
mod settings;
mod speech;
pub(crate) mod whisper;

use crate::{
    chat::Generation,
    db::{Database, Result},
    execution::runtime,
    intelligence::{resources, Scheduler},
};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
pub use settings::{load, save, Language, Settings};
use speech::Synthesizer;
use std::{
    collections::VecDeque,
    path::Path,
    sync::Mutex,
    time::{Duration, Instant},
};
use tokio::io::BufReader;
use tokio_util::sync::CancellationToken;
use whisper::Recognizer;
use zeroize::Zeroizing;

const MAX_PCM: usize = 32_000 * 30;
const SPEECH_RMS: f32 = 0.012;
const METER_GAIN: f32 = 3.0;
const SHARED_SLOT: i64 = -2;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    Authorized,
    Undetermined,
    Denied,
    Restricted,
    Unavailable,
}

#[derive(Deserialize, Serialize)]
pub struct Device {
    id: String,
    name: String,
    #[serde(default)]
    is_default: bool,
}
#[derive(Deserialize, Serialize)]
pub struct Voice {
    id: String,
    name: String,
    language: String,
}

#[derive(Serialize)]
pub struct Inventory {
    permission: Permission,
    devices: Vec<Device>,
    voices: Vec<Voice>,
    recognition: whisper::SetupStatus,
    detail: Option<String>,
    speech_level: f32,
}

pub async fn inventory(data: &Path) -> Inventory {
    let recognition = whisper::status(data);
    match native::inventory().await {
        Ok((permission, devices, voices)) => Inventory {
            permission,
            devices,
            voices,
            recognition,
            detail: None,
            speech_level: SPEECH_RMS * METER_GAIN,
        },
        Err(error) => Inventory {
            permission: Permission::Unavailable,
            devices: vec![],
            voices: vec![],
            recognition,
            detail: Some(error),
            speech_level: SPEECH_RMS * METER_GAIN,
        },
    }
}

// Public events are safe for future Presence consumers. No PCM, provider payload or transcript travels here.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Idle,
    RequestingPermission,
    Listening,
    Transcribing,
    Speaking,
    Interrupted,
    Error,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    State { phase: Phase },
    InputLevel { level: f32 },
    OutputLevel { level: Option<f32> },
}

struct Operation {
    id: i64,
    stop: CancellationToken,
    cancel: CancellationToken,
    capture: bool,
}

#[derive(Default)]
struct Operations {
    active: Option<Operation>,
    early_stops: VecDeque<(i64, bool)>,
}

#[derive(Default)]
pub struct Manager(Mutex<Operations>, std::sync::atomic::AtomicBool);

struct Ticket<'a> {
    manager: &'a Manager,
    stop: CancellationToken,
    cancel: CancellationToken,
}

impl Drop for Ticket<'_> {
    fn drop(&mut self) {
        if let Ok(mut active) = self.manager.0.lock() {
            active.active = None;
        }
    }
}

impl Manager {
    fn enter(&self, id: i64, capture: bool) -> Result<Ticket<'_>> {
        if id <= 0 {
            return Err("Invalid voice request.".into());
        }
        let mut active = self.0.lock().map_err(|_| "Voice state is unavailable.")?;
        if self.1.load(std::sync::atomic::Ordering::Acquire) {
            return Err("Voice Engine is shutting down.".into());
        }
        if active.active.is_some() {
            return Err("Stop the current voice operation first.".into());
        }
        let stop = CancellationToken::new();
        let cancel = CancellationToken::new();
        let early = &mut active.early_stops;
        let queued = early.iter().position(|(request, _)| *request == id);
        if let Some((_, was_cancelled)) = queued.and_then(|index| early.remove(index)) {
            if was_cancelled {
                cancel.cancel();
            } else if capture {
                stop.cancel();
            }
        }
        active.active = Some(Operation {
            id,
            capture,
            stop: stop.clone(),
            cancel: cancel.clone(),
        });
        Ok(Ticket {
            manager: self,
            stop,
            cancel,
        })
    }

    pub fn stop(&self, id: i64, cancel: bool) -> Result<()> {
        let mut state = self.0.lock().map_err(|_| "Voice state is unavailable.")?;
        if let Some(active) = state.active.as_ref().filter(|operation| operation.id == id) {
            if cancel {
                active.cancel.cancel();
            } else if active.capture {
                active.stop.cancel();
            }
        } else if id > 0 {
            // A Stop IPC may arrive before its matching asynchronous audio request.
            let early = &mut state.early_stops;
            if let Some((_, cancelled)) = early.iter_mut().find(|(request, _)| *request == id) {
                *cancelled |= cancel;
            } else {
                if early.len() == 32 {
                    early.pop_front();
                }
                early.push_back((id, cancel));
            }
        }
        Ok(())
    }

    /// Refuse further audio requests while the current helper is being reaped.
    pub fn begin_shutdown(&self) -> bool {
        self.1.store(true, std::sync::atomic::Ordering::Release);
        let Ok(active) = self.0.lock() else {
            return false;
        };
        if let Some(operation) = active.active.as_ref() {
            operation.cancel.cancel();
            return true;
        }
        false
    }

    pub async fn wait_for_idle(&self, limit: Duration) -> bool {
        tokio::time::timeout(limit, async {
            while self.0.lock().is_ok_and(|active| active.active.is_some()) {
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
        })
        .await
        .is_ok()
    }

    pub fn cancel_active(&self) {
        if let Ok(active) = self.0.lock() {
            if let Some(operation) = active.active.as_ref() {
                operation.cancel.cancel();
            }
        }
    }
}

pub struct Services<'a> {
    pub db: &'a Database,
    pub data: &'a Path,
    pub scheduler: &'a Scheduler,
    pub generation: &'a Generation,
    pub runtime: &'a runtime::Manager,
}

impl Services<'_> {
    fn admit(&self) -> Result<()> {
        self.runtime.when_idle(|| {
            resources::admit(&resources::sample(), false).map_err(|_| {
                "Voice could not start because macOS reports elevated memory pressure.".into()
            })
        })
    }

    fn enabled(&self) -> Result<Settings> {
        let settings = load(self.db)?;
        if !settings.enabled {
            return Err("Enable Voice Engine in Voice Settings first.".into());
        }
        Ok(settings)
    }
}

#[derive(Debug, Serialize)]
pub struct Transcript {
    text: String,
    audio_ms: u64,
    recognition_ms: u64,
}

impl Manager {
    pub async fn record(
        &self,
        services: Services<'_>,
        id: i64,
        emit: impl Fn(Event) -> Result<()>,
    ) -> Result<Option<Transcript>> {
        let settings = services.enabled()?;
        let ticket = self.enter(id, true)?;
        let result = async {
            if ticket.cancel.is_cancelled() || ticket.stop.is_cancelled() {
                return Ok(None);
            }
            services.admit()?;
            let (_active, _) = services.generation.start(SHARED_SLOT)?;
            let recognizer = whisper::Whisper::verified(services.data).await?;
            if ticket.cancel.is_cancelled() || ticket.stop.is_cancelled() {
                return Ok(None);
            }
            let Some(pcm) = capture(&settings, &ticket, &emit).await? else {
                return Ok(None);
            };
            if ticket.cancel.is_cancelled() {
                return Ok(None);
            }
            services.admit()?;
            emit(Event::State {
                phase: Phase::Transcribing,
            })?;
            let started = Instant::now();
            let text = recognizer
                .transcribe(&pcm.bytes, settings.language, &ticket.cancel)
                .await?;
            Ok(Some(Transcript {
                text,
                audio_ms: pcm.duration_ms(),
                recognition_ms: millis(started),
            }))
        }
        .await;
        if ticket.cancel.is_cancelled() {
            emit(Event::State {
                phase: Phase::Interrupted,
            })?;
            return Ok(None);
        }
        emit(Event::State {
            phase: if result.is_err() {
                Phase::Error
            } else if matches!(&result, Ok(None)) {
                Phase::Interrupted
            } else {
                Phase::Idle
            },
        })?;
        result
    }

    pub async fn speak(
        &self,
        services: Services<'_>,
        id: i64,
        preview: bool,
        response: Option<i64>,
        profile: Option<&str>,
        emit: impl Fn(Event) -> Result<()>,
    ) -> Result<bool> {
        let settings = services.enabled()?;
        let ticket = self.enter(id, false)?;
        let result = async {
            let selection;
            let phrases;
            let profile = match (preview, response) {
                (true, None) => {
                    let (voice, _) = settings.effective(profile);
                    phrases = vec![speech::sample(voice).into()];
                    profile
                }
                (false, Some(message)) if settings.auto_play => {
                    let (session, reply) = speech::approved_reply(services.db, message)?;
                    selection = crate::personality::resolve(
                        &*services.db.lock()?,
                        crate::personality::Scope::Conversation(session),
                    )?;
                    phrases = reply;
                    Some(selection.profile_id())
                }
                _ => return Err("Playback was not enabled for this request.".into()),
            };
            let (voice, rate) = settings.effective(profile);
            let deadline = Instant::now() + Duration::from_secs(90);
            let (_queue, (_active, _)) = tokio::select! {
                biased;
                _ = ticket.cancel.cancelled() => return Ok(false),
                slot = services.scheduler.model_slot(services.generation, SHARED_SLOT) => slot?,
            };
            let apple = speech::Apple(&settings);
            for phrase in phrases {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err("Speech session reached its time limit.".into());
                }
                services.admit()?;
                apple
                    .speak(&phrase, (voice, rate), remaining, &ticket.cancel, &emit)
                    .await?;
            }
            Ok(true)
        }
        .await;
        if ticket.cancel.is_cancelled() {
            emit(Event::State {
                phase: Phase::Interrupted,
            })?;
            return Ok(false);
        }
        emit(Event::State {
            phase: if result.is_err() {
                Phase::Error
            } else {
                Phase::Idle
            },
        })?;
        result
    }
}

fn millis(start: Instant) -> u64 {
    start.elapsed().as_millis() as u64
}

struct Audio {
    bytes: Zeroizing<Vec<u8>>,
    heard: bool,
    silent_bytes: usize,
}

impl Audio {
    fn new() -> Self {
        Self {
            bytes: Zeroizing::new(Vec::with_capacity(MAX_PCM)),
            heard: false,
            silent_bytes: 0,
        }
    }

    fn duration_ms(&self) -> u64 {
        self.bytes.len() as u64 / 32
    }

    fn push(&mut self, pcm: &[u8], settings: &Settings) -> Result<(f32, bool)> {
        if pcm.is_empty() || !pcm.len().is_multiple_of(2) || pcm.len() > 16_384 {
            return Err("Invalid microphone sample packet.".into());
        }
        let count = pcm.len() / 2;
        let squared: f32 = pcm
            .as_chunks::<2>()
            .0
            .iter()
            .map(|bytes| {
                let sample = f32::from(i16::from_le_bytes(*bytes)) / 32_768.0;
                sample * sample
            })
            .sum();
        let rms = (squared / count as f32).sqrt();
        if rms >= SPEECH_RMS {
            self.heard = true;
            self.silent_bytes = 0;
        } else if self.heard {
            self.silent_bytes += pcm.len();
        }
        let remaining = MAX_PCM - self.bytes.len();
        self.bytes
            .extend_from_slice(&pcm[..pcm.len().min(remaining)]);
        let complete = self.bytes.len() == MAX_PCM
            || (settings.vad
                && self.heard
                && self.silent_bytes >= settings.vad_silence_ms as usize * 32);
        Ok(((rms * METER_GAIN).min(1.0), complete))
    }
}

async fn capture(
    settings: &Settings,
    ticket: &Ticket<'_>,
    emit: &impl Fn(Event) -> Result<()>,
) -> Result<Option<Audio>> {
    let mut child = native::worker(
        "capture",
        Some(serde_json::json!({"device":settings.input_device})),
    )
    .await?;
    let mut stdout = BufReader::new(child.stdout.take().ok_or("Invalid capture stream.")?);
    let mut buffer = Zeroizing::new(Vec::new());
    let mut audio = Audio::new();
    let mut recording_started: Option<Instant> = None;
    let mut requesting = false;
    let mut meter = Instant::now();
    let exit = loop {
        let limit =
            recording_started.map(|start| Duration::from_secs(30).saturating_sub(start.elapsed()));
        if limit.is_some_and(|time| time.is_zero()) {
            break Ok(());
        }
        let wait = limit.map_or(Duration::from_secs(45), |time| {
            time.min(Duration::from_secs(4))
        });
        let next = tokio::select! {
            biased;
            _ = ticket.cancel.cancelled() => break Ok(()),
            _ = ticket.stop.cancelled() => break Ok(()),
            next = tokio::time::timeout(wait, native::event(&mut stdout, &mut buffer)) => next
        };
        match next {
            Ok(Ok(Some(native::NativeEvent::RequestingPermission)))
                if !requesting && recording_started.is_none() =>
            {
                requesting = true;
                if let Err(error) = emit(Event::State {
                    phase: Phase::RequestingPermission,
                }) {
                    break Err(error);
                }
            }
            Ok(Ok(Some(native::NativeEvent::Listening))) if recording_started.is_none() => {
                recording_started = Some(Instant::now());
                if let Err(error) = emit(Event::State {
                    phase: Phase::Listening,
                }) {
                    break Err(error);
                }
            }
            Ok(Ok(Some(native::NativeEvent::Samples { pcm }))) => {
                let pcm = Zeroizing::new(pcm);
                if recording_started.is_none() {
                    continue;
                }
                let decoded = match STANDARD.decode(pcm.as_bytes()) {
                    Ok(pcm) => Zeroizing::new(pcm),
                    Err(_) => break Err("Invalid microphone packet encoding.".into()),
                };
                let (level, complete) = match audio.push(&decoded, settings) {
                    Ok(value) => value,
                    Err(error) => break Err(error),
                };
                if complete {
                    break Ok(());
                }
                if meter.elapsed() >= Duration::from_millis(60) {
                    meter = Instant::now();
                    if let Err(error) = emit(Event::InputLevel { level }) {
                        break Err(error);
                    }
                }
            }
            Ok(Ok(Some(native::NativeEvent::Error { code }))) => {
                break Err(native::failure(&code).into())
            }
            Ok(Err(error)) => break Err(error),
            Err(_)
                if recording_started
                    .is_some_and(|start| start.elapsed() >= Duration::from_secs(30)) =>
            {
                break Ok(())
            }
            Err(_) => {
                break Err("The microphone stopped producing data or permission timed out.".into())
            }
            _ => break Err("Audio capture disconnected.".into()),
        }
    };
    native::stop(&mut child).await;
    exit?;
    finish_capture(
        audio,
        recording_started.is_some(),
        ticket.stop.is_cancelled(),
        ticket.cancel.is_cancelled(),
    )
}

fn finish_capture(
    audio: Audio,
    started: bool,
    stopped: bool,
    cancelled: bool,
) -> Result<Option<Audio>> {
    if cancelled || (stopped && !started) {
        return Ok(None);
    }
    if audio.bytes.is_empty() {
        return Err("The microphone delivered no audio samples.".into());
    }
    if audio.duration_ms() < 100 {
        return Err("The recording was too short to transcribe.".into());
    }
    if !audio.heard {
        return Err("The microphone signal was too low to detect speech.".into());
    }
    Ok(Some(audio))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_before_admission_is_scoped_and_cancel_takes_precedence() {
        let manager = Manager::default();
        manager.stop(1, false).unwrap();
        manager.stop(1, true).unwrap();
        manager.stop(1, false).unwrap();
        manager.stop(2, false).unwrap();
        let unrelated = manager.enter(3, true).unwrap();
        assert!(!unrelated.cancel.is_cancelled() && !unrelated.stop.is_cancelled());
        drop(unrelated);
        let cancelled = manager.enter(1, true).unwrap();
        assert!(cancelled.cancel.is_cancelled());
        drop(cancelled);
        let stopped = manager.enter(2, true).unwrap();
        assert!(stopped.stop.is_cancelled() && !stopped.cancel.is_cancelled());
    }

    #[tokio::test]
    async fn shutdown_cancels_active_audio_and_prevents_new_helpers() {
        let manager = Manager::default();
        let ticket = manager.enter(1, true).unwrap();
        assert!(manager.begin_shutdown());
        assert!(ticket.cancel.is_cancelled());
        assert!(!manager.wait_for_idle(Duration::from_millis(5)).await);
        drop(ticket);
        assert!(manager.wait_for_idle(Duration::from_millis(5)).await);
        assert!(manager.enter(2, false).is_err());
    }

    #[test]
    fn stopping_before_listening_is_distinct_from_silent_capture() {
        assert!(finish_capture(Audio::new(), false, true, false)
            .unwrap()
            .is_none());
        assert!(finish_capture(Audio::new(), true, false, true)
            .unwrap()
            .is_none());
        let settings = Settings::default();
        let error = |pcm: &[u8]| {
            let mut audio = Audio::new();
            if !pcm.is_empty() {
                audio.push(pcm, &settings).unwrap();
            }
            finish_capture(audio, true, true, false).err().unwrap()
        };
        assert_eq!(error(&[]), "The microphone delivered no audio samples.");
        assert_eq!(
            error(&[0; 3198]),
            "The recording was too short to transcribe."
        );
        assert_eq!(
            error(&[137, 1].repeat(1600)),
            "The microphone signal was too low to detect speech."
        );
        let mut audio = Audio::new();
        audio.push(&[138, 1].repeat(1600), &settings).unwrap();
        assert!(finish_capture(audio, true, true, false).unwrap().is_some());
    }

    #[test]
    fn audio_level_vad_and_capture_limit_are_based_on_actual_samples() {
        let silence = [0_u8; 3200];
        let sound = [0, 48].repeat(1600);
        let mut audio = Audio::new();
        let settings = Settings {
            vad: true,
            vad_silence_ms: 400,
            ..Settings::default()
        };
        assert_eq!(audio.push(&silence, &settings).unwrap(), (0.0, false));
        assert!(audio.push(&sound, &settings).unwrap().0 > 0.5);
        for _ in 0..3 {
            assert!(!audio.push(&silence, &settings).unwrap().1);
        }
        assert!(audio.push(&silence, &settings).unwrap().1);
        let settings = Settings::default();
        while audio.bytes.len() < MAX_PCM {
            audio.push(&sound, &settings).unwrap();
        }
        assert_eq!(audio.duration_ms(), 30000);
        assert!(audio.push(&[1], &settings).is_err());
    }

    #[tokio::test]
    async fn recording_preflight_never_activates_audio_when_voice_is_disabled_or_model_is_missing()
    {
        let db = Database::open(Path::new(":memory:")).unwrap();
        let directory = tempfile::tempdir().unwrap();
        let manager = Manager::default();
        let scheduler = Scheduler::default();
        let generation = Generation::default();
        let runtime = runtime::Manager::default();
        let services = || Services {
            db: &db,
            data: directory.path(),
            scheduler: &scheduler,
            generation: &generation,
            runtime: &runtime,
        };
        assert!(manager
            .record(services(), 1, |_| panic!("unexpected audio activity"))
            .await
            .unwrap_err()
            .contains("Enable Voice Engine"));
        let options = Settings {
            enabled: true,
            ..Settings::default()
        };
        save(&db, &options).unwrap();
        let error = manager
            .record(services(), 2, |event| {
                assert!(matches!(
                    event,
                    Event::State {
                        phase: Phase::Error
                    }
                ));
                Ok(())
            })
            .await
            .unwrap_err();
        assert!(
            error.contains("Whisper Base model is missing")
                || error.contains("supported whisper.cpp CLI")
                || error.contains("elevated memory pressure")
        );
        assert!(generation.start(3).is_ok());
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 0);
    }

    #[test]
    fn cancellation_applies_only_to_the_active_ephemeral_request() {
        let manager = Manager::default();
        let ticket = manager.enter(1, true).unwrap();
        assert!(manager.enter(2, false).is_err());
        manager.stop(2, true).unwrap();
        assert!(!ticket.cancel.is_cancelled());
        manager.stop(1, false).unwrap();
        assert!(ticket.stop.is_cancelled() && !ticket.cancel.is_cancelled());
        manager.stop(1, true).unwrap();
        assert!(ticket.cancel.is_cancelled());
        drop(ticket);
        assert!(manager.enter(2, false).is_ok());
    }
}
