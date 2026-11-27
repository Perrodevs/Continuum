CREATE TABLE personality_profiles (
  id TEXT PRIMARY KEY CHECK(length(id) = 36),
  definition TEXT NOT NULL CHECK(json_valid(definition)),
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision > 0)
);
CREATE TABLE personality_preferences (
  slot TEXT PRIMARY KEY,
  workspace_id INTEGER REFERENCES workspaces ON DELETE CASCADE,
  conversation_id INTEGER REFERENCES conversations ON DELETE CASCADE,
  preset TEXT CHECK(preset IN ('engineer','friendly','minimal','futuristic','mentor','@global')),
  custom_id TEXT REFERENCES personality_profiles ON DELETE CASCADE,
  CHECK((preset IS NULL) <> (custom_id IS NULL)),
  CHECK(preset <> '@global' OR conversation_id IS NOT NULL),
  CHECK(
    (slot = 'global' AND workspace_id IS NULL AND conversation_id IS NULL)
    OR (slot = 'project:' || workspace_id AND workspace_id IS NOT NULL AND conversation_id IS NULL)
    OR (slot = 'conversation:' || conversation_id AND conversation_id IS NOT NULL AND workspace_id IS NULL)
  )
);
