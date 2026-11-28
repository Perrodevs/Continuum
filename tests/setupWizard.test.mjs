import test from "node:test";
import assert from "node:assert/strict";
import { modelSelection, providerReadiness, setupStep } from "../src/setupWizardFlow.ts";

test("wizard resumes a saved step and bounds malformed progress", () => {
  assert.equal(setupStep(2), 2);
  assert.equal(setupStep(-1), 0);
  assert.equal(setupStep(200), 3);
  assert.equal(setupStep(1.5), 0);
});

test("setup distinguishes an offline app, an absent app, and unknown installation", () => {
  const offline = { server: "unreachable", model_list_complete: false, models: [] };
  assert.equal(providerReadiness({ ...offline, installed: true }), "server-offline");
  assert.equal(providerReadiness({ ...offline, installed: false }), "app-not-detected");
  assert.equal(providerReadiness({ ...offline, installed: null }), "installation-unknown");
});

test("only a complete online catalog can establish that there are no models", () => {
  const online = { installed: false, server: "reachable", model_list_complete: false, models: [] };
  assert.equal(providerReadiness(online), "catalog-incomplete");
  assert.equal(providerReadiness({ ...online, model_list_complete: true }), "no-models");
  assert.equal(providerReadiness({ ...online, models: [{ id: "fixture" }] }), "models-found");
});

test("Ventura gets provider requirements and can still use an existing connection", () => {
  for (const id of ["lm_studio", "ollama"]) {
    const offline = { id, server: "unreachable", installed: false, model_list_complete: false, models: [] };
    assert.equal(providerReadiness(offline, 13), "download-requires-newer-macos");
    assert.equal(providerReadiness({ ...offline, installed: null }, 13), "download-requires-newer-macos");
    assert.equal(providerReadiness({ ...offline, installed: true }, 13), "server-offline");
    assert.equal(providerReadiness({ ...offline, server: "reachable", models: [{ id: "existing" }] }, 13), "models-found");
    assert.equal(providerReadiness(offline, 14), "app-not-detected");
    assert.equal(providerReadiness(offline, null), "app-not-detected");
  }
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
