# Continuum development

Continuum is a Tauri 2 desktop client maintained by PoshoDEV. Start with PROJECT_STATE.md, ARCHITECTURE.md, and docs/SECURITY.md.

- Keep provider protocols in Rust. React should send normalized requests and render public state.
- Treat original conversations and operation records as authoritative. Preserve them during prompt reconstruction and regeneration.
- Add database changes through numbered migrations. Test fresh databases, upgrades, and interrupted execution.
- Enforce workspace permission checks in the backend. Every edit must pass the scoped approval policy and produce an audit record. Keep command execution disabled until filesystem, network, credentials and process isolation can be verified.
- Keep credentials out of SQLite, source, logs, and WebView state when introducing authenticated providers.
- Update PROJECT_STATE.md after significant milestones. Record verification alongside pending work.
- Use npm build, cargo fmt, cargo test, and cargo clippy locally. See docs/TESTING.md.

For persistence changes, read docs/CONTEXT_ENGINE.md, docs/CONTINUITY_ENGINE.md, docs/RECOVERY.md and docs/BACKUP_RESTORE.md. Run migration and failure-path tests against disposable databases. A recovery comparison must use evidence captured before interruption. Retain historical text through compaction.

Before changing migrations, verify the current schema and validate a standalone backup. Exercise recovery against scratch databases only. Avoid recording raw user content in operation and diagnostic metadata. The GitHub publication checklist is in docs/GITHUB_WORKFLOW.md.

- Keep approval decisions tied to the exact proposal digest. On recovery, inspect actual bytes and never replay a write automatically.
- Separate provider protocol acceptance from permission decisions. Run real model checks only against disposable projects.

- Test coordinated writes and recovery with disposable files. Verify every selected hash before staging and retain per-file evidence. Keep uncertain effects reviewable and never replay them on restart.
- Execution discovery may inspect installation indicators. A launch adapter needs independent verification of its isolation and process lifecycle before exposing approvals or command execution.

- Keep the standalone Virtualization diagnostic separate from app execution. A successful host probe or configuration validation cannot grant guest readiness. Never boot an image without explicit authorization and verified provenance.

## Runtime Integration

Keep command proposals scoped to the fixed guest profile and approved input snapshots. Durable execution evidence belongs in the journal. Review [Runtime Integration](docs/RUNTIME_INTEGRATION.md) and [command approvals](docs/COMMAND_APPROVALS.md) before modifying the runtime.

## Runtime Expansion

Bind the exact runtime profile, input snapshot and verification policy to every command approval. Publish reports only through an explicitly approved creation diff and preserve uncertain cleanup for review. [Profiles](docs/RUNTIME_PROFILES.md)
