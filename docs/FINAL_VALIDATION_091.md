# Project Genesis · Final Validation 0.9.1 Alpha

**Status · PARTIAL. Verdict · NOT READY for 1.0 RC.** Baseline `fa58a7b`, Apple Silicon macOS 27.0, 24 GiB. The working branch is `feature/security-final-validation`. This is a stabilization pass using independent disposable controls.

## Independent reviews

| Review | Principal evidence |
| --- | --- |
| Security and privacy | Shared Keychain audience between profiles, workspace preview policy drift and incomplete revocation journal. No production credential lookup or third-party security testing. |
| Data integrity and recovery | Static database and journal links, unbounded SQLite backup contention, stale health reports after replacement and shutdown cleanup. Thirty directed 0.9.0 baseline tests passed before the final suite. |
| Providers and compatibility | Ollama's local server may dispatch cloud-backed models. Chat cancellation began late. Discovery could interpret an absent residency result as unloaded. |
| Native accessibility and release | Low contrast and private modal validation errors, focus lost on a mode change, audio/package minimum mismatch, and local-only signing. |

[Findings by severity and regressions](SECURITY_VALIDATION_091.md)

## Automated and real-engine verification

- Default regression suite passed 187 Rust and 27 frontend tests. Thirty Rust tests in the default runner are opt-in. Formatting and strict Clippy passed. The new no-follow rule initially rejected valid macOS temporary paths with an aliased parent. The fix canonicalizes only the parent and leaves the database filename and sidecars guarded. The final run had zero failing default tests.
- Ten opt-in VM scenarios passed serially. The signed Apple Virtualization path exercised Python, Node.js and TypeScript, exact approvals, protected source, no host inputs, cancellation, timeouts, parent crashes and verified cleanup. The calculator ran eight Python tests. The historical Genesis 004 regression preserved its distinction between passing TAP and failing strict TypeScript before the control correction. A deliberate ordering mutation still survives the narrow mutation fixture, and the suite records that result explicitly.
- LM Studio Qwen3.5 9B streamed and cancelled in a disposable live Chat harness. A separate real Agent run reached plan review once at 8,192 tokens. It did not apply the proposal. Ollama SmolLM2 135M, run with a temporary copy of installed weights and a network-restricted daemon, passed standard Chat and OpenAI-compatible streaming. The smoke test recorded switching between its two adapters and recovery. Cancellation after text and unavailable model recovery were exercised on each native adapter. Only the test models and daemon were stopped.
- AutoCompact preserved original history through three cycles. A 10,000-message fixture retained records across backup and reopening. SQLite remains at 015 and the disposable migration and restoration corpus passed. Unit and protocol fixtures also covered prompt injection boundaries, workspace authorization, output handling and stale or reused approvals. [Measurements](PERFORMANCE.md)

## Native and packaging observations

- The signed validation bundle opened in Simple mode. Keyboard interaction advanced Setup Wizard, quit persisted step 1 and relaunch resumed that step. Setup completed without optional downloads. Advanced Mode preserved the selected focus after changing the mode. A deliberately invalid conversation title produced a local dialog error. In the rebuilt signed bundle, opening Conversation settings focused Title and pressing Escape restored focus to Conversation settings. The labels, focus and contrast changes were checked independently of spoken VoiceOver.
- A fictional memory was saved and deleted through the app. Its original chat remained and the database recorded the retired source. Workspace reads started disabled. After an explicit read grant, the sample note opened and its ignored sibling was omitted. One initial folder-picker selection registered a different disposable path. It received no read access and was removed from the isolated database.
- Plugin Manager showed GitHub disconnected. Live authentication remained outside the authorized work. The native TTS preview emitted Speaking and Interrupted while microphone consent stayed undetermined. Separate signed helper tests generated 38,410 English and 54,202 Spanish PCM frames at 22.05 kHz. The offline synthetic dictation harness recorded one word error out of eight in English and two out of eleven in Spanish. Both cancellation checks passed.
- Both macOS packages are arm64 and passed strict local signature verification. The production Info.plist, executable and audio helper each declare a 13.0 minimum. Gatekeeper rejected the ad hoc production bundle and the validation launcher refused to open the production identifier. The normal profile's database and sidecar metadata matched its pre-run snapshot.

## Deferred gates

The native voice panel was prepared with the pinned local Whisper weights. The operator chose to defer physical input. Microphone permission, grant and denial, physical bilingual dictation, editing from live audio and audible playback acceptance remain unsatisfied. macOS VoiceOver spoken traversal also remains open. GitHub REST and MCP authentication require separate user authorization and remain disconnected. The local ad hoc signature is for engineering validation. Developer ID, notarization and clean Gatekeeper acceptance remain distribution requirements. [Apple notarization guide](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution)
