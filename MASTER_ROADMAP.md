# Continuum master roadmap

Persistent Intelligence.

Continuum is a local-first desktop assistant that carries useful context across conversations and helps users work on projects through reviewable tools. Grow in this order.

1. Make memory dependable. Users can verify what was saved, where it came from, which scope may recall it, and what happens when a fact is replaced or deleted.
2. Prove tools and integrations end to end. Discovery, authorization, actual execution, evidence, revocation, and recovery each need acceptance.
3. Let a new user install Continuum, choose a suitable model, get a first reply, and understand the application without coaching.

Current baseline is **0.9.3 Alpha · PARTIAL**. The release candidate requires an explicit decision and the evidence listed in the release strategy. Version labels below are proposed sequencing. Review the [current backlog](ROADMAP.md), [project state](PROJECT_STATE.md), and [release strategy](RELEASE_STRATEGY.md).

## Six product pillars

| Pillar | What it owns | Baseline and direction |
| --- | --- | --- |
| Memory Core | Durable, source-linked memory and recovery. | Explicit recall and provenance observed. Expand independently checked supersession, deletion, isolation and disclosure. |
| Chat Engine | Conversations, drafts and personality. | Real local replies and retained history observed. Stabilize draft isolation, onboarding, streaming and clarity of errors. |
| Agent Engine | Planning, reviewed changes, checks and execution. | Real native offline execution and restart observed. Close exact file verification and expand supervised role handoffs after that gate. |
| Inference Engine | Providers, models, context and resource admission. | Local adapters and limited routing exist. Verify capability checks and model lifecycle before adding engines. |
| Integration Engine | Tool discovery, plugins, MCP and APIs. | Local references and read presets exist. Prove external integrations one connector and operation at a time. |
| Reliability Engine | Permissions, verification, tests, audit and privacy. | Schema 015, isolated execution and recovery evidence exist. Close the remaining native accessibility and distribution gates. |

## Proposed pre-1.0 sequence

| Candidate | Value, dependency and acceptance |
| --- | --- |
| **0.9.4 · Product Reliability** | Close the 0.9.3 defects and qualify first response on a clean installation, provider with no model, long-term memory, cancellation, resource behavior, recovery and permissions. Reuse the current runtime and disposable evidence fixtures. |
| **0.9.5 · Integration Foundation** | Consolidate the existing MCP registry and discovery, document lifecycle and permissions, and verify bounded local calls, approvals and activity end to end. The proposed 1.1 phase expands external connectors after this foundation is stable. |
| **0.9.6 · Model & Runtime Expansion** | Optional experiment. Compare existing models and candidate engines, hardware discovery, model inventory and performance with measured resource bounds. Limit changes to experiments unless a supported candidate passes verification and the scope is approved. |

These labels are planning candidates. The release candidate may proceed once its mandatory evidence is sufficient and the owner approves it. The proposed experimental runtime work does not gate the candidate. Stable 1.0 remains a separate publication decision tied to the exact build, release evidence and user documentation.

## Proposed sequence

| Milestone | User value and dependencies | Architecture and permissions | Acceptance and tests | Resource and documentation requirements |
| --- | --- | --- | --- | --- |
| **1.0 · Release Candidate** | A dependable Apple Silicon install and first chat. Depends on a clean install and closure of critical 0.9.3 findings. | Keep the local data model, verified offline guest, exact approvals and reviewable recovery. Voice remains disabled in the shipped experience unless separately qualified and approved. | A new user completes setup and receives a real reply. Two drafts stay independent. Verify memory update, deletion, scope and recovery. Complete an exact native Agent edit and test. Exercise backup restore, spoken accessibility and signed installation in separate profiles. | Measure startup, idle work, short local inference, guest lifecycle and cancellation on known hardware. Publish the supported OS and feature matrix, setup guide, privacy notes, and evidence. |
| **1.1 · Integration Engine** | Discover and use a small set of tools from one settings area. Depends on stable approval, credential, and journal contracts. | Extend the existing registry and IPC in Rust with scoped connector registration, protocol-specific adapters, and a shared disclosure check. Start with authorized read-only GitHub and MCP. Select a bounded REST adapter after proving its endpoint and schema policy. | Separate native GitHub REST and MCP read receipts. Test endpoint binding, schemas, auth expiry and refresh where supported, cancellation, scope denial, redaction, and restart. External mutations require their own acceptance. | Bound catalog, requests, output and background work. Publish per-connector capabilities, permissions, setup, failure messages and credential removal behavior. |
| **1.2 · Advanced Memory** | Recall durable personal and project facts, review conflicts and forget facts reliably. Depends on stable sources, export and disclosure behavior. | Extend the versioned memory store, scope-based retrieval and provenance. Use retirement evidence, independent disclosure grants and versioned migration/backup. | Test fictional facts across chats and projects, preference supersession, conflicting sources, transient exclusions, deletion without resurrection, compaction, restart and exports. Include paraphrased disclosure attempts and independent ground truth. | Bound retrieval and embeddings, measure latency and prompt overhead, and document retention, backups and export. |
| **1.3 · Agent Ecosystem** | Give a task specialized planning, implementation, testing and review with understandable handoffs. Depends on trustworthy exact edits, verification and tool approvals. | Extend Goal Mode's sequential roles with typed task dependencies, limited scope per role and explicit delegation. Keep a single coordinator and shared execution and inference admission. | Demonstrate a reproducible task with independently verified results, safe denial, dependency blocking, cancellation and recovery without replay. Compare a supervised sequential baseline before considering concurrent inference. | One heavy workload by default. Record actual memory pressure, per-role token/time budgets, checkpoint behavior and approval scope. |
| **1.4 · Automation Engine** | Schedule useful reminders and repeatable workflows. Depends on explicit permission, cancellation, and reliable task recovery. | Add durable scheduling, run history and idempotency using scoped workflow capabilities. Treat external delivery as separately authorized. | Exercise due, missed, duplicate, cancelled, expired and interrupted runs. Check time zones, retries, revocation, and recovery with disposable profiles and synthetic payloads. | Bound schedules and concurrency, avoid runaway wakeups, and document background behavior, local notifications and enabled external destinations. |
| **2.0 · Continuum Ecosystem** | Use Continuum across approved surfaces while preserving portable user control. Depends on versioned public contracts and independent privacy reviews. | Evaluate opt-in sync, a scoped API, client integration and recoverable enrollment. Keep identities, data stores and grants independently revocable. | Independently qualify authentication, least privilege, enrollment and revocation, conflict handling, deletion propagation and platform recovery. | Establish device, network and storage budgets after a prototype. Publish SDK, interoperability, privacy and compatibility guarantees only for verified surfaces. |

## Scope decisions

- Keep **Simple**, **Advanced**, and **Setup Wizard**. Improve the conversation flow with familiar patterns, keep Continuum's own identity, and evaluate ASCII visual treatments with reduced motion and measured idle cost.
- Voice remains hidden through the current feature flag. A future opt-in return needs physical microphone, bilingual transcription and editing, playback, permission denial and cancellation evidence in a separate profile.
- Keep the planned integrations and separately verify each supported operation. Store and retrieve memory locally under explicit scope. Sharing is a separate permission.
- Preserve the normal user database, the release baseline and historical Genesis results. Measure routing, verification and resource costs in disposable profiles. Keep implementation, research and release authorization independent.

[Future capabilities and research](FUTURE_FEATURES.md) · [Connector architecture](INTEGRATION_ARCHITECTURE.md)

## Documentation map

| Purpose | Owning documents |
| --- | --- |
| Product introduction and installation | [README](README.md), [installation](docs/INSTALLATION.md) |
| History and current state | [Changelog](CHANGELOG.md), [project state](PROJECT_STATE.md), [active roadmap](ROADMAP.md) |
| Architecture, decisions and boundaries | [Architecture](ARCHITECTURE.md), [decisions](docs/DECISIONS.md), [security](docs/SECURITY.md), [privacy](docs/PRIVACY.md), [integration architecture](INTEGRATION_ARCHITECTURE.md) |
| Acceptance evidence and unresolved work | [Testing](docs/TESTING.md), [known issues](KNOWN_ISSUES.md), [pending user actions](PENDING_USER_ACTIONS.md), [release readiness](docs/RELEASE_READINESS.md) |
| Contribution workflow | [Contributing](CONTRIBUTING.md), [release strategy](RELEASE_STRATEGY.md) |
