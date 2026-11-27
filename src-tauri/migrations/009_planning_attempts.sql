CREATE TABLE planning_attempts (
    run_id INTEGER NOT NULL REFERENCES agent_runs ON DELETE CASCADE,
    attempt INTEGER NOT NULL CHECK(attempt BETWEEN 1 AND 4),
    request_id TEXT NOT NULL UNIQUE,
    stage TEXT NOT NULL,
    started_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    duration_ms INTEGER,
    error TEXT,
    details TEXT NOT NULL CHECK(json_valid(details)),
    PRIMARY KEY (run_id, attempt)
);
