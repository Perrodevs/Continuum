CREATE TABLE tool_integrations (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    endpoint TEXT NOT NULL UNIQUE,
    enabled INTEGER NOT NULL CHECK(enabled IN (0, 1))
);

CREATE TABLE tool_selections (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id INTEGER NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    intent TEXT NOT NULL,
    selected TEXT NOT NULL CHECK(json_valid(selected)),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    selection_us INTEGER NOT NULL
);
CREATE INDEX tool_selections_session ON tool_selections(session_id, id DESC);

CREATE TABLE tool_invocations (
    id TEXT PRIMARY KEY REFERENCES operation_journal(id),
    session_id INTEGER REFERENCES conversations(id) ON DELETE SET NULL,
    integration TEXT NOT NULL,
    tool TEXT NOT NULL,
    digest TEXT NOT NULL,
    argument_bytes INTEGER NOT NULL,
    state TEXT NOT NULL CHECK(state IN ('proposed','denied','running','completed','failed','cancelled','timed_out','outcome_unknown')),
    expiry INTEGER NOT NULL,
    duration_ms INTEGER,
    result_bytes INTEGER,
    error TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX tool_invocations_session ON tool_invocations(session_id, created_at DESC);
