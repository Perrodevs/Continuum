# Roadmap

## 0.2.0 Alpha · Persistent Intelligence

Structured memory, local keyword and optional semantic retrieval, context budgeting and evidence-linked compaction, task snapshots, verified recovery, model metadata and validated SQLite restore.

## 0.2.1 Alpha · Memory Integrity

Tokenizer import and conservative prompt budgets, journal, checked backup manifests, recovery window independent of SQLite and tested 10,000-message sessions.

## Next milestone · Agent Core foundation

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
| 0.6.0 | Advanced Intelligence |
| 0.7.0 | Personality Engine |
| Later | Orbit Pets · deferred |
| 0.8.0 | Continuum Voice |
| 0.8.1 | Lexicon & Presence |
| 0.9.0 | Cross Platform & Beta |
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

Project Genesis — Final Validation will exercise every mandatory release function through the native application. Each criterion requires retained evidence, bounded correction cycles and regression testing before 1.0. This phase is planned.

## After 0.4.5

0.5.0 Alpha · Developer Tools & MCP remains planned: Plugin Manager, MCP integration, manual @mentions, automatic intent-based tool selection, bounded tool discovery, per-tool permissions and an activity inspector. Project Genesis — Final Validation remains planned for 0.9.1.

Genesis 008 closes the focused 0.4.x validation series. 0.5.0 Alpha remains Developer Tools & MCP. Planned model routing for 0.6.0 will compare general-purpose, coding-specialized and reasoning-specialized models and account for capabilities and loading cost. Project Genesis — Final Validation remains scheduled for 0.9.1.
