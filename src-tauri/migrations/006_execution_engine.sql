ALTER TABLE messages ADD COLUMN diagnostic TEXT;

CREATE TABLE agent_change_sets (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id INTEGER NOT NULL REFERENCES agent_runs ON DELETE CASCADE,
    digest TEXT NOT NULL,
    state TEXT NOT NULL CHECK(state IN ('approved','applying','applied','stale','requires_review','reviewed','revoked')),
    journal_id TEXT REFERENCES operation_journal ON DELETE SET NULL,
    checkpoint_id INTEGER REFERENCES checkpoints ON DELETE SET NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE TABLE agent_change_members (
    set_id INTEGER NOT NULL REFERENCES agent_change_sets ON DELETE CASCADE,
    proposal_id INTEGER NOT NULL REFERENCES agent_proposals ON DELETE CASCADE,
    digest TEXT NOT NULL,
    phase TEXT NOT NULL DEFAULT 'pending' CHECK(phase IN ('pending','staged','writing','applied','uncertain')),
    stage_name TEXT,
    PRIMARY KEY(set_id,proposal_id)
);
CREATE INDEX agent_change_sets_run ON agent_change_sets(run_id,id);

CREATE TABLE agent_tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id INTEGER NOT NULL REFERENCES agent_runs ON DELETE CASCADE,
    parent_id INTEGER REFERENCES agent_tasks ON DELETE RESTRICT,
    title TEXT NOT NULL,
    criterion TEXT NOT NULL,
    priority INTEGER NOT NULL CHECK(priority BETWEEN 1 AND 5),
    proposal_id INTEGER UNIQUE REFERENCES agent_proposals ON DELETE CASCADE,
    verified_at TEXT,
    evidence_journal_id TEXT REFERENCES operation_journal ON DELETE SET NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE TABLE agent_task_edges (
    task_id INTEGER NOT NULL REFERENCES agent_tasks ON DELETE CASCADE,
    dependency_id INTEGER NOT NULL REFERENCES agent_tasks ON DELETE CASCADE,
    CHECK(task_id != dependency_id),
    PRIMARY KEY(task_id,dependency_id)
);
CREATE INDEX agent_tasks_run ON agent_tasks(run_id,id);

ALTER TABLE agent_runs ADD COLUMN previous_run_id INTEGER REFERENCES agent_runs ON DELETE SET NULL;
ALTER TABLE agent_runs ADD COLUMN iteration INTEGER NOT NULL DEFAULT 1 CHECK(iteration BETWEEN 1 AND 8);
ALTER TABLE agent_runs ADD COLUMN max_iterations INTEGER NOT NULL DEFAULT 4 CHECK(max_iterations BETWEEN 1 AND 8);
ALTER TABLE agent_runs ADD COLUMN plan_fingerprint TEXT;
