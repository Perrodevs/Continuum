import { test } from "node:test";
import assert from "node:assert/strict";
import { agentPresence, createPresenceStore, runtimePresence, voicePresence } from "../src/presenceState.ts";

test("presence follows established lifecycle events without promoting preparatory controls", () => {
  assert.equal(voicePresence("requesting_permission"), "idle");
  assert.equal(voicePresence("listening"), "listening");
  assert.equal(agentPresence("planning"), "thinking");
  assert.equal(agentPresence("awaiting_approval", [{ state: "pending" }]), "awaiting_approval");
  assert.equal(agentPresence("awaiting_approval", [{ state: "approved" }]), "idle");
  assert.equal(agentPresence("executing"), "executing");
  assert.equal(runtimePresence("approved"), "idle");
  assert.equal(runtimePresence("running"), "executing");
  assert.equal(runtimePresence("interrupted"), "interrupted");
  assert.equal(runtimePresence("timed_out"), "error");
  assert.equal(runtimePresence("completed"), "idle");
});

test("only the current voice listening lease accepts bounded microphone amplitude", () => {
  const store = createPresenceStore();
  const chat = store.begin("chat", 4);
  chat.update("thinking");
  chat.update("listening");
  chat.inputLevel(.8);
  assert.equal(store.snapshot().state, "thinking");
  assert.equal(store.snapshot().microphone, 0);
  const oldVoice = store.begin("voice", 4);
  oldVoice.inputLevel(.7);
  oldVoice.update("listening");
  assert.equal(store.snapshot().microphone, 0);
  oldVoice.inputLevel(.7);
  assert.equal(store.snapshot().microphone, .7);
  oldVoice.inputLevel(Infinity);
  assert.equal(store.snapshot().microphone, .7);
  assert.equal(store.snapshot(9).microphone, 0);
  const voice = store.begin("voice", 9);
  oldVoice.clear();
  oldVoice.update("listening");
  oldVoice.inputLevel(1);
  assert.equal(store.snapshot(4).state, "thinking");
  voice.update("listening");
  voice.inputLevel(8);
  assert.equal(store.snapshot(9).microphone, 1);
  voice.update("transcribing");
  voice.inputLevel(.8);
  assert.equal(store.snapshot(9).microphone, 0);
  voice.update("speaking");
  assert.equal(store.snapshot(9).microphone, 0);
});

test("active operations take precedence over waiting and cleared events cannot come back", () => {
  const store = createPresenceStore();
  const agent = store.begin("approval", 1);
  agent.update("executing");
  assert.equal(store.snapshot().state, "idle");
  const voice = store.begin("voice", 1);
  const chat = store.begin("chat", 2);
  agent.update("awaiting_approval");
  assert.equal(store.snapshot(1).state, "awaiting_approval");
  voice.update("interrupted");
  chat.update("responding");
  assert.equal(store.snapshot().state, "responding");
  assert.equal(store.snapshot(1).state, "interrupted");
  chat.clear();
  chat.update("thinking");
  assert.equal(store.snapshot(2).state, "idle");
  voice.clear();
  assert.equal(store.snapshot().state, "awaiting_approval");
  agent.clear();
  assert.equal(store.snapshot().state, "idle");
});

test("subscribers see meaningful changes and snapshot identity stays stable otherwise", () => {
  const store = createPresenceStore();
  let notifications = 0;
  const unsubscribe = store.subscribe(() => { notifications += 1; });
  const activity = store.begin("voice", null);
  assert.equal(notifications, 0);
  activity.update("listening");
  const snapshot = store.snapshot(null);
  activity.update("listening");
  activity.inputLevel(NaN);
  assert.equal(store.snapshot(null), snapshot);
  assert.equal(notifications, 1);
  activity.inputLevel(.4);
  assert.equal(notifications, 2);
  unsubscribe();
  activity.clear();
  assert.equal(notifications, 2);
});


test("a timed outcome stops covering a pending approval without clearing a later lease", async () => {
  const store = createPresenceStore(8);
  store.begin("approval", 7).update("awaiting_approval");
  const early = store.begin("runtime", 7);
  early.update("error");
  assert.equal(store.snapshot(7).state, "error");
  const current = store.begin("runtime", 7);
  current.update("executing");
  await new Promise((resolve) => setTimeout(resolve, 22));
  assert.equal(store.snapshot(7).state, "executing");
  current.update("interrupted");
  await new Promise((resolve) => setTimeout(resolve, 22));
  assert.equal(store.snapshot(7).state, "awaiting_approval");
});
