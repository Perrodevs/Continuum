ALTER TABLE runtime_commands ADD COLUMN profile TEXT NOT NULL DEFAULT 'python';
ALTER TABLE runtime_commands ADD COLUMN expected_tests INTEGER CHECK(expected_tests BETWEEN 1 AND 10000);
ALTER TABLE runtime_commands ADD COLUMN observed_tests INTEGER CHECK(observed_tests BETWEEN 0 AND 1000000);

CREATE TABLE runtime_artifacts (
    command_id TEXT NOT NULL REFERENCES runtime_commands ON DELETE CASCADE,
    format TEXT NOT NULL CHECK(format IN ('json','md','txt')),
    path TEXT NOT NULL,
    digest TEXT NOT NULL,
    root_identity TEXT NOT NULL,
    status TEXT NOT NULL CHECK(status IN ('publishing','published','requires_review')),
    journal_id TEXT NOT NULL REFERENCES operation_journal,
    PRIMARY KEY(command_id, format)
);
