# Voice Validation 001

**Status** · PARTIAL. Continuum 0.8.0 Alpha on Apple Silicon macOS with 24 GiB unified memory. Native playback, interruption, settings persistence and validation-profile isolation were exercised. The supported recognizer binary was present. The required multilingual model weights were absent and were not downloaded.

## Reproduce

Build both variants from the same checkout with a local ad-hoc signature. Run the preflight for every validation launch. It verifies local signatures and prints the resolved database path.

```sh
APPLE_SIGNING_IDENTITY=- npm run tauri build -- --bundles app
APPLE_SIGNING_IDENTITY=- npm run tauri build -- --bundles app --config tools/voice/validation.config.json

validation="$PWD/src-tauri/target/release/bundle/macos/Continuum Voice Validation.app"
CONTINUUM_CHECK_ONLY=1 tools/voice/launch-validation.sh "$validation"
tools/voice/launch-validation.sh "$validation"

CONTINUUM_AUDIO_VALIDATION="$validation/Contents/MacOS/continuum-audio" \
  cargo test --manifest-path src-tauri/Cargo.toml --locked \
  voice::native::offline_apple_synthesis_yields_nonempty_pcm_for_english_and_spanish \
  -- --ignored --exact --nocapture
```

The validation app identifier is `dev.posho.continuum.voicevalidation` and the database is `~/Library/Application Support/dev.posho.continuum.voicevalidation/continuum.sqlite3`. Startup checks run before database open, instance locking and migrations. The launch script rejected the production bundle before opening it. Temporary-path regression tests rejected an unprepared directory, production paths, symlinks and hard-linked database files. The disposable database passed SQLite integrity and foreign-key checks on schema 013. After restart it contained the chosen Spanish language and Mentor voice preference, zero conversations, zero messages and zero audio files. The normal database was never opened for validation.

## Evidence

| Check | Observed result |
| --- | --- |
| Signed offline synthesis probe | Both voices returned non-silent 22,050 Hz PCM from the packaged helper with direct network access denied. The process environment was cleared. |
| Native English and Spanish previews | Samantha and Mónica each showed Speaking and Playback complete. Start and completion came from Apple playback callbacks. No human listening or acoustic loopback measurement was performed. |
| Native playback interruption | Stop on an active Spanish preview returned Interrupted and re-enabled Preview. |
| Native settings and restart | English was switched to Spanish. Mentor selected Samantha while the language-based default stayed Mónica. Language and voice preferences survived restart. Automatic send and playback were off. |
| Native capture gate | Missing weights disabled the record control. macOS permission stayed undetermined. Voice Mode stayed idle. |
| Native UI | Voice Mode, settings, accessibility labels, collapsed sidebar and resized view were checked. Composer and status bar remained visible in the checked layouts. Exact minimum-size and full VoiceOver validation remain open. |
| Regression | 153 regular Rust tests, 14 frontend tests, 10 real VM scenarios and one independent native audio test covering both voices passed. Formatting, strict Clippy and local signature verification passed. Both native builds were produced. |

The first native package used super-compact identifiers exposed by the Swift interpreter and rejected by the packaged executable. The fixed worker enumerates installed voices and offers only the compact identifiers qualified in the signed bundle.

| Fixture | Generated duration | Sample rate | Peak signal | Worker wall time | Maximum RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| Samantha · “The weather is clear this morning.” | 1.74 s (38,410 frames) | 22,050 Hz | 0.752 | 0.70 s | 45.3 MiB |
| Mónica · “Buenos días. El cielo está despejado.” | 2.46 s (54,202 frames) | 22,050 Hz | 0.558 | 0.47 s | 45.7 MiB |

The table reports one run per fixture measured with `/usr/bin/time -l` and the packaged helper. It measures generation of the full clip in memory and excludes the private memory of speech services. Host occupied swap was unchanged at 838.75 MiB over the pair. A separate typed Rust fixture took 801 ms and 449 ms. Acoustic and end-to-end conversational latencies remain unmeasured.

## Pending

Authorize and verify the exact model artifact in [Voice Engine](VOICE_ENGINE.md). Use synthetic or explicitly authorized spoken fixtures to cover selected microphone capture, TCC denial, device removal, cancellation during recognition, Spanish and English word error rates, mixed technical vocabulary, editing, submission through local Chat, first model token, speech audible latency, end-to-end and peak memory. Recheck the disposable storage after each run. Permission denial and disconnect handling are implemented but require a real device check. No Genesis 010 or Lexicon & Presence work was started.

## Recognition continuation

The upstream MIT artifact at the pinned revision matched **147,951,465 bytes** and SHA-256 `60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe`. It is stored only under the disposable profile's `voice-models`. No additional models were downloaded. [Upstream artifact metadata](https://huggingface.co/ggerganov/whisper.cpp/blob/fb5ed9369c26eaf08392504d8446da431e0fffb9/ggml-base.bin)

Whisper.cpp 1.9.5 accepted WAV over stdin but returned empty stdout until its text writer was selected with `-otxt -of -`. The provider now captures only bounded text from stdout. It creates no transcript file. Tests generated two known synthetic utterances and exercised the same recognizer, with direct network access denied and four CPU threads. Temporary fixture audio was scoped to the test directory and removed when it closed.

| Synthetic fixture | Audio | Recognition | Strict word errors | CLI maximum RSS |
| --- | ---: | ---: | ---: | ---: |
| English | 2.566 s | 684 ms | 1/8 · 12.5% | 326.5 MiB |
| Spanish | 3.317 s | 672 ms | 2/11 · 18.2% | 325.8 MiB |

The independent edit-distance counter ignored punctuation and case. It kept numeral normalization out of the main score. English rendered “nine” as “9”. Spanish rendered “el lunes” as “elunes”. Sample size is one utterance per language. The measured test returned from cancellation after 28–29 ms, including a 25 ms scheduled delay. RSS was measured separately with the same argument set. No claim is made about accuracy on physical input.

```sh
CONTINUUM_VOICE_FIXTURE_PROFILE="$HOME/Library/Application Support/dev.posho.continuum.voicevalidation" \
  cargo test --manifest-path src-tauri/Cargo.toml --locked \
  voice::whisper::bilingual_synthetic_dictation -- --ignored --exact --nocapture
```

Physical capture, the native permission prompt, human dictation editing and the full microphone-to-Chat flow still require a supervised capture. This section supersedes the earlier missing-model blocker.

## Application-level continuation on 0.8.1

A separate test used a 3.283-second synthetic English WAV, real Whisper transcription, a disposable SQLite conversation and the already loaded Qwen2.5-Coder 7B model. The completed Chat reply passed playback eligibility checks. The signed audio worker synthesized 24,842 PCM frames at 22,050 Hz. Recognition took 712 ms, first visible model content took 121 ms, and the prepared-fixture-to-full-PCM chain took 1,509 ms. The test used the application backend with no native input gesture or audible output measurement. Physical mic, permission and editable dictation remain open.
