# Agent Core

## Exact file content

For a single-file creation with byte-for-byte requirements, specify the workspace-relative path and a JSON string on separate lines. The JSON string preserves escapes such as `\n` and `\r\n`.

```text
Propose exactly one create_file for trail-note.md.
Exact file content: "# Trail Mix\n"
Propose python3 -m unittest.
```

The planner checks the model's proposal against the supplied text before creating the diff. Exact file and command approvals remain separate. Verification checks the approved file against the expected bytes and rejects evidence if the workspace changes. For other open-ended requirements, use the existing review and independent tests.

Open a workspace-bound Agent session, choose a local model, set a timeout and operation limit, and submit an objective. The backend restores project memory, inventories allowed files and validates a structured plan with observable completion criteria. Plans, proposals, approvals and outcomes persist in SQLite schema 005. Plan can record database state but cannot change workspace contents. An Act run adds the ability to apply individually approved proposals.

File publication uses preflight and observed hashes, audit records and checkpoints. A persisted checklist and verified operation state are available today. Automatic dependency scheduling, task priorities, iterative autonomous corrections and proof of every natural-language criterion are future work. The applied state certifies the operation’s observed filesystem outcome.

## 0.3.1 additions

Review and approve exact change sets of up to twelve file proposals. Link file proposals to tasks and record prerequisites. The manual next-iteration action creates a new run linked to its predecessor, within the original limit of one to eight revisions including the initial plan. It carries bounded proposal states into the reconstructed context. Identical sets of proposed effects are rejected within that chain.
