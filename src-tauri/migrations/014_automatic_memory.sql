ALTER TABLE memory ADD COLUMN recall_enabled INTEGER NOT NULL DEFAULT 1 CHECK(recall_enabled IN (0,1));

CREATE TABLE memory_receipts (
  id TEXT PRIMARY KEY,
  memory_id INTEGER NOT NULL REFERENCES memory ON DELETE CASCADE,
  conversation_id INTEGER REFERENCES conversations ON DELETE SET NULL,
  message_id INTEGER REFERENCES messages ON DELETE SET NULL,
  kind TEXT NOT NULL CHECK(kind IN ('created','superseded','suggested','matched')),
  origin TEXT NOT NULL CHECK(origin IN ('explicit','user_assertion','model_suggestion')),
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX memory_receipts_record ON memory_receipts(memory_id, created_at);
CREATE INDEX memory_receipts_message ON memory_receipts(message_id);
