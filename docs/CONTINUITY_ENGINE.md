# Continuity Engine

Conversations are associated with a workspace in Agent Plan when created. A generation loads persisted instructions, the session's selected workspace, enabled pins, ranked memories, the durable task list, original conversation messages and any validated compaction needed for budget. Conversation and workspace identities are independent from the global provider/model setting.

The planning drawer stores pending and completed checklists in SQLite. Task edits create checkpoints transactionally. An opted-in user can provide up to 24 workspace-relative regular files to fingerprint. SHA-256 evidence is bounded to 8 MiB per tracked file. Within a conventional repository, the same permission gate protects reads of .git/HEAD, the referenced ref or packed-refs, and the index. Fingerprints describe the tracked sample, not the entire repository. Linked worktrees and Git data outside the authorized root are not followed.

Checkpoints record their session, workspace, source assistant message when applicable, task state, included memory IDs when available, operation and optional filesystem/Git evidence. Browsing checks the snapshot digest, and review recomputes the saved evidence against the current workspace. A changed, missing, revoked, or unverified workspace blocks task snapshot restoration. A safety checkpoint is made before replacing the session’s task list. File contents and repository state are never restored by this action.

Changing a configured model or provider creates a checkpoint. The next request uses the current session history, current tasks and that model’s budget. Provider metadata surfaces tool capability when available. No action replay or tool calling is implemented.

## Journal integration

Generation creates a journal row in the same transaction as prompt evidence. Completion binds it to the checkpoint. Recovery marks interrupted requests and workspace operations without performing their effects. The active tokenizer affects prompt budgeting independently of durable memory and task state.
