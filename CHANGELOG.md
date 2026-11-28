# Changelog

This history records engineering milestones. Versions without a verified publication date have no date here. Entries are organized using the categories from [Keep a Changelog](https://keepachangelog.com/en/2.0.0/).

## [Unreleased]

## [1.0.0] · Stable source build

### Added

- Render bounded visual explanations in Chat with Motion, Konva and Proton. Include a sample that runs without a model and source exports for Motion Canvas and Manim.
- Add an optional Telegram companion with native Keychain pairing, private status replies and local opt-in for cancellation of a Chat response.
- Export the current visual step as a standalone PNG through the native save dialog. Existing files are preserved.
- Verify a reviewed macOS delivery image by final digest, Developer ID team, stapled ticket, Gatekeeper assessment and read-only payload inspection.
- Optionally verify that an installed macOS bundle matches the reviewed delivery image and passes the host's Gatekeeper execute assessment.

### Fixed

- Include valid loaded LM Studio chat aliases in model discovery. Refresh the provider’s reported context in Models when switching back to the app and display a lower effective limit when reported.
- Check application versions across package and lockfile metadata before staging. Require the disk image to contain exactly the verified app directory and its Applications link.
- Pass the Developer ID team requirement to `codesign` as inline source so it is evaluated against the signature.
- Reject an app or helper built for a newer macOS version than the bundle declares.
- Explain when a reply reaches its output limit after the local provider reported reasoning and before any visible text arrived.
- Consume Telegram cancellation opt-in on start and keep polling after a transient reply failure without sending the reply or running the command again.
- Reconnect Telegram after temporary startup and polling failures with a bounded backoff at the same update offset.
- Explain the current provider requirements in Setup on macOS 13 and pin the desktop frontend's Safari 16 build target.
- Reject backup restores when the candidate has SQLite sidecars, including dangling links, or shares a hard link.
- Return keyboard focus to the Tool Inspector selector after an exact call is denied, completed or expired, respecting focus moved elsewhere.
- Focus the Chat heading when leaving Setup and give the Chat region an accessible name.
- Seal the reviewed Git commit in macOS build metadata and check it through distribution staging, notarization and delivery.
- Upgrade bundled SQLite to 3.54.1 to address RUSTSEC-2026-0459 while keeping the existing database schema.
- Submit the verified private copy of a signed macOS image and preserve the reviewed input when creating the stapled delivery artifact.

## [0.9.5 Alpha] · Integration Foundation

### Changed

- Show the number of excluded local MCP definitions and distinguish tools from different integrations in the review selector.
- Mark unused approvals revoked when their connection changes. Close settled reviews and keep their status in tool activity.

### Fixed

- Atomically retire an expired approval and its pending journal entry when viewing its conversation activity. Dispatch still checks the current digest, expiry and permissions.

## [0.9.4 Alpha] · Product Reliability

### Changed

- Give first-run setup distinct recovery instructions for missing providers, stopped servers, empty catalogs and incomplete catalogs. Refresh discovery when the setup window regains focus and announce the current state to assistive technology.
- Clarify that Chat can fulfill creative and exact-text requests. Keep factual claims, operation results and app-issued memory receipts subject to the existing boundaries.
- Read the desktop version label from package metadata.
- Cover personal and project memory isolation after restart, workspace revocation and the external tool argument boundary with fictional facts.

## [0.9.3 Alpha] · Stability follow-up

### Added

- Document the proposed 1.0–2.0 product sequence, connector authorization, memory and agent boundaries, release strategy and evidence-based issue registry.

### Changed

- Reconcile the 0.9.3 working baseline and current release checklist with the native functional validation. Distinguish installed functionality, partial evidence, and proposed capabilities.
- Improve first-run model selection, clarify local server status, and simplify navigation in the 0.9.3 working build.

### Fixed

- Preserve separate unsent drafts across Chat conversations and recover rejected sends in the conversation that received the attempt. Verified in a disposable native app profile and in automated draft regressions.
- Refresh local provider availability when the window regains focus, including Models and System Health, and display the last checked time.
- Enforce explicitly declared exact file content on Agent creation proposals and verification. The native workflow passed separate file and command approvals, an offline byte-comparison test, and restart recovery.

### Removed

- Temporarily hide Voice Mode and Voice Settings in the desktop experience. Audio components, preferences, and tests remain available for future qualification.

## 0.9.3 Alpha · Final Validation & Release Preparation

- Validate exact Agent output with an isolated passing fixture and a missing-final-newline failure control.
- Settle expired tool approvals, preserve accurate shutdown checkpoints and refresh AutoCompact snapshots after task or evidence changes.
- Keep the Voice capture owner scoped to the initiating pointer. Improve preparation, transcription review and approval focus.
- Add a separate native release validation profile, operator checklist and local packaging and explicit notarization commands.

## 0.9.2 Alpha · Release Blocker Closure

- Preserve a Stop or Cancel delivered before the voice request is registered. Refresh microphone permission after the operation and offer Start recording alongside Hold to talk.
- Return focus to review and voice controls, and expose approval and provider status to assistive technology.
- Retire expired command approvals with a durable reason. A spent or cancelled input copy now requires a fresh review and approval.
- Build both native helpers with Hardened Runtime and prepare Developer ID signing before the virtualization helper is embedded. Distribution and physical acceptance remain open.

## 0.9.1 Alpha · Security, Compatibility & Final Validation

- Require verified local Ollama models before sending conversations or workspace context.
- Separate credential namespaces for normal, native validation and debug override profiles.
- Apply the existing workspace path policy to the project viewer and clear tool journal state when access is revoked.
- Reject linked SQLite database files and sidecars, bound backup contention and invalidate old health evidence during recovery. Restore automatic memory as opt-in.
- Allow cancellation during Chat preparation. Preserve the draft when stopped before a turn is committed. Allow bounded cleanup of active voice downloads on normal quit.
- Name native web dialogs, keep the mode selector focused and improve fine text and composer focus contrast. Align the package minimum with the macOS 13 helpers.

## 0.9.0 Alpha · Setup Wizard & User Experience

- Add resumable onboarding for local providers, installed models and optional memory and voice.
- Add persistent Simple and Advanced presentation modes with shared conversations, approvals and recovery.
- Separate provider installation, reachability, model inventory and model residency with bounded local probes and hardware guidance.
- Add System Health summaries and a user-reviewed optional offline voice artifact flow. Preserve SQLite schema 015.

## 0.8.3 Alpha · Native Validation & Stability

- Stop audio work during application shutdown and bind the native helper to its parent process. Limit ordinary Stop Recording to the listening phase.
- Require project Chat read permission for explicit memory operations and keep unqualified remember and forget requests in the active scope.
- Recheck consent and source eligibility before optional model suggestions. Allow explicit confirmation of an exact model suggestion to make it eligible for recall.
- Refresh Terminal output on lifecycle events and poll only while an active operation is visible. Rehydrate appearance after restore and settle Presence when persisting a planning failure also fails.
- Add a dedicated signed native validation profile and extend the setup implementation plan. Keep schema 015.

## 0.8.2 Alpha · Lexicon, Presence & Reliability

- Added Singularity, Infinity, Wave and Void with a bounded local ASCII renderer, configurable speed, reduced motion and automatic suspension while hidden.
- Added a title-bar Presence display tied to observed Chat, Voice and Agent lifecycle events and exact runtime approvals. Personality influences motion only.
- Retired deleted memory sources in schema 015 and tightened recognizable paraphrase and indirect disclosure checks. Retained Chat keeps its own lifecycle.
- Refresh voice inventory on window focus and cancel a held keyboard capture when focus is lost. Prepared a future settings and first-run design.

## 0.8.1 Alpha · Automatic Memory Engine

- Route supported bilingual personal memory requests to a local database transaction before generation. Explicit remember and forget work without an approved project or selected model.
- Add opt-in capture, private scoped retrieval, supersession, receipt inspection, and exact-source model suggestions for user review.
- Add migration 014 and separate native Memory Validation profile.
- Fix Whisper stdin output handling and verify bilingual offline fixtures and a local-model-to-synthesis chain. Native microphone validation remains open.

## 0.8.0 Alpha · Voice Engine

- Added opt-in Chat dictation and voice conversation, selectable local devices, explicit recording controls, and temporary transcript review. Live recognition awaits authorization for model weights.
- Added local macOS voice previews and optional playback of eligible completed Chat replies. Voice and rate can follow personality preferences.
- Separated native voice validation from production with a unique identifier, a verified database path and a startup guard. Preferences reuse SQLite schema 013.

## 0.7.0 Alpha · Personality Engine

- Added five communication presets, eight adjustable traits, custom profile editing and versioned JSON import and export.
- Added Personality Studio with static examples and explicitly started local streaming previews, plus Chat controls and per-scope selection.
- Added context accounting for style preferences and migrated managed SQLite to schema 013.
- Preserved structured planning, command approvals, independent verification and deterministic model routing.

## 0.6.2 Alpha · Adaptive Model Intelligence

- Qualify the five replacement v1.1 holdouts in the signed guest. Preserve the original benchmark, adjudication and all development fixture bytes.
- Repeat the matched Qwen3.5 9B comparison. Add an independent routing scorecard, context and capability admission profiles, local model metadata and the Intelligence Inspector.
- Bind one reviewed diagnostic statement to its path, location and hash. Retain exact approvals, scoped verification, one active inference slot and SQLite schema 012.
- Record first visible structured content and prioritize independent diagnostic references in Goal handoffs. Autonomous multi-agent writes remain disabled.

## 0.6.1 Alpha · Genesis Benchmark

- Freeze 30 reproducible tasks and reserve a five-task holdout. Compare literal model anchors against diagnostic-bound surgical edits using exact review and the existing offline guest.
- Add a desktop inspector, structured failure evidence and JSON/Markdown reporting backed by a dedicated SQLite checkpoint store. Application schema remains 012.
- Record context assembly time for read-only Goal handoffs. See [Genesis Benchmark](docs/GENESIS_BENCHMARK.md) for live evidence and known limitations.

## 0.6.0 Alpha · Advanced Intelligence

- Added the loaded local model registry, per-role assignment and explicit fallback, bounded inference scheduling and macOS pressure checks.
- Added four structured advisory roles, Goal Mode controls, independent completion gates, and persistent handoff receipts with schema 012 recovery.
- Verified a read-only four-role workflow with Qwen3.5 9B at 8,192 tokens. See Validation 001 for native and production verification status.

## 0.5.1 Alpha · Connected Intelligence

- Added repository- and transport-bound GitHub credentials in macOS Keychain, with read-only REST and official MCP presets.
- Added a bundled stdio fixture, bounded catalog ranking with clarification, exact scoped session read grants and a workspace Agent inspector.
- Added budgeted tool receipt references for resumed planning. SQLite remains at schema 011.
- Validated the real model/backend path, synthetic Keychain records and MCP transcripts. The milestone remains PARTIAL. Authenticated GitHub REST/MCP and final native interactive validation are deferred to Project Genesis — Final Validation in 0.9.1.

## 0.5.0 Alpha · Developer Tools & MCP

- Added a unified registry, scoped intent ranking, @mention autocomplete, exact approval review, Plugin Manager and Tool Inspector.
- Added bounded local Streamable HTTP tool discovery and invocation with a bundled reference fixture. Third-party stdio, remote OAuth and official account integrations remain unavailable.
- Added schema 011 for redacted selection and invocation evidence. Restart expires pending proposals and retains uncertain outcomes for review without replay.


## 0.4.5 Alpha · Adaptive Correction Engine

Focused validation adds offline declaration discovery, source-bound correction anchors, stage-aware output budgeting, provider finish/usage telemetry, and evidence-bound negative mutation reviews. Genesis 008 A and B both failed acceptance. The application and schema versions remain 0.4.5 and 010.

Persist per-stage retry charges across related planning runs, reserve capacity for failed verification, and check relative TypeScript module paths before proposing writes. The verification inspector links bounded compiler diagnostics to execution evidence. SQLite schema 010 is unchanged.

## 0.4.4 Alpha · Precision Editing Engine

- Add six versioned edit instructions, source-hash conflicts, native review and bounded schema repair.
- Inspect observed TypeScript declarations during planning. Preserve accepted edit evidence in schema 010.

## 0.4.3 Alpha · Verification Engine

- Require current static and runtime evidence before completing a typed coding task.
- Add the native Verification Inspector, optional mandatory independent review, and bounded verification corrections through the existing approval flow.
- Persist verification receipts through SQLite schema 010 and retain evidence references through AutoCompact.

## 0.4.2 Alpha · AutoCompact

- Automatic and manual context compaction for Chat and Agent using versioned, verifiable SQLite snapshots. Original history remains available.
- Effective input budgeting, context diagnostics, safe-boundary checks, and agent requirement and execution evidence snapshots.
- Bounded correction for recognized planning descriptions that conflict with an exact Node runtime requirement.
- SQLite schema remains 009.

## 0.4.1 Alpha · Planning Reliability

- Preserve explicit offline command and exact-file requirements independently of the model response.
- Narrow typed planning contracts and retain validated outlines for targeted correction and recovery.
- Distinguish relative source imports from workspace targets during preflight.
- Request structured schemas through supported local providers and retain a bounded JSON fallback.


## 0.4.0 Alpha · Continuity Engine

- Added persistent Agent planning attempts, separate context diagnostics, and recovery of eligible failed or interrupted plans.
- Prioritized relevant source excerpts and reserved capacity for optional tool results and generation.
- Corrected the sensitive-path false positive for legitimate source such as `tests/token-label.test.mts`.
- Added schema 009 and retained Genesis Experiment 001 as historical evidence.


## 0.3.2 Alpha · Sandbox Engine

- Added local, read-only command input manifests with exact proposal and file hashes, explicit selection and size limits.
- Recheck transitive task evidence before applying dependent changes or verifying a parent.
- Added Sandbox Manager, persisted resource settings and one permission-bound, disposable in-memory workspace copy.
- Execution Preflight added a standalone host and boot diagnostic. The subsequent Runtime Integration milestone connected signed Apple Virtualization, offline Python, individual approvals, live output, and recovery evidence through schema 007.
- Runtime Expansion added offline Node and TypeScript profiles, Python syntax checks, verified minimum test counts and approved report publication. Migration 008 preserves existing history. Direct guest-file export and the offline Rust toolchain remained outside verified coverage.

## 0.3.1 Alpha · Execution Engine

- Added exact approvals for selected file sets, staged publication, journaled per-file progress and partial-group recovery.
- Added persistent task hierarchies, dependency gates, evidence links and bounded replanning with repeated-proposal detection.
- Improved Chat streaming diagnostics, including hidden reasoning, output limits and tool-only completions. LM Studio Chat can disable reasoning when supported by model metadata.
- Added command input validation, backend discovery in Diagnostics and persistent blocked command previews. Command execution remains unavailable.
- Added staged-content Git comparisons when the loose HEAD tree and index are readable.

## 0.3.0 Alpha · Agent Core

- Added workspace-aware Agent Plan and Act with bounded structured proposals, workspace write policy and per-proposal approval.
- Added regular-file creation, targeted edits, exact single-file unified patches, directory creation, before/after previews, content verification and reverse edit proposals.
- Added schema 005 for runs, proposals and approvals, with journal and checkpoint integration and explicit restart review.
- Added a scoped read tool registry, opt-in native read calls and bounded, process-free Git inspection.
- Command proposals show their exact arguments. Command execution is disabled pending a verified isolation backend.

## 0.2.1 Alpha · Memory Integrity

- Added model-bound local tokenizers, conservative fallback, context preview and usage reconciliation.
- Added a Memory Integrity dashboard, redacted exports and a durable operation journal.
- Added backup manifests and checksums, automatic pre-migration backup and startup recovery for an unavailable primary.
- Added schema 004 with normalized memory digests, revision history, retired identifiers and relationship guards.
- Added migration, corruption, journal and 10,000-message stress tests.

## 0.2.0 Alpha · Persistent Intelligence

- Structured memory, scoped retrieval with optional local embeddings, duplicate and topic-conflict checks.
- A Context Inspector with versioned evidence excerpts, request-level memory IDs and mode-specific token data.
- Persistent Agent tasks, checkpoint comparison, task snapshot restore, and an interrupted-session dialog.
- Model-switch checkpoints, provider limit detection and local OpenAI-compatible endpoints.
- Scheduled backup retention, validated in-app database restore and project memory transfer.
- Schema migration 003 preserves conversations, notes, and legacy checkpoints.

## 0.1.0 Alpha

- Introduced Continuum’s native desktop shell and original infinity mark. Applied the supplied references to the wordmark, app icon, workspace rail, Agent layout, and live status metrics.
- Added local provider discovery, streaming chat, cancellation, regeneration, persistent conversation management and planning sessions.
- Added SQLite migrations, full-text memory search, optional pins, integrity verification and backup.
- Added scoped workspace browsing, revocable read access, audit history and generation checkpoints.
