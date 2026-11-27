import assert from "node:assert/strict";
import test from "node:test";
import { describeProgress } from "../src/personalityPresentation.ts";

test("communication preferences preserve authoritative failure and interruption states", () => {
  const minimal = { traits: { warmth: 30, verbosity: 10 } };
  const friendly = { traits: { warmth: 90, verbosity: 56 } };
  assert.equal(describeProgress("failed", "Goal", minimal), "failed");
  assert.match(describeProgress("failed", "Plan", friendly), /^Plan failed\./);
  assert.match(describeProgress("interrupted", "Goal", friendly), /^Goal interrupted\./);
  assert.equal(describeProgress("awaiting_approval", "Plan", friendly), "awaiting approval");
  assert.equal(describeProgress("partially_verified", "Goal", friendly), "partially verified");
});
