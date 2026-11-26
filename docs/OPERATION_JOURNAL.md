# Persistent operation journal

Significant app actions record an operation UUID, scope where available, type, creation/start/finish time, status and stable result/error codes. Journal rows omit prompts, filesystem paths, secrets and raw provider errors. The operation state machine accepts pending, running, completed, failed, cancelled, interrupted and requires-review.

Generation records its running state with the assistant message and binds its final state to the generation checkpoint in the same transaction. The existing workspace read audit records the attempted permission decision and result. Workspace read journal rows carry granted or denied status. Memory edits, planning tasks, checkpoint actions, workspace registration and permission changes, and manual backup creation have journal entries. For actions whose transaction is separate from the journal, completion records a reported result and does not claim independently verified effects. Operations left pending or running are marked interrupted at startup and are never replayed.

The journal is visible inside Memory Integrity. It is local SQLite metadata and therefore follows database restoration. Recovery of the physical primary also writes minimal filesystem markers outside SQLite. Agent file operations bind approval, preflight fingerprint, mutation and postflight verification to an operation ID.

An Agent proposal stores its operation ID, digest and checkpoint. The proposal owns before/after snapshots and observed hashes. The journal owns metadata and outcomes. A crash between the two durable transactions leaves a reviewable operation. An observed result is recorded after an explicit inspection and user confirmation.
