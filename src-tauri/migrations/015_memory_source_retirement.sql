CREATE TABLE forgotten_memory_sources (
    message_id INTEGER PRIMARY KEY REFERENCES messages(id) ON DELETE CASCADE
);
CREATE TRIGGER memory_forget_sources BEFORE DELETE ON memory BEGIN
    INSERT OR IGNORE INTO forgotten_memory_sources(message_id)
        SELECT message_id FROM memory_receipts
        WHERE memory_id=OLD.id AND message_id IS NOT NULL;
END;
