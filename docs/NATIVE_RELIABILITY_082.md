# Native reliability review · Continuum 0.8.2 Alpha

The review covers the native voice and memory workflow, discoverability and validation-profile isolation. Historical evidence is identified by version. The native smoke pass used the signed, separately identified **Continuum Presence Validation** app.

## Independent source review

| Area | Evidence and follow-up |
| --- | --- |
| Voice admission | The recorder checks voice availability, resource admission and the verified recognition model before starting the audio helper. The helper asks macOS for consent only from the capture path. Voice Settings inventory and synthesis preview can be tested without capture. |
| Voice lifecycle | The helper waits for `AVAudioEngine.start()` before reporting Listening. Recognition follows capture shutdown. Playback receives start and completion callbacks from the native synthesizer. Voice emits microphone amplitude from PCM during capture and a bounded timeout stops stalled input. |
| Push-to-talk | The 0.8.1 keyboard gesture depended on key release returning to the focused button. 0.8.2 handles keyboard blur and lost pointer capture. Exercise Tab, focus loss, pointer cancellation and quick release against actual capture; verify immediate meter clearance and a settled state. Use Start recording for the initial permission check, since the permission dialog can take focus from a hold gesture. |
| Permission and device messages | 0.8.2 refreshes idle Voice Mode inventory when the window regains focus. Exercise a return from System Settings after changing the permission. “Audio helper unavailable,” “permission blocked,” and “model missing” each need a separate recovery path. |
| Editable dictation | The reviewed transcript is editable and **Use in Chat** moves its current text into an unsent draft. **Send and continue** is a separate gesture in Voice Conversation. Automatic submission is separately enabled in Voice Settings. Verify draft placement and editing with a real microphone to cover the full native path. |
| Memory feedback | Chat has distinct committed, duplicate, candidate, blocked and failed outcomes. The inspect action opens Memory Core. Its scope and source controls are useful for investigation. A future improvement can target the exact receipt from the Chat notice, especially when the relevant record belongs to a project. |
| Navigation | New users currently find model configuration, Voice Settings and Memory Core as sibling destinations. A first-run sequence can make those dependencies discoverable. Keep workspace, recovery and per-operation approval controls accessible in both settings modes. |
| Startup and shutdown | Startup checks the disposable identifier, canonical support directory, marker and protected files before database open or instance locking. Shutdown requests voice cancellation; a microphone held active through quit and its helper termination need an explicit test. |
| Resources | Lexicon uses a fixed ASCII surface and a maximum of 20 updates per second. Its scheduler stops when hidden, out of view, unfocused or reduced motion is active. Check active, hidden and static cases before assigning a resource improvement to the renderer. Prior Whisper fixture measurements were approximately 326 MiB of peak subprocess RSS. [Voice evidence](VOICE_VALIDATION_001.md) |

## Native acceptance pass

1. Verify the signed disposable app and its resolved support directory with `CONTINUUM_CHECK_ONLY=1`. Start the same app with the validation launcher. Use fictional content throughout.
2. Open Chat and Agent at the default size and with the sidebar collapsed. Confirm the visible Presence label in idle. Change each Lexicon mode, switch animation off and return to Chat. Retain focus and text legibility at the narrower layout.
3. Open Voice Mode with Voice Engine disabled. Enable voice only in the disposable profile. Confirm that availability and permission status are separately reported. Preview an installed offline voice and exercise cancellation. Observe actual Speaking and Interrupted evidence.
4. Save a fictional fact through Chat and inspect its committed receipt and message source in Memory Core. Compare its presentation to a duplicate save. Exercise settings save, quit and relaunch. Verify settings and memory persist and the mic begins inactive.
5. During a native comparison, record elapsed startup and repeated idle CPU/RSS samples for the same process tree. Separate foreground animated, motion disabled and background or minimized trials. Keep model inference and compilation outside these measurements. Report WebView helper exposure separately from parent-process samples.
6. For physical validation, have the operator initiate capture in the dedicated app, respond to the macOS permission prompt, and use a harmless fixed phrase. Stop, edit the transcript, and verify **Use in Chat** leaves an unsent draft. Check the listening indicator, meter clearance, cancellation and device recovery. The operator is required for that step because synthetic WAV probes bypass CoreAudio input and macOS consent.

## Native 0.8.2 observations

| Check | Result |
| --- | --- |
| Isolation | The signed bundle was verified before launch. The guarded launcher printed `~/Library/Application Support/dev.posho.continuum.presencevalidation/continuum.sqlite3` on startup and relaunch. |
| First launch and navigation | Presence showed Idle. Chat, Voice Mode, Settings, Memory Core and the unscoped Agent view were usable through the native accessibility tree. The collapsed sidebar still exposed Chat and Agent. |
| Appearance | The selector listed Singularity, Infinity, Wave and Void. Wave saved with animation disabled. Reopening after `Cmd+Q` preserved Wave and motion off, with the save button disabled for the restored values. |
| Memory | A model-free, unscoped Chat saved the fictional Violet Compass identity. Chat showed **Memory updated**. Memory Core showed one user-stated identity, its explicit creation receipt and source conversation/message. The restored Chat and record count survived relaunch. |
| Voice gates | A fresh profile showed Voice Engine disabled. After explicit opt-in in the disposable profile, Voice Settings reported the missing multilingual Whisper Base and unrequested macOS consent. Voice Mode blocked **Start recording** and named the missing model. The opt-in survived relaunch. |
| Resource failure | A Samantha preview request was denied by memory admission. The tested build displayed `macOS reports elevated memory pressure. Goal paused before inference.` The message correctly identified the resource constraint, while its Goal wording was misleading on the voice screen. The final signed build uses a Voice-specific error and retains the same admission rule. Playback and interruption evidence for this attempt are unavailable. |
| Remaining physical checks | First-time consent, microphone level during real capture, transcript editing, draft insertion, push-to-talk cancellation and helper shutdown during active capture require the operator and normal resource admission. The existing Whisper artifact was copied into the isolated profile after the smoke test, with size and SHA-256 verified again. Start recording became available with permission still undetermined. |

## Prior evidence

0.8.0 exercised signed English and Spanish voice previews, interruption and isolated restart. 0.8.1 exercised synthetic Whisper audio through local Chat to local speech output and independently confirmed a memory receipt across two native restarts. Physical microphone input, consent, native dictation editing and focus-change behavior require live evidence. [Voice Validation 001](VOICE_VALIDATION_001.md) · [Memory Validation 002](MEMORY_VALIDATION_002.md)

## Renderer resource sample

Node 26.13.0 on the development Apple Silicon Mac computed 60 warmup frames, then five batches of 120 frames for each mode. The sample used a fixed intensity of 0.4 and frame times stepped at 20 Hz. Median process CPU time per frame was 0.063 ms for Singularity, 0.050 ms for Infinity, 0.040 ms for Wave and 0.058 ms for Void. The sample covers ASCII text generation. Native DOM updates, WebKit compositing and GPU use require separate measurements.
