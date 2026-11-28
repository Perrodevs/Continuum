# Decisions

## SQLite source of truth

Use SQLite with WAL, synchronous FULL, foreign keys and transactional migrations. A generation has a persisted assistant row even while streaming. Summaries, when introduced, will be derived records with source references.

## Bounded prompt reconstruction

Retain the most recent contiguous history that fits the estimated budget and reserve capacity for output. Select the latest completed response per user turn. Keep prior attempts and omitted turns available in session history.

## Limit Alpha workspace capabilities

Start with explicitly granted, scoped file reads and folder listing. Preserve audit outcomes. Plan sessions can be associated with a workspace and use pins if opted in. They never automatically send file previews to providers.

## Local provider boundary

Run HTTP through Rust to fixed loopback origins and disable redirects and inherited proxy settings. Normalize the provider’s stream before emitting UI events. Authenticated and custom endpoints will require a separate origin and credential model.

## Alpha 0.2 evidence and safety

Compactions are extractive and versioned so a summary can be checked against source messages without another model call. Model switching changes the context budget and records a checkpoint, with no conversion of stored messages. Recovery uses an earlier workspace baseline and current scoped evidence. Database restore stages and validates a copy, creates a safety backup, disables restored read grants and clears previous automatic backup and retrieval opt-ins.

## Alpha 0.2.1 storage recovery

Treat an unavailable primary as an explicit startup mode, with no database-backed app commands. Keep backup manifests and diagnostics outside SQLite. Existing bytes and sidecars are copied, verified and retained before publishing a staged replacement. Optional HF tokenizers count content with padding and truncation disabled, while formatting remains estimated. Only exact bindings are selected automatically from the cache.

## Agent Core write boundary

Separate the model plan, workspace grant, exact-operation approval and Apply action. Persist the operation before filesystem publication and verify observed state afterwards. A diagnostic uncertainty survives restart. Keep command execution disabled on systems without a verified isolation backend.

## Verify the runner before admission

Keep command admission closed while discovery reports only unavailable or unverified candidates. A future disposable guest should receive only a bounded workspace snapshot and explicit arguments. Prefer exporting verifiable artifacts over mounting the host home directory.

Stage all selected files before publication. Treat each file as a separate durable phase and check the full set after publication. Review partial sets in place and require fresh approvals for reversals.

## 0.9.3 release preparation and product direction

- Prioritize memory reliability, trustworthy tool execution and first-run usability. Each increment carries reproducible evidence, documented limitations and a changelog entry.
- Keep a 0.9.3 working baseline. Record 0.9.4–0.9.6 and 1.x–2.0 as proposed milestones. The owner decides version advancement and publication after the applicable acceptance criteria pass.
- Keep Voice hidden pending separate qualification. Keep recall, export and external disclosure as independent decisions.
- Extend the Rust tool registry and journal for integrations. Define capabilities and scopes per connector and establish read-only acceptance before exposing mutations.

[Master roadmap](../MASTER_ROADMAP.md) · [Integration architecture](../INTEGRATION_ARCHITECTURE.md) · [Release strategy](../RELEASE_STRATEGY.md)
