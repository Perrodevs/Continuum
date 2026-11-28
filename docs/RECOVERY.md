# Recovery

Managed startup checks SQLite quick integrity and the expected schema. Full foreign-key and FTS verification runs for backup validation, recovery and explicit diagnostics. Startup reconciles pending generation and workspace audit rows in a single transaction. An interrupted generation keeps its last stored partial text and gets a recovery checkpoint. For workspace conversations the check uses the fingerprint from before generation. If there is no valid baseline, recovery treats the workspace as unverified.

The interruption dialog can reopen a session after validating tracked evidence, open its transcript for review without verification, show a checkpoint, or start a new session. Resume reopens the saved session and presents its existing planning state. A model request begins when the user sends a message. A task snapshot restore replaces only the checklist after an explicit second confirmation and records a safety checkpoint. Commands and edits cannot be replayed in this Alpha.

Abrupt shutdown can lose the visible tokens since the last persisted stream snapshot. Out-of-band workspace changes, permission revocation, missing files or an evicted checkpoint may prevent verified resume. The transcript and durable tasks remain reviewable. An integrity failure stops the primary from opening and activates the recovery window.

Checkpoint SHA-256 catches inconsistent or damaged snapshots. This checksum does not authenticate a database against a same-user actor who can modify both the record and its digest.

Continuum also persists the focused conversation in ordinary use and attempts a clean-shutdown checkpoint when that session is still available and generation is idle.

## Primary database unavailable in 0.2.1

The recovery window loads before database-dependent UI and can find and validate backups or export a redacted diagnostic summary. The user can restore the selected or latest verified backup, or explicitly create an empty database. Continuum copies and verifies the original primary and its present WAL/SHM/rollback journal in a separate preservation directory. A durable marker prevents silent normal startup if replacement stops midway. The staged SQLite file is published atomically after sidecars are detached, verified again and then opened for normal use.
