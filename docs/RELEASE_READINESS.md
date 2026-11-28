# Continuum 1.0 release candidate checklist

**Target · Production 1.0.0. Current source · 0.9.5 Alpha.** Spoken accessibility and notarized distribution are still open. The reviewed source passed all 11 real guest scenarios. Its local arm64 DMG passed packaging checks and was rejected by Gatekeeper. This Mac currently lacks a valid Developer ID Application identity. Voice is disabled in the current Alpha. Authenticated GitHub REST/MCP is optional. [Full local regression](PRODUCTION_PREFLIGHT.md#095-full-local-regression)

| Priority | Current evidence and remaining acceptance |
| --- | --- |
| Critical · Setup and Chat | A fresh disposable native profile recovered from a stopped provider and an empty catalog, completed without a model, then selected an installed model and received a real reply. Repeat with the signed candidate on a host without a configured provider. Current LM Studio and Ollama require macOS 14+. Verify setup without a model on the declared app floor and qualify AI replies separately with a provider that supports the tested OS. [Provider requirements](INSTALLATION.md) |
| Critical · Memory and privacy | Explicit memory, provenance, cross-chat retrieval, supersession, deletion without resurrection, SQLite integrity and backup verification passed in disposable profiles. Restarted Chat prompt scope and the tested external-disclosure boundary have additional regression coverage. |
| Critical · Agent and tools | The exact file comparison, isolated unittest and restart receipt passed through the native app. The local MCP fixture verified catalog filtering, approval revocation, an exact approved call and restart receipts. Repeat the native checks on the release candidate. |
| Critical · Upgrade and distribution | The 0.9.5 native validation build upgraded a disposable schema 014 and restored its safety copy. Integrity, receipt retention and recovery without replay passed. Repeat with the final candidate and verify Developer ID, notarization, Gatekeeper and clean install at the declared macOS floor. [Native upgrade evidence](PRODUCTION_PREFLIGHT.md#native-upgrade-and-old-backup-restoration) |
| Important · Accessibility and resource reliability | Native keyboard and accessibility-tree checks cover exact tool reviews, Setup and return to Chat. Spoken VoiceOver in critical flows remains open. The 0.9.5 arm64 build has a three-launch reference for first native window, app-process idle usage and normal quit on an M5 Pro. Repeat with the notarized candidate and use the existing guest cancellation measurements as a separate workload. [Tool review](PRODUCTION_PREFLIGHT.md#keyboard-navigation-in-exact-tool-reviews) · [Setup and Chat](PRODUCTION_PREFLIGHT.md#keyboard-focus-between-setup-and-chat) · [Native performance](PERFORMANCE.md#095-native-startup-and-idle-baseline) |
| Optional · Voice, authenticated GitHub and experiments | Voice stays hidden pending separate full native qualification. GitHub needs independent authorized REST and MCP reads. Benchmark and advisory Goal Mode evidence stays scoped to its fixtures. |
| Optional · Telegram companion | Native pairing UI and offline authorization tests passed. Keep listening opt-in. Real Telegram delivery and cancellation from a second device still need the owner-approved test. [Telegram companion](TELEGRAM_COMPANION.md) |

[Integration Foundation validation](INTEGRATION_FOUNDATION_095.md) · [Product Reliability validation](PRODUCT_RELIABILITY_094.md) · [Issue registry](../KNOWN_ISSUES.md) · [Release strategy](../RELEASE_STRATEGY.md)

## Historical release gates

| Earlier gate | Evidence required at that stage |
| --- | --- |
| Core UX | Clean signed native profile, resumable setup, both modes, retained chat and memory, and recovery without replay. |
| Security and privacy | Synthetic boundary regressions, trusted provider metadata, explicit separate approvals, no external attack testing and documented residual risks. |
| Persistence | SQLite integrity, verified migration and backup/restore, recovery after interrupted activity and retention explanations. |
| Providers and guest execution | Observed local streaming and cancellation for supported providers. Bound commands, output and signatures. Record verified guest profiles and limitations separately. |
| Voice and spoken accessibility | Physical microphone grant, deny, recovery, bilingual editable dictation, voice-to-Chat, audible playback and cleanup. Run VoiceOver for onboarding, dialogs, focus order and errors. |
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

## 0.9.3 gate outcomes

| Gate | Outcome |
| --- | --- |
| Core UX and datastore | Passed for the observed Apple Silicon validation host and disposable profile. The 0.9.3 onboarding, mode, memory, dialog and data integrity checks passed. |
| Agent and security | Passed for exact bytes, distinct approvals, invalid and reused tokens, guest cleanup and reopening receipts. The past missing-newline fixture fails the corrected evaluator. |
| Voice and spoken accessibility | **USER ACTION REQUIRED.** Synthetic voice, keyboard and accessibility labels were verified. Physical Voice, direct audible playback and spoken VoiceOver remain unperformed. |
| Distribution | **USER ACTION REQUIRED.** Local staging and verification passed. Gatekeeper rejected ad hoc signing, and Developer ID and Apple notarization are unavailable on this Mac. Clean released installation and compatibility at the declared macOS floor are unverified. |
| GitHub REST/MCP | **BLOCKED · OPTIONAL.** Local fixtures and disconnected UI passed. Live read-only acceptance requires separately authorized credentials for a chosen disposable repo. |

[Validation evidence](FINAL_VALIDATION_093.md) · [Human validation checklist](../FINAL_USER_VALIDATION_CHECKLIST.md)
