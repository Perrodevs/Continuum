# Voice Engine

Continuum 0.8.0 Alpha adds opt-in voice controls to Chat on macOS. Open **Voice Settings**, choose a microphone and recognition language, and save the preferences. **Voice Mode** in the Chat composer opens dictation and voice conversation. Record with an explicit start or hold-to-talk gesture. Review and edit the result before handing it to Chat. Automatic submission applies only to the explicitly selected voice conversation mode and requires its own preference.

| Function | Backend | Scope |
| --- | --- | --- |
| Recognition | Offline whisper.cpp CLI with multilingual Whisper Base | Spanish or English selected explicitly. The runtime was detected on this Mac. The authorized weights passed the bilingual synthetic fixture. Physical microphone input remains pending. |
| Synthesis | macOS AVSpeechSynthesizer | Installed compact Samantha (en-US) and Mónica (es-ES). The operating system selects the output device. Rate, volume, pitch, preview and cancellation are configurable. |
| Kokoro | Evaluated as an alternative | Apache-2.0 model. It would require a separate model, dependencies and offline validation. |
| Piper | Evaluated as an alternative | GPL-3.0-or-later runtime. Each voice has separate licensing requirements. A packaged runtime would need its own distribution review. |

Automatic playback uses only eligible completed Chat replies. Playback is half duplex and each new recording requires a gesture. There is no wake word. A personality can select a voice or rate. An explicit global voice or rate takes precedence over these preferences. Pitch and volume are playback controls. The native backend does not expose an emotional style.

## Recognition setup

Use a supported Apple Silicon macOS build and the existing Homebrew whisper.cpp CLI from its canonical Cellar path. The available runtime was 1.9.5. Continuum restricts the CLI to four CPU threads with GPU disabled to avoid competing with a loaded local language model. Whisper.cpp supports Apple Silicon acceleration outside this default. Engine and model stay unloaded between runs.

When setting up a new profile after authorization, use the upstream MIT-licensed [multilingual Whisper Base file](https://huggingface.co/ggerganov/whisper.cpp/resolve/fb5ed9369c26eaf08392504d8446da431e0fffb9/ggml-base.bin). Size **147,951,465 bytes**, SHA-256 `60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe`. The [upstream estimate](https://github.com/ggml-org/whisper.cpp#memory-usage) for working memory is approximately 388 MB. Keep the file in `voice-models/ggml-base.bin` inside the intended app data directory, outside Git. Continuum checks the size and SHA-256 before microphone activation. Two synthetic utterances have recorded word error rates. Physical input, mixed language and technical vocabulary remain unmeasured. There is no cloud fallback.

Use the separate profile for validation. [Audio privacy](AUDIO_PRIVACY.md) · [Validation](VOICE_VALIDATION_001.md) · [Kokoro upstream](https://huggingface.co/hexgrad/Kokoro-82M) · [Piper licensing](https://github.com/OHF-Voice/piper1-gpl/blob/main/docs/LICENSING.md)
