ALTER TABLE checkpoints ADD COLUMN snapshot TEXT;
ALTER TABLE messages ADD COLUMN reply_to INTEGER REFERENCES messages ON DELETE SET NULL;
CREATE INDEX message_replies ON messages(reply_to, id);
