# Continuum development

Continuum is a Tauri 2 desktop client maintained by PoshoDEV. Start with PROJECT_STATE.md, ARCHITECTURE.md, and docs/SECURITY.md.

- Keep provider protocols in Rust. React should send normalized requests and render public state.
- Treat original conversations and operation records as authoritative. Preserve them during prompt reconstruction and regeneration.
- Add database changes through numbered migrations. Test fresh databases, upgrades, and interrupted execution.
- Enforce workspace permission checks in the backend. Any future edit or command must pass a scoped approval policy and produce an audit record.
- Keep credentials out of SQLite, source, logs, and WebView state when introducing authenticated providers.
- Update PROJECT_STATE.md after significant milestones. Record verification alongside pending work.
- Use npm build, cargo fmt, cargo test, and cargo clippy locally. See docs/TESTING.md.

For persistence changes, read docs/CONTEXT_ENGINE.md, docs/CONTINUITY_ENGINE.md, docs/RECOVERY.md and docs/BACKUP_RESTORE.md. Run migration and failure-path tests against disposable databases. A recovery comparison must use evidence captured before interruption. Retain historical text through compaction.

Before changing migrations, verify the current schema and validate a standalone backup. Exercise recovery against scratch databases only. Avoid recording raw user content in operation and diagnostic metadata. The GitHub publication checklist is in docs/GITHUB_WORKFLOW.md.
