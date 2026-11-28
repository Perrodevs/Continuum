# Continuum architecture

Continuum is a Tauri 2 desktop application with React, TypeScript, Rust and SQLite. The typed IPC client is in `src/api.ts`. Rendering and transient UI state live in the frontend. The backend owns persistence, provider communication, scoped read checks and recovery.

| Responsibility | Modules |
| --- | --- |
| Sessions and generation | `chat.rs`, `provider.rs` |
| Memory and semantic ranking | `memory.rs`, `semantic.rs` |
| Context budgeting and versioned summaries | `context.rs`, `compaction.rs` |
| Durable tasks, checkpoints and recovery | `continuity.rs`, `checkpoints.rs`, `workspace.rs` |
| SQLite and backup | `db.rs`, `backups.rs`, `integrity.rs` |
| Commands and window lifecycle | `main.rs`, `App.tsx`, `ContinuityPanels.tsx` |

A generation reserves the single active slot, detects model metadata when available and optionally obtains semantic rankings. A transaction records the user turn, builds the bounded prompt, writes the assistant row and records the context breakdown. Streaming text is periodically persisted. Final status, usage and checkpoint are written together. WAL and synchronous FULL protect committed SQLite state. Backup restoration holds the same generation lock and uses a validated staging database and safety copy.

Migration 003 adds typed memory metadata, related IDs, tasks and tracked files, source-linked compactions, context telemetry, checkpoint checksums, and dismissed recovery markers. Legacy checkpoints remain browseable but cannot be verified for restore.

[Memory](docs/MEMORY_ARCHITECTURE.md) · [Continuity](docs/CONTINUITY_ENGINE.md) · [Recovery](docs/RECOVERY.md)

## 0.2.1 Memory Integrity

The local tokenizer registry is managed by `tokenizer.rs` and used by generation and tentative context previews. `health.rs` examines physical and logical integrity separately. `recovery.rs` is initialized before database-dependent UI, preserves bytes and validates staged replacements. `journal.rs` records redacted scopes, state transitions and verification. Migration 004 adds identity/deduplication metadata, revisions, relation guards and the journal.

## Agent Core

React renders the session, workspace explorer, approvals, previews and recovery state over the typed IPC in `src/api.ts`. Rust owns the run state machine and approval transactions in `agent.rs`, exact unified patch validation in `agent_diff.rs`, scoped filesystem access in `agent_workspace.rs`, read-only index inspection in `agent_git.rs`, and provider and native tool stream handling in `provider.rs` and `agent_tool_stream.rs`.

Agent runs attach to a workspace and conversation. A bounded context assembly uses the provider context budget, optional verified tokenizer, workspace inventory, selected text and scoped project memory. A validated plan creates a checkpoint and proposals. Act applies one approved proposal at a time. The journal and checkpoints bracket filesystem publication. On restart the database marks unfinished activity and any uncertain write is inspected before it can be resolved.

## Execution Engine Alpha

Schema 006 adds change sets, per-member publication phases, a task graph, bounded planning revisions and durable Chat diagnostics. The existing proposal model remains the authority for file contents and individual hashes. `agent/changes.rs` coordinates approvals and staging. `agent_tasks.rs` checks dependency edges and links task evidence to journal entries. `execution.rs` validates command proposals and reports discovered backend candidates. The terminal currently renders blocked proposals.

Chat separates provider signals, text and usage. It preserves partial text and records a diagnostic for failed responses. Supported LM Studio models exposing a reasoning-off setting receive a Chat request with reasoning disabled.

## 0.3.2 Execution Preflight

`execution/input.rs` builds a deterministic manifest from an exact persisted command and an explicit list of authorized workspace paths. It reads bounded regular UTF-8 files through the existing workspace capability and returns relative names, sizes and SHA-256 hashes. Review entries persist only operation metadata. The manifest is a preview and does not grant approval, stage files or start a process. A future adapter must bind a review to the bytes actually delivered to a verified guest and recheck them at admission.

Task admission now walks prerequisite and child edges transitively, checks their completed journal evidence and rereads linked file hashes. This preserves historical evidence while preventing dependent writes based on outdated file contents.

## Sandbox Engine

`execution/sandbox.rs` owns conservative settings and one in-memory snapshot. It checks the same stored command, current workspace read access and reviewed input fingerprint before retaining verified bytes. A separately bound policy digest includes the selected profile and limits. Rust IPC exposes metadata and discard controls. Copy bytes remain process-local. Restore, cancellation or permission revocation evict the matching copy. The standalone Virtualization diagnostic in `tools/sandbox` is outside the production command path.

## Runtime Integration

Rust owns approval consumption, VM ownership and persistence. The bundled signed Swift adapter owns Virtualization.framework. The guest supervisor checks isolation and drops privileges before starting tests. React renders persisted backend state. Migration 007 adds execution evidence. [Runtime architecture](docs/RUNTIME_INTEGRATION.md) · [Protocol](docs/RUNTIME_PROTOCOL.md)

## Runtime Expansion

Execution profiles define validated command shapes and pinned boot inputs. Schema 008 persists profile, expected and reported counts and artifact records. Project detection uses the existing scoped inventory. [Runtime Expansion](docs/RUNTIME_EXPANSION.md)

## Final validation

Schema 8 remains current. The native UI presents profile availability separately from loading and status errors. Terminal refreshes recent durable records without overlapping scheduled polls and disregards stale replies. Native approval boundaries and the offline runtime are covered by the final verification matrix. [Validation](docs/FINAL_VALIDATION.md)

## Continuity Engine · 0.4.0 Alpha

Agent planning uses a deterministic allocation ledger, bounded source references, and schema 009 attempt records. The UI reads durable diagnostics through existing Agent IPC, while providers and sandbox execution retain their existing boundaries. See [0.4.0 architecture notes](docs/ARCHITECTURE.md) and [Agent planning](docs/AGENT_PLANNING.md).

## Setup Wizard and User Experience · 0.9.0 Alpha

`setup_preferences.rs` serializes a versioned presentation preference and resumable setup state into the existing settings table. It does not create a separate store or grant permissions. `setup_inventory.rs` owns normalized local discovery and the optional artifact boundary. The App shell changes which views are visible without changing the underlying conversation, memory, provider configuration or approval models. System Health combines small summaries from existing services and sends heavier checks through explicit requests.
