ALTER TABLE memory ADD COLUMN normalized_digest TEXT;
CREATE INDEX memory_duplicate_scope ON memory(workspace_id, normalized_digest);
CREATE TABLE memory_revisions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    memory_id INTEGER NOT NULL REFERENCES memory ON DELETE CASCADE,
    body TEXT NOT NULL, source TEXT NOT NULL, provenance TEXT NOT NULL,
    category TEXT NOT NULL, topic TEXT NOT NULL, verification TEXT NOT NULL,
    importance INTEGER NOT NULL, pinned INTEGER NOT NULL,
    related_ids TEXT NOT NULL CHECK(json_valid(related_ids)),
    original_updated_at TEXT NOT NULL,
    archived_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX memory_revisions_lookup ON memory_revisions(memory_id,id);
CREATE TABLE retired_memory_ids(id INTEGER PRIMARY KEY);
CREATE TRIGGER memory_retired AFTER DELETE ON memory BEGIN
    INSERT OR IGNORE INTO retired_memory_ids VALUES(old.id);
END;
CREATE TRIGGER memory_revision BEFORE UPDATE OF body,source,category,topic,verification,importance,pinned ON memory BEGIN
    INSERT INTO memory_revisions(memory_id,body,source,provenance,category,topic,verification,importance,pinned,related_ids,original_updated_at)
    VALUES(old.id,old.body,old.source,old.provenance,old.category,old.topic,old.verification,old.importance,old.pinned,
           (SELECT json_group_array(related_id) FROM memory_relations WHERE memory_id=old.id),old.updated_at);
END;
CREATE TRIGGER memory_relation_scope BEFORE INSERT ON memory_relations BEGIN
    SELECT CASE WHEN NOT EXISTS (SELECT 1 FROM memory a JOIN memory b ON a.workspace_id IS b.workspace_id
        WHERE a.id=new.memory_id AND b.id=new.related_id)
        THEN RAISE(ABORT,'invalid memory relationship scope') END;
END;
CREATE TRIGGER memory_scope_stable BEFORE UPDATE OF workspace_id,id ON memory
    WHEN new.workspace_id IS NOT old.workspace_id OR new.id<>old.id BEGIN
    SELECT RAISE(ABORT,'memory identity and scope are immutable');
END;
CREATE TABLE operation_journal (
    id TEXT PRIMARY KEY,
    workspace_id INTEGER REFERENCES workspaces ON DELETE SET NULL,
    session_id INTEGER REFERENCES conversations ON DELETE SET NULL,
    operation TEXT NOT NULL,
    state TEXT NOT NULL CHECK(state IN('pending','running','completed','failed','interrupted','cancelled','requires_review')),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    started_at TEXT,
    completed_at TEXT,
    checkpoint_id INTEGER REFERENCES checkpoints ON DELETE SET NULL,
    message_id INTEGER REFERENCES messages ON DELETE SET NULL,
    effect_verified INTEGER NOT NULL DEFAULT 0 CHECK(effect_verified IN(0,1)),
    permission TEXT NOT NULL DEFAULT 'not_applicable',
    result_code TEXT,
    error_code TEXT
);
CREATE INDEX operation_journal_state ON operation_journal(state,created_at);
CREATE INDEX operation_journal_message ON operation_journal(message_id);
INSERT OR IGNORE INTO retired_memory_ids
SELECT DISTINCT CAST((CASE WHEN j.type='object' THEN j.value ELSE '{}' END)->>'id' AS INTEGER) FROM context_runs c,
json_each(CASE WHEN json_valid(c.memory_refs) THEN c.memory_refs ELSE '[]' END) j
WHERE j.type='object' AND json_type(CASE WHEN j.type='object' THEN j.value ELSE '{}' END,'$.id')='integer'
AND NOT EXISTS(SELECT 1 FROM memory m WHERE m.id=CAST((CASE WHEN j.type='object' THEN j.value ELSE '{}' END)->>'id' AS INTEGER));
