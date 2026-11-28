# Native Validation & Stability · 0.8.3 Alpha

Baseline `72a64fd` on `feature/lexicon-presence`. The Voice, Automatic Memory and Lexicon milestones remain historical evidence. All new application runs use the separate `dev.posho.continuum.nativevalidation` identifier and its prepared data directory.

## Independent reviews and fixes

| Review | Observation and response |
| --- | --- |
| Voice and microphone | A controlled parent exited while a pipe remained open; the 0.8.2 helper became a child of PID 1 and stayed alive. The helper now observes its specific parent. Continuum asks active audio work to stop before final shutdown. Early release is handled separately from genuine silence and hold-to-talk accepts the primary button only. |
| Memory and privacy | Explicit project memory could bypass revoked Chat read access. An unqualified remember could also move a project fact into personal memory. Explicit operations now use the current authorized scope. Optional personal suggestion inference checks eligibility and retirement before the request and before persistence. Exact explicit confirmation makes a matching model suggestion eligible for recall. |
| Presence and resources | Appearance could animate with defaults before stored settings loaded and remain stale after restore. A secondary database failure could leave Agent Presence thinking. Terminal read large history rows 2.5 times per second while idle or collapsed. Saved appearance now gates the visualization, plan failure always emits a terminal signal after start, and Terminal polls only during active visible streaming. |

## Observed results

| Check | Result |
| --- | --- |
| Signed bundles | Production and Native Validation both built for Apple Silicon. `codesign --verify --deep --strict` passed. Signing was local ad hoc. Apple notarization was outside this run. The guarded launcher rejected the production identifier. |
| Native restart | Chat and Voice Settings opened on the signed disposable app. A standard Quit ended the original process. Relaunch recovered the fictional memory, its saved Chat reply and the Clean shutdown checkpoint. SQLite still held its source-linked persistence receipt. |
| Physical microphone | The operator clicked Start recording. Voice Mode displayed the macOS memory-pressure refusal before consent or capture. The operator deferred hands-on voice validation to the final application validation. The attached full-desktop screenshot stays outside Git. |
| Synthesis and cancellation | Voice Settings Preview Samantha reported the same memory admission failure. A separate signed, network-denied helper probe emitted nonzero English and Spanish PCM. The synthetic recognition harness transcribed both fixtures and cancelled both runs. Human audibility and active microphone shutdown were outside these observations. |
| Helper lifetime | With the synthetic input pipe held open, the signed 0.8.3 helper stayed alive with its parent and exited within about 7 ms of releasing that parent, including observation overhead. The equivalent 0.8.2 helper became orphaned. |
| Memory and privacy | One native explicit receipt, source-link inspection and restart passed with a fictional fact and no Chat model selected. Regression fixtures cover source-linked suggestions, current scope and authorization, deletions and retirement, contradictions, 15 retrieval expectations, paraphrased and split disclosure attempts and retention through compaction. The Qwen3.5 9B repeat was deferred because macOS reported Warning. |
| Regression | 171 Rust passed, 30 opt-in tests skipped in the default suite. Two opt-in audio tests subsequently passed. All 22 frontend tests passed, as did formatting, strict Clippy, production frontend build, both signed bundles and redacted Gitleaks. The VM scenarios remain prior evidence. |
| Database | Schema 015. The suite exercised verified backup and upgrade from disposable schema 014 and restore. The native disposable database returned `integrity_check=ok` with no foreign-key findings. This milestone adds no migration. |

## Deferred microphone protocol

Use **Continuum Native Validation**. Enable Voice Engine in Voice Settings and open **Voice Mode** in Chat. Choose English for the first run, start recording, respond directly to the macOS microphone dialog, and say “The weather is clear this morning.” Stop and check that the meter reacted to actual speech. Edit the recognized text and select **Use in Chat** to verify the edited value becomes an unsent draft. Repeat with Spanish and “Buenos días. El cielo está despejado.” Use fictional audio only. Test cancellation and quit during recording separately. Denial and recovery require the operator to make the relevant choice in macOS for this validation app. Voice-to-Chat completion additionally requires an admitted local model.

## Boundaries

All test data and transient audio stay in the disposable validation scope. Synthetic speech can exercise the signed audio helper and the offline recognizer. It cannot establish macOS microphone consent, human audibility, physical capture, or native dictation quality. Measured app-process RSS excludes any WebKit helper unless expressly identified.

Prior results remain in [Voice Validation 001](VOICE_VALIDATION_001.md), [Memory Validation 002](MEMORY_VALIDATION_002.md), and [Native Reliability 082](NATIVE_RELIABILITY_082.md).
