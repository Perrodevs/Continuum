import test from "node:test";
import assert from "node:assert/strict";
import { goalControls } from "../src/goalState.ts";

test("Goal controls require fresh resume after an interruption", () => {
  assert.deepEqual(goalControls("interrupted", false, false, false), {
    canRun: false, canPause: false, canResume: true, canCancel: true, canVerify: false,
  });
  assert.equal(goalControls("completed", false, false, false).canCancel, false);
});

test("Tester waits for mandatory evidence and verification waits for all four handoffs", () => {
  assert.equal(goalControls("ready", true, true, false).canRun, false);
  assert.equal(goalControls("ready", true, true, true).canRun, true);
  assert.equal(goalControls("ready", false, true, false).canVerify, false);
  assert.equal(goalControls("awaiting_review", false, true, true).canVerify, true);
});
