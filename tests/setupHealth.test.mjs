import assert from "node:assert/strict";
import test from "node:test";
import { modelReading, storageReading } from "../src/setupHealthView.ts";

const provider = { server: "reachable", model_list_complete: true, loaded_list_complete: true, models: [
  { id: "working-model", runtime_id: "provider/runtime-identifier", loaded: true },
  { id: "idle-model", loaded: false },
  { id: "unknown-model", loaded: null },
] };

test("only reports a model missing when the list is complete", () => {
  assert.equal(modelReading("candidate", { ...provider, model_list_complete: false }).label, "Model not verified");
  assert.equal(modelReading("candidate", { ...provider, server: "unreachable" }).status, "unknown");
  assert.equal(modelReading("candidate", provider).label, "Model missing");
  assert.equal(modelReading("candidate", undefined, true).label, "Listed by provider");
  assert.equal(modelReading("working-model", provider).label, "Loaded");
  assert.equal(modelReading("provider/runtime-identifier", provider).label, "Loaded");
  assert.equal(modelReading("idle-model", provider).label, "Installed");
  assert.match(modelReading("idle-model", { ...provider, loaded_list_complete: false }).detail, /loaded state is unknown/);
  assert.equal(modelReading("unknown-model", provider).label, "Listed by provider");
});

test("distinguishes a database that opens from one with verified integrity", () => {
  const open = { available: true, backup_count: 0 };
  assert.equal(storageReading(open, null, "Awaiting check").status, "unknown");
  assert.equal(storageReading({ ...open, available: false }, { sqlite_ok: true }, "Check passed").status, "blocked");
  assert.equal(storageReading(open, { sqlite_ok: false }, "Storage check failed").status, "action");
  assert.equal(storageReading(open, { sqlite_ok: true }, "Check passed").status, "ready");
});
