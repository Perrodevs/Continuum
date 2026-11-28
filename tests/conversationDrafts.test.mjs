import assert from "node:assert/strict";
import test from "node:test";
import { readDraft, writeDraft } from "../src/conversationDrafts.ts";

test("keeps independently edited drafts when switching between conversations and modes", () => {
  let drafts = writeDraft({}, "chat", 1, "paper lantern");
  const first = drafts;
  drafts = writeDraft(drafts, "chat", 2, "blue compass");
  drafts = writeDraft(drafts, "agent", 3, "inspect the sample project");
  drafts = writeDraft(drafts, "chat", 1, (text) => `${text} revised`);

  assert.equal(readDraft(drafts, "chat", 1), "paper lantern revised");
  assert.equal(readDraft(drafts, "chat", 2), "blue compass");
  assert.equal(readDraft(drafts, "agent", 3), "inspect the sample project");
  assert.equal(readDraft(drafts, "chat", 3), "");
  assert.equal(readDraft(first, "chat", 1), "paper lantern");
});

test("new chat clears only the unsaved composer and deletion clears only its conversation", () => {
  let drafts = writeDraft({}, "chat", 1, "saved conversation draft");
  drafts = writeDraft(drafts, "chat", 2, "another saved conversation draft");
  drafts = writeDraft(drafts, "chat", null, "unsaved composer");
  drafts = writeDraft(drafts, "agent", null, "unsaved plan");
  drafts = writeDraft(drafts, "chat", null, "");

  assert.equal(readDraft(drafts, "chat", null), "");
  assert.equal(readDraft(drafts, "chat", 1), "saved conversation draft");
  assert.equal(readDraft(drafts, "agent", null), "unsaved plan");

  drafts = writeDraft(drafts, "chat", 1, "");
  assert.equal(readDraft(drafts, "chat", 1), "");
  assert.equal(readDraft(drafts, "chat", 2), "another saved conversation draft");
});

test("retry restores the submitted text only in its destination and preserves edits made meanwhile", () => {
  let drafts = writeDraft({}, "chat", null, "different unsent message");
  drafts = writeDraft(drafts, "chat", 4, (text) => text || "first failed message");
  assert.equal(readDraft(drafts, "chat", 4), "first failed message");
  assert.equal(readDraft(drafts, "chat", null), "different unsent message");

  drafts = writeDraft(drafts, "chat", 4, "newer edit");
  const unchanged = writeDraft(drafts, "chat", 4, (text) => text || "first failed message");
  assert.equal(readDraft(unchanged, "chat", 4), "newer edit");
  assert.equal(unchanged, drafts);
});
