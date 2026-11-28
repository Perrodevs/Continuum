# Roadmap

## Active priorities · 0.9.5 Alpha

The current work is stabilization and release preparation. The [master roadmap](MASTER_ROADMAP.md) holds the proposed 1.0–2.0 sequence. Track evidence and unresolved work through the [issue registry](KNOWN_ISSUES.md) and [release matrix](docs/RELEASE_READINESS.md).

| Order | Scope | Next acceptance |
| --- | --- | --- |
| 1 | Stability and existing functionality | Repeat the verified draft, provider focus and exact Agent flows on the eventual release candidate. Expand explicit verification to more ordinary task shapes when evidence identifies a gap. |
| 2 | Memory and privacy | Carry verified restart, prompt scoping and disclosure checks forward. Expand fictional cases across backup, compaction and tool-specific policies. |
| 3 | Tools and integrations | Carry the verified local MCP discovery, execution, revocation and receipts forward. Keep live GitHub optional pending its separately authorized scope. |
| 4 | Setup and accessibility | Validate the local build with a clean disposable profile on the owner's Mac and check spoken VoiceOver. Carry the automated provider-offline and no-model coverage forward. |
| 5 | Resource and regression evidence | Measure idle cost, startup, first reply, cancellation, memory pressure and VM cleanup. Verify schema upgrades and restore from backups in disposable profiles. |
| Deferred | Prebuilt downloads | Verify Developer ID, notarization, Gatekeeper and clean install on supported Apple Silicon targets if a prebuilt download is authorized. |

The current priority is a stable 1.0.0 that people can build from the GitHub source, with native validation on the owner's Mac. Keep the optional 0.9.6 model/runtime experiment outside the path unless it is needed to close a verified blocker. Voice stays disabled. Connector expansion, advanced orchestration, automation and ecosystem products remain future design work. [Pre-release sequence](MASTER_ROADMAP.md#proposed-pre-10-sequence) · [Release strategy](RELEASE_STRATEGY.md) · [Future capabilities](FUTURE_FEATURES.md)

## Historical milestones and plans

The sections below preserve milestones and their original gates. The active priorities above reflect the latest audit.

## 0.2.0 Alpha · Persistent Intelligence

Structured memory, local keyword and optional semantic retrieval, context budgeting and evidence-linked compaction, task snapshots, verified recovery, model metadata and validated SQLite restore.

## 0.2.1 Alpha · Memory Integrity

Tokenizer import and conservative prompt budgets, journal, checked backup manifests, recovery window independent of SQLite and tested 10,000-message sessions.

### Early plan · Agent Core foundation

- Complete interactive macOS verification and exercise restore and recovery with disposable workspace data.
- Expand provider-specific tokenizer and chat-template parity. Exercise failpoints at each physical recovery publication step.
- Strengthen repository identity and working-tree verification, including linked worktrees, before introducing any controlled write action.
- Add authenticated HTTPS endpoints with an OS credential vault and explicit remote prompt-sharing controls.

## Later work

- Reviewable file edits and a permission-aware, typed execution pipeline.
- Source indexing and scoped attachments.
- MCP transport, tool authorization and cancellation.
- Test Windows and Linux packaging, distribution signing and notarization.

## 0.3.0 Alpha · Agent Core

Workspace-bound planning, per-operation approvals, verified file publication, checkpoints and explicit interruption recovery. Remaining Agent Core work includes isolated commands, additional live model coverage, cross-file atomic writes and dependency-aware task verification.

## 0.3.1 Alpha · Execution Engine

Coordinated edits, task dependencies, bounded manual replanning, backend diagnostics and reliable Chat reporting are implemented. Command execution remains gated on a verified guest lifecycle and a native end-to-end run.

## Planned release sequence

| Version | Milestone |
| --- | --- |
| 0.3.2 | Sandbox Engine |
| 0.4.0 | Continuity Engine |
| 0.4.1 | Planning Reliability |
| 0.4.2 | AutoCompact · Persistent Context & Semantic Reliability |
| 0.4.3 | Verification Engine |
| 0.5.0 | Developer Tools & MCP |
| 0.5.1 | Connected Intelligence · PARTIAL |
| 0.6.0 | Advanced Intelligence |
| 0.6.1 | Genesis Benchmark |
| 0.6.2 | Adaptive Model Intelligence |
| 0.7.0 | Personality Engine |
| Later | Orbit Pets · deferred |
| 0.8.0 | Voice Engine |
| 0.8.1 | Automatic Memory Engine |
| 0.8.2 | Lexicon, Presence & Reliability |
| 0.8.3 | Native Validation & Stability |
| 0.9.0 | Setup Wizard & User Experience |
| 0.9.1 | Security, Compatibility & Final Validation |
| 1.0.0 | Stable Release |

[Continuum Presence](docs/CONTINUUM_PRESENCE.md) and [Continuum — Genesis](docs/GENESIS.md) are future milestones. Genesis depends on the sandbox acceptance tests.

The Sandbox Engine milestone remains partial. The standalone Alpine fixture verifies real guest results. A production runner must attach command approvals, terminal events and interrupted-operation recovery before Genesis.

## 0.3.2 Alpha · Runtime Integration

This historical milestone verified Python at coordinator level. Reviewed host-generated reports were implemented during Runtime Expansion. Direct guest-file export is deferred. [Runtime Integration](docs/RUNTIME_INTEGRATION.md)

## Runtime Expansion

Runtime Expansion extends 0.3.2. Genesis follows native workflow verification. Rust toolchain evaluation and broader toolchains remain planned. [Genesis readiness](docs/GENESIS_READINESS.md)

## Visual priorities after 0.3.2

Prioritize Continuum Presence, Lexicon and Continuum Voice as optional visual and audio experiences. Presence reacts to idle, processing, listening, speaking and coding. Lexicon includes animated ASCII, kinetic typography and rotating three-dimensional text spheres. Voice targets local recognition and synthesis where feasible and supplies events to Presence and Lexicon. Provide reduced-motion and low-resource modes. Orbit Pets is deferred and Memory Galaxy remains postponed. [Continuum Presence](docs/CONTINUUM_PRESENCE.md)

## Planned integrations and agent controls

- **0.5.0 · Developer Tools & MCP.** Continuum Integrations, Plugin Manager, MCP client and server management, manual `@mentions` with autocomplete, intent-based automatic tool selection, tool discovery with concise descriptions, and per-tool permissions and activity.
- **Later milestones.** Multi-Agent Engine, Goal Mode, Remote Status and completion notifications, Personality Studio, Continuum Voice, Lexicon and Presence.
- **Deferred.** Orbit Pets and Memory Galaxy.

## 0.4.4 · Precision Editing Engine

Hash-bound corrections and targeted declaration inspection. The next planned milestone is **0.5.0 Alpha · Developer Tools & MCP**.

## 0.9.1 · Security & Stability

Project Genesis — Final Validation will exercise mandatory release functions through the native application. It includes the deferred 0.5.1 authenticated GitHub REST and official MCP checks, recorded separately, and the interactive Agent workflow, session permissions and restart without replay. Use a disposable profile, fresh user authorization for the selected repository and minimal read permissions. Capture sanitized evidence and run regressions before 1.0. [Deferred acceptance checks](docs/TECHNICAL_DEBT.md#deferred-to-project-genesis--final-validation-091)

## 0.5.0 Alpha · Developer Tools & MCP

Implemented local Streamable HTTP discovery and individually reviewed calls, a reference fixture, Plugin Manager, @mentions, intent ranking and a persistent Tool Inspector. Third-party stdio and authenticated remote integrations require additional isolation and credential work. [Tool validation](docs/TOOL_INTELLIGENCE_VALIDATION.md)

## 0.5.1 · Connected Intelligence

Status **PARTIAL**. Keychain-backed GitHub presets, bundled stdio, scoped session permissions and catalog ranking are implemented. Authenticated GitHub and final native interactive validation are deferred to 0.9.1. [Validation 002](docs/TOOL_INTELLIGENCE_VALIDATION_002.md)

## 0.6.0 · Advanced Intelligence

Implemented a local-first slice with capability-restricted model routing, four sequential roles, bounded Goal Mode and persistent handoffs. Automatic model loading, broader routing, live integration and autonomous role-driven proposal creation remain follow-up work. [Implementation and architecture](docs/ADVANCED_INTELLIGENCE.md)

## 0.7.0 · Personality Engine

Five presets, custom profile editing, local previews, and global, project and conversation scopes are implemented. Agent and Goal preserve structured contracts and use preferences for selected presentation wording. [Personality Engine](docs/PERSONALITY_ENGINE.md)

Genesis 009 is complete and preserved. [Genesis 010 controlled model evaluation](docs/genesis/EXPERIMENT_010_PLAN.md) and the [Test Generation Engine](docs/TEST_GENERATION_ENGINE_PLAN.md) are planned. Voice Engine is 0.8.0 and Automatic Memory Engine is 0.8.1. Lexicon, Presence & Reliability is 0.8.2. 0.9.0 focuses on Setup Wizard and User Experience. Cross-platform release validation remains future work, Security & Final Validation including deferred authenticated GitHub and native integration stays 0.9.1, and Stable Release stays 1.0.0.

## 0.8.0 · Voice Engine

Voice Mode, local synthesis, capture controls and the recognition adapter are implemented. The pinned multilingual Whisper Base passed fixtures. Release validation is partial pending the native microphone-to-Chat run. Lexicon & Presence remains deferred. [Voice Engine](docs/VOICE_ENGINE.md) · [Validation](docs/VOICE_VALIDATION_001.md)

## 0.8.1 · Automatic Memory Engine

Prioritize auditable persistence, local privacy, scoped retrieval and recovery. Lexicon & Presence remains deferred. Preserve its documented design and the 0.9.1 Final Validation scope. [Automatic Memory](docs/AUTOMATIC_MEMORY_ENGINE.md) · [Validation](docs/MEMORY_VALIDATION_002.md)

## 0.8.2 · Lexicon, Presence & Reliability

Local ASCII visuals and authoritative activity display. Memory source retirement and external disclosure regression coverage. Design for Simple and Advanced settings plus a first-run wizard is prepared for a separate milestone. Orbit Pets and Genesis work remain separate. [Setup experience plan](docs/SETUP_EXPERIENCE_PLAN.md)


## 0.8.3 · Native Validation & Stability

Validate voice, memory and Presence in a signed disposable profile. The native evidence distinguishes synthetic audio, observed application behavior, and hands-on microphone checks. The setup plan specifies Simple and Advanced modes and first-run guidance for a later milestone. [Native validation](docs/NATIVE_VALIDATION_083.md) · [Setup plan](docs/SETUP_EXPERIENCE_PLAN.md)


Carry physical microphone consent, bilingual capture and editing, voice-to-Chat, playback and active-session teardown into 0.9.1 Project Genesis — Final Validation. Record pressure admission, actual audio, operator consent and storage isolation independently.


## 0.9.0 · Setup Wizard & User Experience

Resumable first-run setup, persistent Simple and Advanced modes, local provider and model inventory, hardware guidance, optional voice model management and System Health. 0.9.1 remains the security and final validation milestone. [Setup](docs/SETUP_EXPERIENCE_PLAN.md) · [Technical debt](docs/TECHNICAL_DEBT.md)


The 0.9.1 pass records the current verdict and remaining release gates separately. Preserve owner-supervised voice, spoken accessibility, authorized REST and MCP, and installation acceptance as outstanding when evidence is unavailable. [Release readiness](docs/RELEASE_READINESS.md)

## 0.9.2 · Release Blocker Closure

Validate native Agent approval, cancellation, isolated execution and restart. Address confirmed voice and accessibility defects and prepare Developer ID distribution. Keep 1.0 RC gated on operator-supervised voice and VoiceOver, authenticated integration acceptance, and notarized installation on supported hosts. [Release blocker validation](docs/RELEASE_BLOCKER_VALIDATION.md) · [macOS distribution](docs/MACOS_DISTRIBUTION.md)

## 0.9.3 · Final Validation & Release Preparation

Require the exact Agent output regression, signed disposable validation, local security suites and reproducible Apple Silicon packaging. The remaining 1.0 RC gates are physical voice, spoken accessibility and notarized clean installation. Authenticated GitHub acceptance is optional. [Final evidence](docs/FINAL_VALIDATION_093.md) · [Human checklist](FINAL_USER_VALIDATION_CHECKLIST.md)
