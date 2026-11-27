import test from "node:test";
import assert from "node:assert/strict";
import { allocatedPlanTokens, contextLabel } from "../src/planningView.ts";

test("keeps conversation indicators separate from the Agent plan allocation", () => {
  assert.equal(contextLabel(false), "Chat context");
  assert.equal(contextLabel(true), "Agent conversation context");
  assert.equal(allocatedPlanTokens({ estimated_input: 3700, output_reserved: 2048, safety_margin: 256 }), 6004);
});
