# Agent Core

Open a workspace-bound Agent session, choose a local model, set a timeout and operation limit, and submit an objective. The backend restores project memory, inventories allowed files and validates a structured plan with observable completion criteria. Plans, proposals, approvals and outcomes persist in SQLite schema 005. Plan can record database state but cannot change workspace contents. An Act run adds the ability to apply individually approved proposals.

File publication uses preflight and observed hashes, audit records and checkpoints. A persisted checklist and verified operation state are available today. Automatic dependency scheduling, task priorities, iterative autonomous corrections and proof of every natural-language criterion are future work. The applied state certifies the operation’s observed filesystem outcome.

## 0.3.1 additions

Review and approve exact change sets of up to twelve file proposals. Link file proposals to tasks and record prerequisites. The manual next-iteration action creates a new run linked to its predecessor, within the original limit of one to eight revisions including the initial plan. It carries bounded proposal states into the reconstructed context. Identical sets of proposed effects are rejected within that chain.
