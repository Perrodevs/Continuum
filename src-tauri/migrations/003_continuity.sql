ALTER TABLE memory ADD COLUMN category TEXT NOT NULL DEFAULT 'note';
ALTER TABLE memory ADD COLUMN created_at TEXT NOT NULL DEFAULT '';
UPDATE memory SET created_at=updated_at;
ALTER TABLE memory ADD COLUMN importance INTEGER NOT NULL DEFAULT 3 CHECK(importance BETWEEN 1 AND 5);
ALTER TABLE memory ADD COLUMN verification TEXT NOT NULL DEFAULT 'unverified' CHECK(verification IN ('unverified','verified','disputed'));
ALTER TABLE memory ADD COLUMN topic TEXT NOT NULL DEFAULT '';
ALTER TABLE memory ADD COLUMN source TEXT NOT NULL DEFAULT '';
CREATE TABLE memory_relations (
  memory_id INTEGER NOT NULL REFERENCES memory ON DELETE CASCADE,
  related_id INTEGER NOT NULL REFERENCES memory ON DELETE CASCADE,
  CHECK(memory_id<>related_id), PRIMARY KEY(memory_id,related_id)
);
CREATE TABLE tasks (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  conversation_id INTEGER NOT NULL REFERENCES conversations ON DELETE CASCADE,
  title TEXT NOT NULL,
  done INTEGER NOT NULL DEFAULT 0 CHECK(done IN (0,1)),
  updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX tasks_session ON tasks(conversation_id,id);
CREATE TABLE tracked_files (
  conversation_id INTEGER NOT NULL REFERENCES conversations ON DELETE CASCADE,
  path TEXT NOT NULL,
  PRIMARY KEY(conversation_id,path)
);
CREATE TABLE compactions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  conversation_id INTEGER NOT NULL REFERENCES conversations ON DELETE CASCADE,
  version INTEGER NOT NULL,
  summary TEXT NOT NULL,
  checksum TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  UNIQUE(conversation_id,version)
);
CREATE TABLE context_runs (
  message_id INTEGER PRIMARY KEY REFERENCES messages ON DELETE CASCADE,
  usage TEXT NOT NULL,
  input_tokens INTEGER,
  output_tokens INTEGER,
  estimated_output INTEGER,
  memory_refs TEXT NOT NULL,
  compaction_id INTEGER REFERENCES compactions ON DELETE SET NULL
);
ALTER TABLE checkpoints ADD COLUMN checksum TEXT;
CREATE TABLE recovery_dismissed (
  message_id INTEGER PRIMARY KEY REFERENCES messages ON DELETE CASCADE
);
