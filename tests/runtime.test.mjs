import test from "node:test";
import { strict as assert } from "node:assert";
import { canCancelCommand, terminalLabel, profileLabel, mayReviewReport, mayApproveCommand } from "../src/runtimeView.ts";

test("Terminal separates loading and server errors from missing runtime setup", () => {
  assert.equal(terminalLabel([]), "Checking runtime");
  assert.equal(terminalLabel([], undefined, true), "Status unavailable");
  assert.equal(terminalLabel([], false), "Setup required");
  assert.equal(terminalLabel([], true), "Alpine offline");
});

test("shows an active execution even if a status probe failed", () => {
  assert.equal(terminalLabel(["failed", "stopping"], undefined, true), "stopping");
  for (const state of ["preparing", "starting", "running", "stopping"]) {
    assert.equal(canCancelCommand(state), true);
  }
  for (const state of ["approved", "completed", "timed_out", "interrupted"]) {
    assert.equal(canCancelCommand(state), false);
  }
});

test("report review requires a settled execution and verified cleanup", () => {
  assert.equal(mayReviewReport("completed", "verified"), true);
  assert.equal(mayReviewReport("failed", "verified"), true);
  assert.equal(mayReviewReport("completed", "uncertain"), false);
  assert.equal(mayReviewReport("interrupted", "verified"), false);
  assert.equal(mayReviewReport("running", "pending"), false);
});

test("profile disablement and Act approval gates dominate UI readiness", () => {
  assert.equal(profileLabel(false, true), "Disabled");
  assert.equal(profileLabel(true, false), "Unavailable");
  assert.equal(profileLabel(true, true), "Integrity verified");
  assert.equal(mayApproveCommand(true, false, false), true);
  assert.equal(mayApproveCommand(false, false, false), false);
  assert.equal(mayApproveCommand(true, true, false), false);
  assert.equal(mayApproveCommand(true, false, true), false);
});
