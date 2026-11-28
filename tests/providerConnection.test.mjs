import assert from "node:assert/strict";
import test from "node:test";
import { createProviderProbe } from "../src/providerConnection.ts";

test("the next check reflects a disconnect and reconnect with a new timestamp", async () => {
  const events = [];
  let now = 100;
  let models = ["fixture-model"];
  const probe = createProviderProbe(async () => {
    if (models === null) throw Error("fixture stopped");
    return models;
  }, (status) => events.push(status), () => now);

  await probe.check();
  now = 200;
  models = null;
  await assert.rejects(probe.check(), /fixture stopped/);
  assert.deepEqual(events.at(-2), { state: "checking", checkedAt: 100 });
  assert.deepEqual(events.at(-1), { state: "offline", checkedAt: 200 });

  now = 300;
  models = [];
  await probe.check();
  assert.deepEqual(events.at(-1), { state: "online", checkedAt: 300, models: [] });
});

test("coalesces focus and manual checks and ignores a response from a disposed endpoint", async () => {
  const events = [];
  let finish;
  let calls = 0;
  const probe = createProviderProbe(() => {
    calls += 1;
    return new Promise((resolve) => { finish = resolve; });
  }, (status) => events.push(status));
  const request = probe.check();
  assert.equal(probe.check(), request);
  await Promise.resolve();
  assert.equal(calls, 1);
  probe.dispose();
  finish(["stale-model"]);
  await request;
  assert.deepEqual(events, [{ state: "checking", checkedAt: null }]);
});
