import test from "node:test";
import assert from "node:assert/strict";
import { modelSelection, setupStep } from "../src/setupWizardFlow.ts";

test("wizard resumes a saved step and bounds malformed progress", () => {
  assert.equal(setupStep(2), 2);
  assert.equal(setupStep(-1), 0);
  assert.equal(setupStep(200), 3);
  assert.equal(setupStep(1.5), 0);
});

test("wizard preserves the configuration of an unchanged model", () => {
  const saved = { provider: "compatible", model: "fixture", context_limit: 8192,
    endpoint: "http://127.0.0.1:1234/v1", output_limit: 1024 };
  assert.deepEqual(modelSelection(saved, "compatible", "fixture", null), saved);
});

test("model changes use a conservative capacity and clear provider-specific settings", () => {
  const saved = { provider: "compatible", model: "fixture", context_limit: 8192,
    endpoint: "http://127.0.0.1:1234/v1", output_limit: 1024 };
  assert.deepEqual(modelSelection(saved, "ollama", "small", 2048), {
    provider: "ollama", model: "small", context_limit: 2048, endpoint: null, output_limit: null,
  });
  assert.equal(modelSelection(saved, "ollama", "unknown", null).context_limit, 4096);
});
