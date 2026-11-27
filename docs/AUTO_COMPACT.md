# AutoCompact

Chat and Agent can retain long histories in SQLite while submitting only a bounded working context to a model. AutoCompact reuses Continuum's deterministic extractive snapshots. It sends verbatim excerpts selected from original messages, with message IDs and topic labels. The originals remain available. The application verifies the snapshot checksum and matches each excerpt against its original before reuse.

Automatic compaction is enabled by default. The default warning, automatic compaction, and budget-review thresholds are 70%, 80%, and 85% of usable input capacity after output reservation and applicable safety margins. Existing settings carry forward. Critical material must still fit the hard budget. Use **Compact Context** in Context Inspector to request a snapshot manually when the session is idle.

Chat stores a projection of conversation tasks. Agent snapshots also capture the objective, structured requirements, planning stage, errors, source paths and hashes, tasks, exact command proposals and their digests, execution evidence, checkpoints, and the observed permission state. The snapshot records this state for inspection. Current permissions, proposal digests, source hashes, and runtime checks retain authority over future operations.

An invalid or unavailable snapshot falls back to bounded verified history when possible. Persistence uses the existing SQLite transaction and versioned snapshot table. Reusing the same boundary is idempotent. No schema migration is required for 0.4.2.

See [Context lifecycle](CONTEXT_LIFECYCLE.md) and [measured results](PERFORMANCE.md).
