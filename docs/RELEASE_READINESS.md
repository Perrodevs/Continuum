# Continuum 1.0 release candidate checklist

**Verdict · NOT READY.** Local engineering validation is separate from distribution, operator-supervised voice, spoken accessibility and authenticated integration acceptance.

| Mandatory gate | Evidence required |
| --- | --- |
| Core UX | Clean signed native profile, resumable setup, both modes, retained chat and memory, and recovery without replay. |
| Security and privacy | Synthetic boundary regressions, trusted provider metadata, explicit separate approvals, no external attack testing and documented residual risks. |
| Persistence | SQLite integrity, verified migration and backup/restore, recovery after interrupted activity and retention explanations. |
| Providers and guest execution | Observed local streaming and cancellation for supported providers. Bound commands, output and signatures. Record verified guest profiles and limitations separately. |
| Voice and spoken accessibility | Physical microphone grant, deny, recovery, bilingual editable dictation, voice-to-Chat, audible playback and cleanup. Run VoiceOver for onboarding, dialogs, focus order and errors. |
| Authenticated integrations | Independently authorized disposable repository, REST and official MCP credentials with distinct audiences, scoped verified reads and revocation. |
| Distribution | Developer ID and notarization, stapling, Gatekeeper acceptance and clean install on supported macOS hardware. Verify supported system versions using representative hosts. |
| Regression and release evidence | Formatting, strict Clippy, Gitleaks, automated suites, signed Apple Silicon compilation, isolated native evidence and documented blockers. |

[Security findings](SECURITY_VALIDATION_091.md) · [Installation](INSTALLATION.md) · [Pending actions](../PENDING_USER_ACTIONS.md)

## 0.9.1 gate outcomes

| Gate | Outcome |
| --- | --- |
| Core native setup and memory | Passed for the disposable setup-resume, mode-switch, chat retention, memory removal and scoped workspace preview runs. |
| Security and data integrity | Focused boundary patches passed synthetic controls. Schema 015 and restore/recovery passed on disposable data. A custom compatible daemon and manually supplied tool text remain trust boundaries. |
| Provider and runtime engines | Both local providers and the compatible Ollama route streamed in controlled backend tests. All ten offline VM scenarios passed. A full native Agent approval-to-execution walkthrough remains open. |
| Voice and accessibility | Keyboard, focus, error and access-tree checks plus synthetic English/Spanish voice passed. Physical voice and spoken VoiceOver remain pending. |
| Authenticated GitHub | Unconfigured/disconnected was observed. Live authorized REST and MCP remain pending. |
| Distribution | arm64 local builds and strict ad hoc signature verification passed. Gatekeeper rejected public execution assessment, and Developer ID, notarization and clean-install support remain open. |

[Observed results](FINAL_VALIDATION_091.md)

## 0.9.2 gate outcomes

| Gate | Outcome |
| --- | --- |
| Native Agent approval | The disposable native run reviewed and individually approved a file, cancelled an unused command approval, executed one reviewed Python test in the offline VM, and recovered the receipts after restart. The independent comparison found the requested final newline missing. |
| Voice and accessibility | Early cancellation and permission UI fixes have synthetic coverage. Native review verified keyboard focus return and approval status. Physical bilingual dictation, audible playback and spoken VoiceOver remain separate acceptance gates. |
| Authenticated GitHub | BLOCKED. The operator has not authorized a token or repository for live REST or MCP acceptance. |
| Distribution | Both Apple Silicon bundles pass strict local signature verification. Gatekeeper rejects ad hoc production signing and reports the missing notarization ticket. Developer ID, Apple notarization and representative clean installation remain open. |

[Evidence and supervised protocols](RELEASE_BLOCKER_VALIDATION.md) · [Distribution](MACOS_DISTRIBUTION.md)
