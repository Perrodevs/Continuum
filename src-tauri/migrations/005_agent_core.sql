ALTER TABLE permissions ADD COLUMN agent_write INTEGER NOT NULL DEFAULT 0 CHECK(agent_write IN (0,1));
CREATE TABLE agent_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id INTEGER NOT NULL REFERENCES conversations ON DELETE CASCADE,
    workspace_id INTEGER NOT NULL REFERENCES workspaces ON DELETE CASCADE,
    root_identity TEXT NOT NULL,
    objective TEXT NOT NULL,
    mode TEXT NOT NULL DEFAULT 'plan' CHECK(mode IN ('plan','act')),
    state TEXT NOT NULL CHECK(state IN ('idle','analyzing','planning','awaiting_approval','executing','verifying','paused','interrupted','recovering','completed','failed','cancelled')),
    max_operations INTEGER NOT NULL CHECK(max_operations BETWEEN 1 AND 12),
    timeout_seconds INTEGER NOT NULL CHECK(timeout_seconds BETWEEN 10 AND 180),
    model TEXT NOT NULL, provider TEXT NOT NULL,
    plan_json TEXT, error TEXT,
    checkpoint_id INTEGER REFERENCES checkpoints ON DELETE SET NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX agent_runs_session ON agent_runs(session_id,id);
CREATE TABLE agent_proposals (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id INTEGER NOT NULL REFERENCES agent_runs ON DELETE CASCADE,
    kind TEXT NOT NULL CHECK(kind IN ('file','directory','command')),
    path TEXT NOT NULL,
    reason TEXT NOT NULL,
    before_text TEXT, after_text TEXT,
    before_hash TEXT, after_hash TEXT,
    digest TEXT NOT NULL,
    state TEXT NOT NULL CHECK(state IN ('pending','approved','rejected','changes_requested','applying','applied','stale','requires_review','blocked','cancelled')),
    journal_id TEXT REFERENCES operation_journal ON DELETE SET NULL,
    checkpoint_id INTEGER REFERENCES checkpoints ON DELETE SET NULL,
    observed_hash TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX agent_proposals_run ON agent_proposals(run_id,id);
CREATE TABLE agent_approvals (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    proposal_id INTEGER NOT NULL REFERENCES agent_proposals ON DELETE CASCADE,
    proposal_digest TEXT NOT NULL,
    decision TEXT NOT NULL CHECK(decision IN ('approve','reject','request_changes','confirm_observed')),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX agent_approvals_proposal ON agent_approvals(proposal_id,id);
