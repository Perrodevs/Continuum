CREATE TABLE workspaces (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL,
  root TEXT NOT NULL UNIQUE
);
CREATE TABLE permissions (
  workspace_id INTEGER PRIMARY KEY REFERENCES workspaces ON DELETE CASCADE,
  read_enabled INTEGER NOT NULL DEFAULT 0 CHECK(read_enabled IN (0, 1))
);
CREATE TABLE audit (
  id INTEGER PRIMARY KEY,
  workspace_id INTEGER REFERENCES workspaces ON DELETE SET NULL,
  operation TEXT NOT NULL,
  outcome TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE TABLE conversations (
  id INTEGER PRIMARY KEY,
  title TEXT NOT NULL,
  mode TEXT NOT NULL CHECK(mode IN ('chat','agent')),
  workspace_id INTEGER REFERENCES workspaces ON DELETE SET NULL,
  system_prompt TEXT NOT NULL DEFAULT '',
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE TABLE messages (
  id INTEGER PRIMARY KEY,
  conversation_id INTEGER NOT NULL REFERENCES conversations ON DELETE CASCADE,
  role TEXT NOT NULL CHECK(role IN ('user','assistant')),
  content TEXT NOT NULL,
  status TEXT NOT NULL CHECK(status IN ('complete','streaming','cancelled','failed','interrupted')),
  model TEXT,
  provider TEXT,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX message_history ON messages(conversation_id, id);
CREATE TABLE memory (
  id INTEGER PRIMARY KEY,
  workspace_id INTEGER REFERENCES workspaces ON DELETE CASCADE,
  body TEXT NOT NULL,
  pinned INTEGER NOT NULL DEFAULT 0 CHECK(pinned IN (0,1)),
  provenance TEXT NOT NULL DEFAULT 'user',
  updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE VIRTUAL TABLE memory_search USING fts5(body, content='memory', content_rowid='id');
CREATE TRIGGER memory_insert AFTER INSERT ON memory BEGIN
  INSERT INTO memory_search(rowid,body) VALUES(new.id,new.body);
END;
CREATE TRIGGER memory_delete AFTER DELETE ON memory BEGIN
  INSERT INTO memory_search(memory_search,rowid,body) VALUES('delete',old.id,old.body);
END;
CREATE TRIGGER memory_update AFTER UPDATE OF body ON memory BEGIN
  INSERT INTO memory_search(memory_search,rowid,body) VALUES('delete',old.id,old.body);
  INSERT INTO memory_search(rowid,body) VALUES(new.id,new.body);
END;
CREATE TABLE checkpoints (
  id INTEGER PRIMARY KEY,
  conversation_id INTEGER REFERENCES conversations ON DELETE SET NULL,
  message_id INTEGER REFERENCES messages ON DELETE SET NULL,
  label TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
