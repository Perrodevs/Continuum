CREATE TABLE intelligence_goals (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id INTEGER NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    workspace_id INTEGER NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    state TEXT NOT NULL CHECK(state IN ('ready','queued','running','paused','interrupted','blocked','awaiting_review','completed','cancelled')),
    definition TEXT NOT NULL CHECK(json_valid(definition)),
    requests INTEGER NOT NULL DEFAULT 0 CHECK(requests >= 0),
    tokens_reserved INTEGER NOT NULL DEFAULT 0 CHECK(tokens_reserved >= 0),
    checkpoint_id INTEGER REFERENCES checkpoints(id) ON DELETE SET NULL,
    linked_run INTEGER REFERENCES agent_runs(id) ON DELETE SET NULL,
    verification_required INTEGER NOT NULL DEFAULT 0 CHECK(verification_required IN (0,1)),
    error TEXT,
    created_at INTEGER NOT NULL DEFAULT(unixepoch()),
    updated_at INTEGER NOT NULL DEFAULT(unixepoch())
);
CREATE UNIQUE INDEX intelligence_active_goal ON intelligence_goals(session_id)
WHERE state NOT IN ('completed','cancelled');
CREATE TABLE intelligence_steps (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    goal_id INTEGER NOT NULL REFERENCES intelligence_goals(id) ON DELETE CASCADE,
    role INTEGER NOT NULL CHECK(role BETWEEN 0 AND 3),
    journal_id TEXT NOT NULL UNIQUE REFERENCES operation_journal(id),
    state TEXT NOT NULL CHECK(state IN ('queued','running','completed','failed','interrupted','paused','cancelled','blocked')),
    details TEXT CHECK(details IS NULL OR json_valid(details)),
    handoff TEXT CHECK(handoff IS NULL OR json_valid(handoff)),
    error TEXT,
    created_at INTEGER NOT NULL DEFAULT(unixepoch())
);
CREATE INDEX intelligence_goal_steps ON intelligence_steps(goal_id,id);
CREATE UNIQUE INDEX intelligence_completed_role ON intelligence_steps(goal_id,role) WHERE state='completed';
