# Project state · Continuum

**Current version · 1.0.0, stable Apple Silicon source build, schema 015.** Persistent Intelligence. Developer PoshoDEV.

## Current baseline and priorities

Integration Foundation extends the verified 0.9.4 source at `dbc9742`. The package, Rust and Tauri metadata agree on 0.9.5. Schema 015 carries forward without a migration. A disposable native profile discovered a local MCP tool, excluded an unsupported definition, revoked an old review, executed one separately approved call and recovered both receipts after restart. [Integration Foundation validation](docs/INTEGRATION_FOUNDATION_095.md) · [Product Reliability validation](docs/PRODUCT_RELIABILITY_094.md)

**1.0.0** builds from source and was verified on the owner's Mac using disposable profiles. Setup selected a local Qwen model, Chat produced a real reply, and Agent applied an exact approved edit and verified it in offline Alpine. The reply and execution receipt survived restart. A schema 014 backup was restored to schema 015 without replaying interrupted work. The owner reported VoiceOver works. Developer ID, notarization and macOS 13 installation testing remain deferred for prebuilt downloads. [Local acceptance](docs/RELEASE_READINESS.md)

Visual explanations are available in the 0.9.5 working build. The native app displayed a built-in example, streamed a schema-valid scene from a synthetic local provider, and restored the response after restart. Native PNG save and cancellation passed for the sample. Motion Canvas and Manim are source export targets. [Visual explanations](docs/VISUAL_EXPLANATIONS.md)

The local delivery verifier now checks the approved final digest, Developer ID team, stapled ticket, Gatekeeper and the mounted payload. The team requirement was compiled with the macOS tools and the unsigned local image was rejected at signature verification. Positive acceptance remains dependent on the signed, notarized artifact. [macOS distribution](docs/MACOS_DISTRIBUTION.md)

The verifier can compare an installed copy with its reviewed DMG before assessing the installed signature and Gatekeeper policy. A copied arm64 engineering bundle matched, and a one-byte change triggered a rejection at the exact file. [Installed bundle evidence](docs/PRODUCTION_PREFLIGHT.md#installed-bundle-comparison)

A native 0.9.5 rehearsal verified backup validation, confirmation, restoration, safety-copy contents and persistence after restart using fictional memories. The restored database and both copies passed schema 015 integrity and foreign-key checks in a disposable profile. [Production preflight](docs/PRODUCTION_PREFLIGHT.md#native-backup-and-restore-rehearsal)

The reviewed `d14aef5` source passed all 11 real offline guest tests after the SQLite update. Its arm64 local DMG passed payload, checksum, deployment-target and exact bundle-copy checks. Gatekeeper rejected the engineering image, and installation on macOS 13.0 remains open. [Full local regression](docs/PRODUCTION_PREFLIGHT.md#095-full-local-regression)

Chat now distinguishes reasoning exhaustion when provider evidence is available. A native loopback fixture recovered the failed and completed replies after restart without replay. Live Qwen completed five exact replies at both reviewed output limits through the LM Studio adapter. [Chat reliability follow-up](docs/PRODUCTION_PREFLIGHT.md#chat-reliability-follow-up)

Setup explains the current LM Studio and Ollama download requirements on Ventura while keeping existing provider discovery and the no-model flow. The desktop build pins Safari 16 for the declared native floor. A browser fixture verified the guidance and the optimized Apple Silicon build passed. Clean installation on macOS 13.0 remains open. [Compatibility evidence](docs/PRODUCTION_PREFLIGHT.md#provider-requirements-on-ventura)

A disposable native profile upgraded from schema 014 to 015, validated and restored the pre-migration backup, and recovered one interrupted generation without replay. Backup validation now rejects shared hard links and standalone copies with SQLite sidecars, including dangling links. [Native upgrade evidence](docs/PRODUCTION_PREFLIGHT.md#native-upgrade-and-old-backup-restoration)

The Tool Inspector returns focus after an exact review closes. The Apple Silicon validation build checked real read approvals and denials with the keyboard, plus pointer denial. A browser fixture checked expiration both inside and outside the review. [Keyboard evidence](docs/PRODUCTION_PREFLIGHT.md#keyboard-navigation-in-exact-tool-reviews)

Leaving Setup returns keyboard focus to the start of Chat. A native arm64 check verified both exit controls and confirmed that completing Setup without a model preserved the original unsent draft. [Setup and Chat evidence](docs/PRODUCTION_PREFLIGHT.md#keyboard-focus-between-setup-and-chat)

The release script embeds the reviewed Git SHA before app signing and compares the mounted app with that SHA. A local production-config build verified the commit match, wrong-commit rejection and signature failure after modifying the commit field in a disposable copy. [Candidate traceability evidence](docs/PRODUCTION_PREFLIGHT.md#source-commit-bound-to-the-macos-bundle)

Notarization operates on a private copy verified against the approved DMG digest. The command preserves the reviewed input and places the verified stapled copy and checksum in a new directory. The local CLI rejected a wrong digest and an unsigned image before service contact. [Notarization input and output evidence](docs/PRODUCTION_PREFLIGHT.md#notarization-input-and-output-isolation)

The bundled SQLite engine is now 3.54.1 with schema 015. The macOS arm64 dependency audit cleared the reported SQLite vulnerability, and the native validation build opened an existing disposable profile and restored its existing backup. [SQLite update evidence](docs/PRODUCTION_PREFLIGHT.md#bundled-sqlite-advisory)

The optimized 0.9.5 validation bundle showed its first native window after 629 ms with a fresh profile and after 263–278 ms across two relaunches on an M5 Pro. All three quit normally. The idle measurements cover only the app process and separate RSS from physical footprint. [Native performance](docs/PERFORMANCE.md#095-native-startup-and-idle-baseline)

The optional Telegram companion has a locally activated single-account interface for `/status` and opt-in `/stopchat`. Synthetic protocol and UI checks verified fresh opt-in after stopping, bounded reconnect at startup and during polling, and no replay after a lost reply. Live pairing and delivery remain pending. [Telegram companion](docs/TELEGRAM_COMPANION.md) · [Upstream research](docs/UPSTREAM_RESEARCH.md)

| State | Capabilities and evidence |
| --- | --- |
| Implemented | Native Setup Wizard, Simple and Advanced, local model selection, Chat and checkpoints. The native run completed clean setup, saved a fictional memory with source, retrieved it across chats, checked workspace permissions, and reopened stored history. |
| Verified in controlled native workflows | Conversation drafts remain separate for the open app session. Provider status refreshes on focus and shows the last probe time. One explicit exact-byte Agent task reached full verification with an offline unittest and recovered its receipt after restart. A superseded preference was deleted and an indirect reference after restart did not recapture it. |
| Partial | Agent reliability for open-ended objectives, additional provider combinations, wider memory disclosure checks and public distribution still need their own acceptance. |
| Integrations | Live loopback MCP discovery, exact approval, revocation and restart receipts passed against a disposable server. Bundled reference fixtures and credential-scoped GitHub read presets exist. Authenticated GitHub validation remains deferred. General remote MCP OAuth, third-party stdio and generalized REST connectors remain planned. |
| Disabled | Voice Mode is hidden in the current worktree by `voiceModeAvailable`. Audio code and settings remain available for future separate qualification. One physical mic capture was reported by the owner. Full bilingual, denial, playback and recovery scopes are open. |
| Experimental | Goal Mode has four supervised advisory stages and bounded local routing. Genesis observations are specific to their fixtures and models. Lexicon and Presence are optional local UI features. Direct MLX and llama.cpp adapters and authenticated remote inference remain planned. |

The earlier native First Look run passed 25 frontend tests, 183 filtered Rust tests and 11 real guest scenarios. The 0.9.3 stability pass passed 30 frontend and 185 filtered Rust tests, strict Clippy, formatting and the optimized Apple Silicon validation build. SQLite integrity and foreign keys passed in the disposable profile. Spoken accessibility and a signed, notarized clean installation remain open. [Stability verification](docs/STABILITY_VALIDATION_093.md)

[Native validation](docs/NATIVE_FUNCTIONAL_VALIDATION_093.md) · [Known issues](KNOWN_ISSUES.md) · [Release readiness](docs/RELEASE_READINESS.md) · [Master roadmap](MASTER_ROADMAP.md)

## Historical project state

## Previous milestone · 0.2.0

- Extended the existing Tauri/React desktop shell and preserved the visual identity, navigation and local app data path.
- Implemented schema 003, typed and related memory, verification metadata, scope filtering, FTS ranking, duplicate/conflict detection, opt-in local semantic retrieval and project JSON transfer.
- Implemented bounded context composition, configurable 70/85/95 thresholds, validated extractive compaction, stored memory inclusions and an inspector separating estimates from provider reports.
- Implemented persistent task checklists, tracked file and conventional Git fingerprints, verified checkpoint review, explicit task-only restoration, focused-session persistence and startup recovery.
- Added local OpenAI-compatible endpoints, model limit metadata and output reserve controls, and model-switch checkpoints.
- Added backup history, validation, automatic retention and safe online database restoration.

## Verification

The 0.1 baseline passed nine tests and the original live LM Studio/Ollama test before changes. For 0.2, the expanded test suite, Clippy, Vite and the macOS release build passed. The live run verified provider switching and recovery with an isolated workspace. The launched app migrated its local database from schema 2 to 3 after saving a pre-migration safety copy. Native smoke review covered Agent, Context Inspector, backup controls and Diagnostics. See docs/TESTING.md for exact scope and commands.

## Important decisions

- Keep original conversation text and prior responses. Validate compaction excerpts against originals and keep captured planning state.
- Keep automatic retrieval opt-in. Local embedding work is bounded, per-scope and falls back to FTS.
- Require verified baseline evidence before restoring task states or resuming a workspace conversation from recovery. Open unverified conversations separately for review.
- Stage restores, create a safety copy and clear restored read grants and relevant opt-ins.
- Keep provider traffic on loopback. No authenticated endpoint or external memory transfer is initiated by the application.

## Limitations recorded at 0.2.0

- Add tokenizer-aware accounting and a recovery flow for a database that cannot open. Current thresholds and per-category counts rely on heuristics.
- Expand Git and workspace verification beyond the configured files, standard Git metadata and available checkpoint evidence. Checkpoints cannot restore files or execute work.
- Add authenticated HTTPS provider configuration with OS credential storage. Act, MCP, tool execution and attachments remain pending.
- Expand interactive smoke coverage with disposable data, then verify non-macOS packages and distribution signing.

## Files changed for 0.2

- Rust additions: `backups.rs`, `compaction.rs`, `continuity.rs`, `integrity.rs`, `semantic.rs`, and `migrations/003_continuity.sql`.
- Rust changes: `chat.rs`, `checkpoints.rs`, `context.rs`, `db.rs`, `main.rs`, `memory.rs`, `provider.rs`, `workspace.rs`.
- Frontend: `ContinuityPanels.tsx`, `App.tsx`, `Panels.tsx`, `api.ts`, `style.css`.
- Build/version: `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/tauri.conf.json`.
- Documentation: README, AGENTS, PROJECT_STATE, ARCHITECTURE, ROADMAP, CHANGELOG and all eight guides under `docs/`.

## 0.2.1 baseline and development log

Baseline: 19/19 offline tests, schema 3 passed quick and full SQLite checks and foreign-key validation. A schema 3 safety copy passed validation before development. Git's local branch is unborn master, with no commits, tracked files, remotes, or tags. GitHub connector identified Perrodevs and returned 404 for Perrodevs/Continuum; no GitHub writes were requested or performed.

### 0.2.1 implementation checkpoint

Schema 004, local tokenizer binding, diagnostics, journal and offline restoration are implemented. Initial expanded run passed 28 Rust tests, frontend unit tests and baseline provider-independent regressions. The 10,000-message fixture verified retention after compaction and concurrent writes. Product build and hosted model tokenizer fixtures are in final verification.

## 0.2.1 Alpha final status

Codename: Memory Integrity. App and bundle version: 0.2.1. Optimized arm64 build and native launch verified. The active database is at schema 4 with successful physical, FK and FTS checks. The app remains open. Native recovery was verified using a separate, explicitly corrupt temporary profile. Both damaged files were preserved.

- **Verification:** 28 Rust tests, 2 frontend tests, and 1 separate live provider test passed. Rust fmt, strict Clippy, TypeScript/Vite, debug and optimized macOS bundles passed. See docs/TESTING.md and docs/STRESS_TESTING.md.
- **Migration:** 004 adds normalized digests, revision history, retired IDs, scope safeguards, and the operation journal. A separately validated schema 3 safety copy and manifest precede the migration.
- **Tokenizer limit:** manually bound configurations with offline cache. Ollama can reject vocabulary mismatches. The software estimates model chat formatting. Qwen3.5 and SmolLM2 were exercised with real local servers. Gemma and exact end-to-end template parity remain unverified.
- **GitHub:** [Perrodevs/Continuum](https://github.com/Perrodevs/Continuum) is private with `main` as the default branch. GitHub confirmed that the published tag `v0.2.1-alpha` resolves to the initial source commit `e757783a07ba83671ae0bcc8da62f725ddd789bc`. See [publication checks](docs/GITHUB_WORKFLOW.md).
- **Next:** ready to start a scoped Agent Core foundation. Before autonomous writes, implement capability checks, durable proposals and per-operation pre/postconditions, non-replay integration tests, and workspace boundary hardening.

### Files changed in 0.2.1

- Rust additions: `src-tauri/src/{health,journal,recovery,stress,tokenizer}.rs`; `src-tauri/migrations/004_memory_integrity.sql`.
- Rust changes: `src-tauri/src/{backups,chat,compaction,context,db,integrity,main,memory,provider,workspace}.rs`.
- Frontend additions: `src/IntegrityPanels.tsx`, `src/integrityView.ts`, `tests/integrity.test.mjs`.
- Frontend changes: `src/{App,ContinuityPanels,Panels,main}.tsx`, `src/api.ts`, `src/style.css`.
- Build and version: `.gitignore`, `package.json`, `package-lock.json`, `src-tauri/{Cargo.toml,Cargo.lock,tauri.conf.json}`.
- Documentation: README, AGENTS, PROJECT_STATE, ARCHITECTURE, ROADMAP, CHANGELOG and the 13 files in docs.

## 0.3.0 Agent Core development

Baseline on private origin/main matched a9f2292. 28 Rust tests, 2 frontend tests and the opt-in live integration passed before changes. Schema 4 passed SQLite and foreign key checks; a safety copy was independently validated. The feature/agent-core branch is local. Work begins with read-only analysis and individually approved, hash-bound operations.

### Agent Core implementation checkpoint

Schema 005, scoped Agent Plan and Act, strict structured plans, exact single-file unified patches, native read-only tool streaming, permission revocation, exact-operation approvals, hash-verified writes and recoverable checkpoints are implemented. Agent UI is integrated into the existing desktop shell and Chat retains its existing flow.

### 0.3.0 Alpha verification

- The optimized 0.3.0 arm64 application bundle built successfully and runs as a native macOS process. It was signed ad hoc locally and passed strict signature verification. The interactive check is deferred at the user’s request after the Mac lock prevented visual inspection.
- The first native launch migrated the local primary from schema 4 to schema 5. SQLite quick, integrity and foreign-key checks passed. The independently validated pre-migration safety copy is retained at schema 4.
- All 36 offline Rust tests and 2 frontend tests passed. Rust formatting, strict Clippy and the production TypeScript/Vite build passed.
- LM Studio Qwen3.5 9B verified the calculator workflow with and without native read calls, including the exact approval, applied contents, stored evidence and no replay after reopening SQLite. An interruption fixture verifies observed file state and explicit review without replay. The calculator source was not executed.
- The live Chat regression passed once on this branch with LM Studio, Ollama and the compatible endpoint. Two subsequent runs failed at LM Studio when Qwen produced no visible text. Chat protocol behavior was preserved, and this model variability remains open.
- Agent source commit: `153036a35b53a0a5d441c493e99e5c6c3a16f362`. Work remains on local `feature/agent-core`. Authenticated GitHub reads confirmed private visibility and the original stable tag. See [GitHub workflow](docs/GITHUB_WORKFLOW.md).

### Known limitations and recovery

- Command proposals are visible. Terminal execution remains disabled until filesystem, network and credential isolation can be verified together.
- Native read tool calls were verified live with LM Studio. Agent Plan on Ollama and a generic compatible endpoint needs a dedicated live run. Generic endpoints expose structured planning without native capability discovery.
- Completion describes verified operations. Dependency-aware subtasks, priorities, autonomous follow-up, full Git index and packed-object support, and cross-file atomic changes remain pending.
- After an interruption, check the latest checkpoint and operation journal. Inspect the current file before confirming its observed result or replanning. For physical SQLite failure use the existing validated restore flow. Preserve the original database files and backup manifests during recovery.

### Next milestone

Build a verifiable command execution environment, then rerun the calculator from the native interface with sandboxed tests, cancellation and timeout coverage.

## 0.3.1 Alpha · Execution Engine development

The private Agent Core branch matches its two published commits. The historical main and stable tag were verified unchanged before creating local feature/execution-engine. The baseline passed 36 Rust and 2 frontend tests. A separate schema 5 online backup passed full integrity and foreign-key checks before development.

### 0.3.1 implementation checkpoint

Schema 006 adds grouped file changes, recoverable publication phases, dependency graphs with journal-linked evidence, bounded planning revisions and Chat diagnostics. The backend probe reports candidates but does not admit execution on this Mac. Native stdout, stderr, cancellation, timeouts and command recovery depend on a verified guest adapter.

The real Qwen calculator plan produced source and test files, an exact approved change set and a blocked unittest command. SQLite reopen preserved the applied set without replay. Qwen Chat returned visible text for five consecutive requests. The LM Studio, Ollama and compatible Chat fixture passed; the available Ollama model failed structured planning validation and generic compatible planning reached its deadline. Recovery and performance measurements are in docs/TESTING.md and docs/PERFORMANCE.md.

### Build, recovery and publication status

- 47 Rust fixtures and 2 frontend tests passed, along with Rust formatting, strict Clippy and the optimized arm64 build.
- Native launch succeeded with a local ad hoc signature. The app migrated the active database to schema 6, passed full integrity, FTS and foreign-key checks, and retained the pre-migration record counts. The separately created and automatic schema 5 backups passed read-only integrity checks.
- Native smoke review covered Diagnostics, sidebar and the empty Agent screen. The richer interactive workflow remains pending. Stale diagnostics cache entries are now rejected across schema versions.
- During interrupted change-set review, confirm files individually when the saved hash still matches. For a verified edit, review a new reversal proposal. Preserve evidence and manually inspect residues or new files. Filesystem-wide atomicity remains unavailable.
- The private Agent Core refs were verified after an up-to-date push. All 0.3.1 changes remain local on `feature/execution-engine`.

### Next milestone

Verify a disposable guest with network disabled, no host home or credential forwarding, resource limits and process cleanup. Add individually approved command execution and journal-backed evidence there, then complete the calculator workflow in the native UI.

Implementation commit: `e864ae2c64697bc0d6bec4efe478eaae5513eb11`. The final grouped calculator retest passed after one model response omitted unittest. The build is running locally; the command execution milestone remains blocked.

## 0.3.2 Alpha · Execution Preflight

Local development continues on `feature/execution-preflight`, based on the local 0.3.1 branch. The baseline passed 47 Rust and two frontend tests. Command input review, repeatable manifests and transitive task evidence checks are implemented. SQLite stays at schema 6.

Virtualization.framework reports host support. No guest has been started and command execution remains unavailable. The native interface and guest setup are tracked in [PENDING_USER_ACTIONS.md](PENDING_USER_ACTIONS.md). No system changes or runtime installations were performed.

### 0.3.2 verification and handoff

- 50 Rust tests and two frontend tests passed. Rust formatting, strict Clippy, the frontend build and the offline production arm64 bundle passed. The bundle metadata matches 0.3.2 and the local ad hoc signature verified.
- The multi-provider live Chat fixture passed. The compatible endpoint hit its output limit and retained its streamed text and diagnostic. The separate native-read calculator regression passed in 3.67 seconds without executing generated code.
- The active database still reports schema 6 and passed a read-only quick check. No migration was introduced. The 0.3.2 graphical launch was deferred.
- Source commit is `8e452bcae48f58a5fd0c3243422fbfb88660a316`. The branch remains local.

## 0.3.2 Alpha · Sandbox Engine milestone

The authorized `feature/execution-engine` push published the two 0.3.1 commits to the private repository. GitHub confirmed the remote tip and preserved the main and stable tag refs. The local `feature/sandbox-engine` branch incorporates the earlier 0.3.2 preflight commits.

Implemented a Sandbox Manager view, conservative persistent limits, an explicitly reviewed in-memory input copy, audited preparation/discard and automatic invalidation on permission or policy changes. SQLite remains at schema 6. Direct Apple Virtualization is the selected experimental backend. A compiled standalone Swift diagnostic checks the host and can attempt a bounded start and stop on approved ARM64 Linux boot artifacts. No guest artifacts were acquired for this milestone, so that branch of the diagnostic and runtime isolation remain unverified. The main app keeps execution disabled.

### Sandbox Engine verification and handoff

- Baseline before edits: 50 Rust and two frontend tests, including prior preflight changes. Final: 52 Rust and two frontend tests passed. Rust formatting, strict Clippy and optimized offline macOS arm64 packaging passed.
- Swift compiled with warnings as errors. Verified host availability, a zero-device configuration for the specified interfaces, and rejection of missing, linked and incorrect-hash artifacts. VM boot and runtime isolation remain unverified.
- Release bundle started as a native process. Direct visual inspection covered the 0.3.2 version, Sandbox Manager defaults and blocked state, backend disclosure, sidebar collapse/expand, the empty Agent workspace selector, and database Recovery tools. Interactive Plan/Act, populated workspaces, diffs, approvals, task graph, window resizing and guest interactions were not confirmed in the native UI.
- SQLite remains at schema 6. Read-only integrity and foreign-key checks passed. No migration or reset occurred.
- Live Chat, native-read calculator and grouped calculator planning passed. No test ran generated code. The snapshot lifecycle tests verify local revocation, invalidation, discard and no replay without a VM.
- Sandbox implementation commit is `eaf9d5bcf31919fed897fba410d84eca0196df0a`. `feature/sandbox-engine` remains local. Genesis stays gated on the real guest tests.

### Sandbox Engine guest validation continuation

The authorized offline Alpine 3.24.4 ARM64 guest booted using a raw Image extracted from the signed Alpine Virtual ISO. The locally signed Swift developer helper reported a successful stop. The offline guest ran Python 3.14.10 and six diagnostic tests, followed by one real Qwen-generated calculator unittest. The opt-in Rust fixture bound its two reviewed files to the command fingerprint, imported them into the guest and verified the developer operation and checkpoint survived reopen without replay.

In the developer helper, SIGINT stopped a running guest workload, a five-second deadline stopped another workload, the output ceiling was enforced, and a nonzero test returned actual exit 7 and separate output streams. No runtime process was left running after the tests. No production guest-command IPC was enabled. Journal-backed command approval, live native terminal streaming, artifact export review and an application crash while running a guest remain incomplete.

52 Rust and two frontend tests, strict Clippy, formatting, Swift diagnostic compilation, offline production build and native process launch passed. One real Qwen retry returned an invalid plan and was discarded before writes. The locked macOS session prevented further direct UI work. SQLite remains at schema 6, with integrity and foreign-key checks clean. Genesis remains blocked.

Implementation commit: `71edee1d9a6a16e7ae69ba134aeb90d2912dc0cc`. Temporary guest/build inputs were removed after verification. Verified offline inputs, the signed developer helper and the redacted fixture report were retained outside Git for reuse, totaling 149,698,769 bytes.

## 0.3.2 Alpha · Runtime Integration

Application-managed guest execution is implemented for one profile, `python3 -m unittest` from the root of an explicitly selected disposable workspace snapshot. Rust owns command admission, one-time approval, snapshot validation, runtime state and persistence. The embedded Swift helper launches Virtualization.framework using a locally signed executable with the virtualization entitlement. Guest isolation checks run before the unprivileged workload. The Tauri Terminal renders the real durable streams and exposes cancellation.

Verified against the live local providers and a disposable repository-free workspace. LM Studio Qwen3.5 9B generated two files and one test after two rejected plans. The app coordinator applied the reviewed files and the guest reported nine passing tests, including eight independent assertions. A repeat executed twelve passing tests after Qwen proposed four rather than one. Other attempts were rejected before guest execution. The three real-guest lifecycle fixtures verified live output, isolation checks, bounded output, stale/revoked/duplicate approvals, cancellation, timeout, command-linked task verification, and recovery after abrupt coordinator termination without replay. The three-provider live Chat fixture also passed.

The locally signed 0.3.2 production bundle launched and acquired the instance lock. The native interface still needs direct interaction because the graphical session was locked. The pre-migration schema 6 backup and a copy of the migrated schema 7 primary passed SQLite integrity, FTS and foreign-key checks. Counts across 11 audited tables matched. The active profile was empty in those tables. Populated synthetic fixtures cover persisted execution evidence and backup restoration independently.

56 standard Rust tests and 2 frontend tests passed. Formatting, strict Clippy and optimized arm64 builds passed. No push is authorized for the Runtime Integration changes. The repository was confirmed private and the synchronized baseline is `96b5a56e18f4a79517f4b8de9b780947281769af`.

Remaining work is direct native workflow review and controlled artifact export. Genesis remains blocked. Keep the version at 0.3.2 Alpha. [Runtime architecture](docs/RUNTIME_INTEGRATION.md) · [Verification](docs/SANDBOX_VERIFICATION.md) · [Pending user actions](PENDING_USER_ACTIONS.md)

## 0.3.2 Alpha · Runtime Expansion

Synchronized the authorized Runtime Integration baseline to the private `feature/sandbox-engine` branch. GitHub confirmed `b328924000c1e98265bda0634cbe368de0d010a9`. The main and stable tag references matched their pre-push values. Runtime Expansion remains local.

The runtime now supports three pinned profiles. Python 3.14.10-r2 preserves unittest and adds AST syntax validation. Node.js 24.22.3-r0 adds JavaScript syntax checking and TAP tests. TypeScript 5.9.3 adds an explicit strict no-emit check and tests for erasable typed syntax through Node. All three retain individual approvals, selected read-only inputs, offline networking, bounded output and unprivileged guest execution. Rust remains unavailable. Profile removal is represented by disabling and revoking approval. The downloaded assets stay installed.

The integrated guest passed five independent Python task-store tests, four Node tests, three TypeScript tests, and eight existing calculator acceptance tests. A separate plan from LM Studio Qwen3.5 9B yielded one generated calculator test alongside eight independent cases. The runner passed all nine. Regression tests covered unchanged approvals, stale and revoked scopes, incomplete counts, Node's synthetic empty-file pass, cancellation, timeout, output limits and recovery without replay across all three profiles. Reviewed Markdown reports were published with their approved hashes. JSON review rejected an existing destination without changing it. TXT is implemented in the same reviewed text pipeline. Direct guest file extraction remains disabled. User-selected execution evidence can be saved to scoped project memory.

The locally signed optimized Tauri bundle launched at 0.3.2 and migrated the active database from schema 7 to 8. A verified pre-migration backup, unchanged counts across twelve audited tables, integrity, foreign keys and FTS were confirmed on copies. The active profile was empty in those tables. Synthetic tests verified populated schema 7 execution history and backup restoration, plus new artifact and task evidence. Direct native UI acceptance is pending.

61 standard Rust tests, two frontend tests and eight opt-in real guest scenarios passed. The separate Qwen live scenario passed. Formatting, strict Clippy, production frontend and Tauri builds passed. Genesis remains blocked on direct native workflow review. The proposed first Genesis task is an independent test for a pure TypeScript utility. [Runtime Expansion](docs/RUNTIME_EXPANSION.md) · [Genesis readiness](docs/GENESIS_READINESS.md) · [Pending user actions](PENDING_USER_ACTIONS.md)

## 0.3.2 Alpha · Final Validation

Synchronized the authorized Runtime Expansion commits through 725ec593df3208f80d70324364a4766007f87cc8 on the private sandbox branch. Main and the stable tag were preserved. Validation changes stay local.

Reviewed the native app using a synthetic profile. Chat streamed, regenerated and cancelled using Qwen, stored a renamed conversation, and switched to Ollama. The Context Inspector showed the recorded budget. Agent registered a disposable workspace, saved Qwen's two-file calculator plan and command proposal, and switched to Act with write approval gated. Diagnostics exposed all three profiles and Recovery tools. MCP remains a placeholder. Native zoom and sidebar collapse were exercised. Screenshots remain local and ignored.

Addressed compositor overflow, misleading command and Agent-mode labels and Terminal loading and polling states. Frontend tests cover status, disabled controls and report visibility. Real-guest regressions cover the three report formats, conflicts, cancellation and recovery. Schema 8 and its backups were inspected through copies.

The native calculator flow is verified. The corrected test imported the implementation, and the normal approval interface applied both files. Terminal executed one offline Python command and confirmed two passing tests, exit 0 and verified cleanup. The user-authorized JSON, Markdown and TXT reports match their approved hashes. The task completed with journal evidence. Checkpoint 11, execution history and report metadata survived restart and native backup restoration. The restore revoked workspace access. Genesis has readiness evidence for the narrow supervised TypeScript task and has not started. [Native verification](docs/FINAL_VALIDATION.md) · [Pending user actions](PENDING_USER_ACTIONS.md) · [Genesis](docs/GENESIS_READINESS.md)

## 0.4.0 Alpha · Continuity Engine

Reproduced the Genesis 001 failures from historical evidence and source. Planning now budgets optional input separately, prioritizes scoped source excerpts, and stores diagnostic attempts including available provider usage. The workspace path gate accepts the original legitimate TypeScript filename and rejects credential-oriented paths. Failed and interrupted planning runs can be reviewed and explicitly retried without executing old operations.

Verified 67 Rust tests, seven frontend tests, eight real VM scenarios, and the Qwen regression at 8,192 tokens. The macOS production build passed. In the native validation bundle, a rejected credential-like path made zero generation requests. Reopening preserved that attempt. Recovery generated a reviewable file proposal with the original name, displayed the source references and real token metrics, and retained its checkpoint. The first native run exposed an omitted command. The planner now requires the exact supported Node TAP command when the objective explicitly requests it using recognized syntax. The proposal remained pending and there were no writes or commands. Migration 008 → 009 and backup restoration were exercised on disposable Genesis data.

The release remains partial while semantic completeness of plans is advisory. A model can propose a valid subset of the requested actions. Incremental source evidence stays bounded to regular UTF-8 files up to 96 KiB. Planning estimates and provider usage are kept separate. Per-model latency and Memory Core performance need comparable benchmarks. Genesis 002 requires a separate go-ahead. [Planning](docs/AGENT_PLANNING.md) · [Verification](docs/TESTING.md#continuity-engine-regressions) · [Genesis 001](docs/genesis/EXPERIMENT_001.md)

### Genesis 002 · benchmark complete, native experiment partial

Published only the previously validated Continuity Engine commit to its private branch. The context benchmark verified 8K, 16K, 32K and 65K. With the same reported first input of 1,451 tokens, 16K and 65K reached review and 8K and 32K failed schema validation in this sample. The planner's conservative estimate was 3,941 and stayed below its 8K input cap. No adaptive heuristic was added from a single short workload. The native 16K run retained its preflight and schema failures in the dedicated profile. macOS locked before the last model retry. Zero proposed changes were applied or executed. [Context benchmark](docs/CONTEXT_BENCHMARKS.md) · [Experiment 002](docs/genesis/EXPERIMENT_002.md)

Genesis 002 resumed at 16,384 tokens and is now closed as FAILED. The final response passed schema decoding but omitted the exact Node TAP command, so admission stopped before creating any proposals. A native checkpoint and the error survived restart. LM Studio was restored to its original configuration. No test file, approval or VM result was produced. [Final evidence](docs/genesis/EXPERIMENT_002.md)

## 0.4.1 Alpha · Planning Reliability

The requirement registry preserves supported exact offline commands and exact single-file targets. Model generation uses typed contracts and stores validated outlines for a bounded action-only correction or an explicit resume. Workspace module specifiers are recognized separately from write and execution targets. The unchanged offline approval pipeline still binds each execution to reviewed snapshot inputs.

Three Qwen3.5 9B planning trials at 8,192 tokens reached review and preserved the command. One required a model correction. A plan that mentions Deno despite a Node requirement illustrates why admission alone does not establish correctness. Genesis 003 independently verified a real model-authored test file, two passing tests in the offline TypeScript guest, two effective host-side mutations in a separate fixture, and restart without replay. No model-generated test was incorporated into the original repository. [Planning](docs/PLANNING_RELIABILITY.md) · [Benchmark](docs/AGENT_BENCHMARKS.md) · [Genesis 003](docs/genesis/EXPERIMENT_003.md)

Remaining limitations include explicit syntax for recognized requirements, semantic review of free-form plans, and recovery limited to verified outlines and source references. The current work is local. Keep the 8,192-token default and the existing approval controls.

## Current milestone · 0.4.2 Alpha · AutoCompact

The validated 0.4.1 commits were synchronized to the private planning-reliability branch. AutoCompact development is local on `feature/auto-compact`.

- Chat and Agent reuse checksummed versioned SQLite context snapshots. They preserve original records, use the effective input budget after reserving output, and expose automatic and manual compaction in Context Inspector.
- Agent snapshots retain requirements and provenance, planning stage, task and checkpoint references, command and execution evidence, and observed permissions. Current permission and approval checks still govern operations.
- The planner checks recognized competing runtime descriptions against exact Node verification requirements and can issue bounded correction feedback.
- SQLite remains at schema 009. The regression suite passed 75 standard Rust tests, 7 frontend tests and 8 real VM scenarios. The Qwen 8K fixture reached approval review after compacting synthetic history. Formatting, strict Clippy, and the macOS release build passed.
- See [AutoCompact](docs/AUTO_COMPACT.md), [context lifecycle](docs/CONTEXT_LIFECYCLE.md), and [measurements](docs/PERFORMANCE.md).
- Native Genesis 004 reached a verified offline execution after two rejected plans. Seven generated tests passed, an independent FTS mutation was detected, and task, checkpoint, snapshots, and the single execution record survived restart. The contribution has standalone TypeScript diagnostics and remains isolated. Long-session cycle counts use synthetic history. [Genesis 004](docs/genesis/EXPERIMENT_004.md)


## Current milestone · 0.4.3 Alpha · Verification Engine

- Branch `feature/verification-engine` extends the private, synchronized AutoCompact baseline `b7a0fae`.
- Agent completion now checks current input hashes, strict static evidence and runtime evidence for typed changes. Native Verification Inspector exposes command details, failures and independent review. Verification corrections preserve the objective and existing approval boundaries.
- Schema 010 adds evidence manifests and independent review receipts. Upgrade and restoration were checked against a disposable schema 009 backup.
- The unchanged Genesis 004 experiment remains PARTIAL. The new isolated regression reproduces passing runtime tests with TS2694 and TS2345, refuses full verification, and succeeds on a corrected equivalent. AutoCompact and restart preserve the distinction.
- See [Verification Engine](docs/VERIFICATION_ENGINE.md), [profiles](docs/VERIFICATION_PROFILES.md) and [measurements](docs/PERFORMANCE.md).
- Native Genesis 005 is FAILED. It exercised the exact file and command approval paths, caught real static and Node failures, and safely exhausted three corrections. Restart recovered the failure and command history without replay. [Genesis 005](docs/genesis/EXPERIMENT_005.md)

## 0.4.4 Alpha · Precision Editing Engine

Local branch feature/precision-editing. The private Verification Engine baseline was synchronized at 5b1b4cf. The release is PARTIAL. Versioned operations, declaration inspection, diff review and restoration use the existing approvals and SQLite schema 010. The final regression runs passed 84 Rust tests, seven frontend tests and nine separate offline VM scenarios. Strict Clippy and the native production build passed.

[Genesis 006](docs/genesis/EXPERIMENT_006.md) failed static and runtime verification. The persisted 4/4 limit prevented another model correction. The native app recovered both failures and the checkpoint after restarting. The generated file remains in the disposable clone. Next reliability work should validate destination-relative imports and reserve correction capacity for actual verification diagnostics. The roadmap retains 0.5.0 Developer Tools & MCP.

## 0.4.5 Alpha · Adaptive Correction Engine

Status PARTIAL. Retry accounting, source preflight, compiler diagnostic locations and correction history are implemented on feature/adaptive-correction. Schema 010 is unchanged. The verified 0.4.4 ancestry was synchronized to private feature/precision-editing at 33e766c. New work stays local. See docs/ADAPTIVE_CORRECTION.md, docs/DIAGNOSTIC_INTELLIGENCE.md and docs/genesis/EXPERIMENT_007.md.

Genesis 007 FAILED. Qwen generated five passing Node tests but missed the declaration reference; strict checking failed, and the tests missed a reversal of the active-state selection order. Three reserved diagnostic iterations were available and consumed; none produced an applicable correction. The same execution IDs survived the native restart. The delivered contract excludes nested creation on an existing reviewed file and distinguishes truncated provider output. These final fixes have regression coverage; live success on this task remains unverified.

Next work: use a separate controlled trial to verify short edits against compiler diagnostics and independently verify input-order assertions. Consider deterministic validation of explicitly required ambient declaration references when omitted. Keep future Developer Tools & MCP on the roadmap.

Delivery checks: 90 Rust tests and seven frontend tests passed. Nine opt-in real guest scenarios passed, including approval, cancellation, timeout and crash recovery. Formatting, strict Clippy, frontend and native release build passed. The additional opt-in cases were not counted as passing.

## 0.4.5 Alpha · Focused Intelligence Validation

Implementation PARTIAL, Genesis 008 FAILED (both tasks). Private feature/adaptive-correction synchronized at f32634725313adf08067f796d4c4fe473bdd8d69. New work remains on local feature/focused-intelligence-validation. Version and SQLite schema remain 0.4.5 Alpha / 010. The separate experimental clone preserves all evidence outside the product repository. See docs/genesis/EXPERIMENT_008.md for the nine native planning records and docs/CONTEXT_INTELLIGENCE.md for supported scope.

The native compiler reproduced TS2345. Corrections reached the model but failed unique-anchor validation. The second objective detected missing declarations and a human rejected a declaration-only file. Neither gained independent sign-off. Restart recovered both histories without replay. Additional regression covers hash-bound, single-line correction schemas, usage after a length signal, persisted negative mutation reviews and VM-only mutation replay. The final constrained-anchor schema was not tried against Qwen after the allotted corrections expired. Preserve this limitation for the next controlled model comparison. Proceed to Developer Tools & MCP with existing verification and approval gates.


## 0.5.0 Alpha · Developer Tools & MCP

The 0.4.5 baseline was confirmed on the private `feature/focused-intelligence-validation` branch at `677bafa`. Native tool development remains on `feature/developer-tools-mcp`.

Tool discovery, Plugin Manager, approval-backed Tool Inspector, direct loopback MCP, opt-in model-assisted workspace reads and persisted evidence are implemented. Schema 011 extends the existing journal. Third-party stdio, remote auth, resources, prompts, catalog notifications and a production account integration remain open. Genesis 001–008 are historical evidence and further experiments are paused.

See [validation evidence](docs/TOOL_INTELLIGENCE_VALIDATION.md), [MCP transport](docs/MCP_INTEGRATION.md) and [technical debt](docs/TECHNICAL_DEBT.md) for verification, limits and continuation scope.


The native validation profile used Qwen3.5 9B at 8,192 tokens to verify the natural-language reference recommendation and keyboard-selected explicit tool. The read and controlled mutation each used a separate approval and their history survived restart. The private branch is verified at the 0.4.5 reference, and the 0.5.0 commits remain local. Completion is partial within the transport, authentication and routing limitations documented above.


## 0.5.1 Alpha · Connected Intelligence

Status **PARTIAL**. The private 0.5.0 baseline is synchronized at `fa087ec181069927f732b504f4c478bd68038dea`. The implementation was developed on `feature/connected-intelligence`. SQLite remains at schema 011. Credentials and reusable permissions remain outside the tool journal. Exact local authorization uses Keychain for one GitHub repository and HTTPS transport.

Validation 002 passed the real Qwen backend, controlled MCP, credential round-trip and permission regressions. Native application access and real GitHub authorization remain pending. Generic OAuth, unrestricted third-party process isolation and model-assisted external ambiguity resolution remain development work. Genesis is paused and the recorded experimental surgical correction status is unchanged. [Validation](docs/TOOL_INTELLIGENCE_VALIDATION_002.md)


### Final integration validation checkpoint

On 2026-11-27 the signed version 0.5.1 bundle and the disposable validation bundle passed strict signature verification. The targeted SQLite schema 011 restoration check passed. The native access request was rejected and a manual authorization handoff was issued before any credential was handled. The supported validation was **BLOCKED** at that checkpoint. The broader milestone remains **PARTIAL**. [Handoff](PENDING_USER_ACTIONS.md) · [Validation 002](docs/TOOL_INTELLIGENCE_VALIDATION_002.md)

### Connected Intelligence deferral and 0.6.0 preparation

The owner deferred authenticated GitHub REST/MCP and native interactive validation to Project Genesis — Final Validation in 0.9.1. Connected Intelligence remains **PARTIAL**. The 0.5.1 implementation baseline is synchronized at `694984f0845fd2c00499dc5f9dbd26335ddeeb1f`. Local preparation for Advanced Intelligence starts from that commit. [Architecture proposal](docs/ADVANCED_INTELLIGENCE.md) · [Deferred acceptance checks](docs/TECHNICAL_DEBT.md#deferred-to-project-genesis--final-validation-091)


## 0.6.0 Alpha · Advanced Intelligence

Development on local `feature/advanced-intelligence` incorporates `c97616b` from planning and the synchronized 0.5.1 baseline. Goal Mode adds schema 012, four sequential advisory roles with validated handoffs, scope hashes, bounded scheduling, checkpoints and interrupted-work recovery. The registry reuses loaded local models. Goal completion requires independent review and the existing Verification Engine when an Agent run is attached or required.

The live Qwen 8,192-token fixture reached all four roles and recovered the completed goal without replay. GitHub REST/MCP authentication and final native integration validation remain deferred to 0.9.1. Genesis 009 remains paused. [Architecture](docs/ADVANCED_INTELLIGENCE.md) · [Validation 001](docs/ADVANCED_INTELLIGENCE_VALIDATION_001.md)


Status **PARTIAL**. Production macOS build and strict local signature verification passed. Native access was declined for the disposable validation window. Full tests passed (128 Rust, 11 frontend, 10 real VM scenarios). An elevated-pressure admission after the VM suite stopped before sending an inference request. Automatic proposal dispatch, general task dependency graphs and live Ollama orchestration remain open. The planning path for 0.7.0 can use the separated role instructions. [Validation](docs/ADVANCED_INTELLIGENCE_VALIDATION_001.md)

## 0.6.1 Alpha · Genesis Benchmark

Advanced Intelligence was reviewed and synchronized to the private remote at `14cbba13e20c3927dde2fc0ea561986e874e2079`. Development continues on local `feature/genesis-benchmark`. The fixed v1 suite, supervisor worker, SQLite checkpoint store, desktop inspector and reports are implemented. App SQLite stays 012. Live model measurements and independent guest verdicts are recorded in [the A/B comparison](docs/SURGICAL_EDIT_COMPARISON.md). The 0.9.1 deferrals and the Genesis 009 reservation are preserved.

### Results and handoff

**Status PARTIAL.** The worker exercised all 30 tasks. Development concluded with 39 cells, including the 14 matched pairs. The hash-bound arm verified 9/14, the literal-anchor arm 3/14, and the 11 other development tasks verified 8/11 under the standard strategy. The five held-out tasks scored 0/5 end-to-end and two were invalid for model attribution because of frozen evaluator defects. Preserve the raw receipts and separate adjudication.

- 133 Rust tests, 11 frontend tests, 10 legacy real-guest scenarios, Rust formatting, strict Clippy and the signed native arm64 production build passed. The Qwen four-role read-only regression also passed.
- Benchmark SQLite passed integrity and foreign-key checks. Two reopen runs retained 99 exact execution IDs and dispatched no commands. App SQLite remains at schema 012.
- Computer Use denied native access to the disposable app. The signed bundle exists and interactive inspection of the Benchmark panel remains pending.
- Keep autonomous multi-agent modifications disabled. Before comparative model evaluation, qualify a fresh independent partition, re-run sealed baseline diagnostics, and preflight evaluator syntax. Preserve Genesis 009 for the authorized supervised comparison.

## 0.6.2 Alpha · Adaptive Model Intelligence

The reviewed 0.6.1 tip `985d7d9695254a31716541eb0c68d18b0d4b6b21` was synchronized to the private repository. This milestone is local on `feature/adaptive-model-intelligence`. All historical v1 records and 25 development SHA-256 digests survive. Five new reserved tasks passed deterministic qualification in the pinned guest. Both historical evaluator errors were reproduced.

The repeated 14-pair Qwen run verified 2/14 with literal anchors and 3/14 with hash binding. The earlier magnitude of benefit did not reproduce. Routing-v1 records 20/20 for rules and 4/20 for installed SmolLM2 with 20 valid structured replies. Continue supervised editing and independent verification. Additional model evaluation requires explicit permission, and autonomous multi-agent modification remains disabled. Application schema stays 012. [Experiment 009](docs/genesis/EXPERIMENT_009.md)

The new qualified holdout verified 2/5 on its first pass and after correction. Both workers reopened their terminal reports without replay, preserving 58 new guest execution IDs. Read-only Qwen roles retained all four receipts. The specialized comparison remains blocked pending download permission. Next planned feature work is 0.7.0 Personality Engine. The authenticated GitHub and deferred native integration checks remain scheduled for 0.9.1.

**0.6.2 status PARTIAL.** The engineering and signed build checks passed. Verified 137 Rust tests, 11 frontend tests and 10 regular guest scenarios, plus the separate live benchmark, qualification and routing checks. Strict Clippy and formatting passed. Native interaction remains deferred, the coding-model comparison awaits authorization, and current performance does not justify autonomous writes.

### Genesis 009 final evaluation checkpoint

The owner authorized the official Qwen2.5-Coder-7B-Instruct Q4_K_M download. Independently exercised all 16 sealed development evaluators in the signed offline guest. A supplemental test reproduced the S04 null-coverage gap and accepted both preserved passing candidates. The two previous infrastructure-rejected hash-bound observations were replaced separately. The third matched Qwen run verified 3/14 with literal anchors and 6/14 with hash binding. The clean totals across three repetitions were 8/42 and 18/42 and the effect varied by task. The Qwen side of the 16-task coding panel has all 48 clean observations. The Coder side remains pending verified installation. [Experiment and evidence](docs/genesis/EXPERIMENT_009.md)

The third run reopened with the identical 28 terminal outcomes and 32 guest execution receipts. Passed 138 offline Rust tests, 11 frontend tests, the two real guest audit/adjudication tests, formatting and strict Clippy. The existing signed 0.6.2 bundle passed signature verification. No production rebuild was needed for the test-only changes and no database migration was run. Deterministic routing stays the default and autonomous multi-agent writes stay disabled. No held-out evaluator, original result or GitHub ref was modified.

### Genesis 009 final evaluation complete

The official Qwen2.5-Coder 7B Q4_K_M model was verified by size and SHA-256 and loaded in LM Studio at 8,192 effective tokens. Three matched observations per task produced 48 clean coding observations per model. Qwen3.5 verified 14/48 on its first attempt and 21/48 finally. Coder verified 29/48 and 35/48 after independent S04 adjudication reversed two false positives in the frozen report. Both models failed all T01 repetitions. Coder reopens retained all three terminal reports and 108 distinct guest receipts without replay. Both benchmark models were unloaded. The raw results, audit, JSON/Markdown matrix and resource measurements remain local. App version and supported schema remain 0.6.2 and 012. Other previously documented 0.6.2 native deferrals are unchanged. [Final results](docs/genesis/EXPERIMENT_009.md)


## 0.7.0 Alpha · Personality Engine

The completed 0.6.2 baseline was synchronized to private origin at `9ae99e0e2a83860205d5e17e916ccbc8e0a529ba`. The local 0.7.0 branch adds five versioned personality presets, eight traits, revisioned custom profiles, scope inheritance, optional style billing in Chat, deterministic Agent/Goal presentation, Studio and cancellable preview on the shared inference slot. SQLite 013 was validated through disposable 012 upgrade, backup and restore. The compiler correction pipeline, deterministic routing and historical Genesis evidence were preserved. Autonomous multi-agent writes remain disabled.

The signed macOS arm64 build and native Studio workflow were exercised. The disposable validation profile verified JSON round-trip, live preview, stop, Chat and restart. An unintended automatic launch during the first quit check invoked the existing startup migration of the normal profile from 010 to 013. The existing data and automatic safety copy passed integrity and foreign-key checks. Both new tables stayed empty in that profile. Subsequent visual work used the separately identified validation bundle.

Regression verification passed 146 Rust tests, 12 frontend tests, 10 real VM scenarios, formatting, strict Clippy and the production build. Qwen3.5 at 8,192 completed 21/36 in the post-alias matrix. A focused repeat exercised all five failure reports and a custom Spanish numbered response. Model output remains fallible and some previews reached the output cap. Exact minimum window sizing and an exhaustive VoiceOver walkthrough remain open. [Validation and evidence](docs/PERSONALITY_VALIDATION_001.md)

Genesis 010 and the Test Generation Engine remain documented plans. Next product milestone is Voice Engine 0.8.0. Lexicon & Presence and 0.9.1 validation remain separate.

## 0.8.0 Alpha · Voice Engine

Voice Mode and Voice Settings use the existing Chat, resource and personality systems. A distinct signed validation bundle checks its own profile before instance locking or database open. Voice preferences use the existing SQLite schema 013. The 0.7.0 baseline is synchronized at `5574a47d9937ae30b5220b11f18399711029330e`. Voice Engine commits stay local. Historical Genesis evidence and the 0.9.1 validation deferrals remain in place.

Release status **PARTIAL**. Both signed builds compiled and the disposable app launched. Native previews completed in English and Spanish. Interruption and restart persistence passed. The signed helper separately produced real non-silent PCM in both languages. The suite passed 153 Rust tests, 14 frontend tests, 10 real VM scenarios and one independent native audio test. The disposable database passed integrity and foreign-key checks on schema 013. Recognition is implemented behind an artifact integrity gate. Real microphone access and bilingual dictation are pending because the pinned weights require user authorization. Continue in the dedicated voice validation bundle after approval. [Voice validation](docs/VOICE_VALIDATION_001.md) · [Pending actions](PENDING_USER_ACTIONS.md)

## 0.8.1 Alpha · Automatic Memory Engine

Voice branch synchronized privately at `67643d5a8baf28ced5022a0252d83d085d1b7e35`. The pinned multilingual model passed integrity verification and offline English and Spanish fixtures. A synthetic transcript went through real local Chat and then generated verified local speech PCM. The physical input and macOS permission checks remain pending.

Automatic Memory takes explicit bilingual remember and forget requests through a local transaction. Personal capture needs neither a project nor a selected model. Approved project Chat isolates its records. Opt-in capture includes a bounded exact-source suggestion path on the existing model. SQLite 014 adds receipts and a private recall setting. Backup, restoration and migration checks used disposable data. The real Qwen fixture produced 100 primary messages, 28 automatic compactions and 20/20 expected active facts. Native unscoped capture, source inspection, two process restarts and recall in a new conversation passed. Regression gates passed with 158 Rust tests, 14 frontend tests and ten real VM scenarios across the regression run and targeted rerun. The Apple Silicon production bundle built and passed local signature checks. Keep 0.8.1 commits local and defer Lexicon & Presence. [Memory Validation](docs/MEMORY_VALIDATION_002.md) · [Voice Validation](docs/VOICE_VALIDATION_001.md) · [Pending actions](PENDING_USER_ACTIONS.md)

## 0.8.2 Alpha · Lexicon, Presence & Reliability

The validated Automatic Memory branch synchronized privately at `3d4de9f8cd4e3bd93425345ea4bdad14a5c4fb51`. Development moved to `feature/lexicon-presence`. Independent subagent assignments covered the renderer, lifecycle store, memory security and native UX. Changes were integrated on the shared development branch with disjoint ownership. Heavy compilation and local inference stayed serialized.

Lexicon offers four local modes. Presence shows evidence from the existing Chat, Voice, Agent and approved offline Runtime paths. Display settings reuse the SQLite settings store. Memory migration 015 blocks re-creation from retired source messages and strengthens external disclosure checks without changing original conversations or tool approval boundaries. A dedicated signed Presence Validation application checks its identifier and data path before launch. The Setup Wizard and Simple/Advanced settings are design work for a separate milestone. [Presence](docs/PRESENCE_ENGINE.md) · [Memory audit](docs/MEMORY_RELIABILITY_003.md) · [Setup plan](docs/SETUP_EXPERIENCE_PLAN.md)

Verification passed with 166 Rust tests, 22 frontend tests, formatting, strict Clippy, Gitleaks and a signed macOS arm64 production build. The real calculator VM verified that an invalid approval emitted no operation signal and that preparation and completion signals matched committed records. The dedicated native app verified appearance persistence, a model-free memory receipt and isolated restart. Physical microphone access and playback in this build are pending. macOS resource admission declined preview under pressure and the Qwen3.5 repeat was deferred. The normal database was never opened during validation. [Native audit](docs/NATIVE_RELIABILITY_082.md) · [Pending actions](PENDING_USER_ACTIONS.md)


## 0.8.3 Alpha · Native Validation & Stability

Development started from `72a64fd` on `feature/native-stability`. Independent reviews covered Voice, automatic memory, and Presence and resource activity. The signed development bundle uses `dev.posho.continuum.nativevalidation`. Schema 015 is retained. The physical microphone exercise and the Qwen3.5 memory repeat require separate evidence. [Native validation](docs/NATIVE_VALIDATION_083.md) · [Pending actions](PENDING_USER_ACTIONS.md)


Status **PARTIAL**. The native app launched and restored a fictional source-linked memory and Clean shutdown checkpoint after restarting. The operator reached the capture resource guard. Hands-on microphone and playback checks move to final validation at the operator’s request. Two independent synthetic audio tests passed. The Qwen3.5 9B memory repeat requires normal memory pressure. The full pass returned 171 Rust and 22 frontend tests, formatting, strict Clippy, Gitleaks, two locally signed arm64 bundles and schema 015 integrity with verified migration and restoration fixtures. Core commit `2d32ede`; 0.8.3 remains local. [Evidence](docs/NATIVE_VALIDATION_083.md)


## 0.9.0 Alpha · Setup Wizard & User Experience

`feature/setup-wizard` is based on validated 0.8.3 commit `a83f5ad`. Setup and presentation preferences use a versioned record in the existing SQLite settings table. New profiles start in Simple. Existing profiles with saved model, conversation, workspace or memory activity keep Advanced. System Health and the setup wizard use read-only local discovery, and the optional voice download requires artifact review. [Setup](docs/SETUP_EXPERIENCE_PLAN.md) · [System Health](docs/SYSTEM_HEALTH.md)

Status **PARTIAL**. Native Setup resumed Optional features after restart, completed without optional installs, saved an LM Studio choice, and preserved a fictional chat and memory in both experience modes. The default automated pass was 180 Rust and 27 frontend tests. A separate VM regression returned eight successful guest tests and verified cleanup. SQLite 015 passed native integrity and foreign-key checks. The two Apple Silicon bundles build and sign locally. Whisper consent review, real local artifact verification and removal passed in the native disposable profile. Isolated cancellation and failure paths passed with fixtures. Its real payload transfer and generalized in-app LLM installation remain outside verified coverage. [Validation](docs/SETUP_VALIDATION_090.md)


Implementation commit `c1c8001`. GitHub visibility was confirmed private. Branch `feature/setup-wizard` is local. The GitHub refs for `main` and `v0.2.1-alpha` matched the baseline. Voice and Automatic Memory remain synchronized, while Lexicon, Native Stability and Setup were observed as local-only in this pass.


## 0.9.1 Alpha · Security, Compatibility & Final Validation

`feature/security-final-validation` extends verified baseline `fa58a7b`. Review work covers security and privacy, SQLite recovery, local provider compatibility and native accessibility and distribution. The designated profile is `dev.posho.continuum.finalvalidation`. There is no schema migration. The normal profile, published refs and Genesis evidence are preserved. [Security assessment](docs/SECURITY_VALIDATION_091.md) · [Release readiness](docs/RELEASE_READINESS.md)

**Status PARTIAL. NOT READY for 1.0 RC.** Implementation commit `961c240` hardens local inference, credential scope, workspace reads and SQLite recovery. The local milestone passed 187 default Rust tests, 27 frontend tests, 10 separate real VM scenarios, formatting, strict Clippy, Gitleaks and production and validation builds with strict local signature checks. Live LM Studio and Ollama tests passed within their documented scope. Native validation on the dedicated profile covered setup restart, mode switching, fictional memory deletion, approved workspace reads, dialogue errors and keyboard focus, and speech preview state and interruption. The operator deferred physical microphone validation. Spoken VoiceOver, authenticated GitHub REST/MCP, the complete native Agent approval workflow, distribution signing and notarization, and compatibility on additional macOS versions remain open. The branch and commits stay local. [Final validation](docs/FINAL_VALIDATION_091.md) · [Pending actions](PENDING_USER_ACTIONS.md)

## 0.9.2 Alpha · Release Blocker Closure

**Status PARTIAL. NOT READY for 1.0 RC.** Branch `feature/release-blocker-closure` extends `7b177aa`. Implementation `003729e` improves early Voice cancellation, permission refresh and focus handling. Expired execution approvals now retire with a reason and require a newly reviewed copy. The native disposable Agent run completed an exact file approval and apply, cancelled a separate command grant, then recorded one passing offline test on new approval and recovered both receipts after restart. Independent review identified the omitted final newline. Regression verification passed 190 Rust tests, 27 frontend tests, ten real VM scenarios, formatting, strict Clippy, Gitleaks and strict local arm64 signatures. SQLite 015 passed disposable upgrades from every supported legacy schema and the native integrity check. The gate is still open for physical input and playback, spoken VoiceOver, authenticated REST and MCP, Developer ID and notarized clean installation. No release, tag or push. [Release evidence](docs/RELEASE_BLOCKER_VALIDATION.md) · [Distribution protocol](docs/MACOS_DISTRIBUTION.md)

## 0.9.3 Alpha · Final Validation & Release Preparation

Status **PARTIAL. NOT READY for 1.0 RC.** Local `feature/final-validation-release-prep` starts at `7194519`. The new signed disposable profile is `dev.posho.continuum.releasevalidation`. The previous Agent receipt and exact bytes were independently rechecked in their original profile and workspace. The improved isolated evaluator rejected the missing LF and passed the exact fixture. Current regression verification passed 192 Rust, 27 frontend, 11 real guest scenarios across two runs and five local-provider and audio checks. SQLite remains schema 015. A repeatable local arm64 staging image is ready for internal engineering checks. Physical voice, spoken VoiceOver and notarized distribution remain acceptance gates. Live GitHub is optional and blocked pending separate authorization. [Final validation](docs/FINAL_VALIDATION_093.md) · [Operator checklist](FINAL_USER_VALIDATION_CHECKLIST.md)
