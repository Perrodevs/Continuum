# Project state · Continuum 0.2.1 Alpha

Codename and tagline: Persistent Intelligence. Developer: PoshoDEV.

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
