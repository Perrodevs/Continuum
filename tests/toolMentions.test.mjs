import test from "node:test";
import assert from "node:assert/strict";
import { activeMention, insertMention, mentionedIds } from "../src/toolMentions.ts";

test("opens a tool mention at the cursor without treating an email as a tool", () => {
  assert.deepEqual(activeMention("Run @memo next", 9), { query: "memo", start: 4, end: 9 });
  assert.equal(activeMention("contact@example", 15), null);
});

test("replaces just the edited mention and preserves multiple stable identifiers", () => {
  const result = insertMention("Check @list_old then @reference:counter_read", 11, "builtin:list_directory");
  assert.equal(result.text, "Check @builtin:list_directory then @reference:counter_read");
  assert.deepEqual(mentionedIds(result.text), ["builtin:list_directory", "reference:counter_read"]);
});
