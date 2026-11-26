import test from "node:test";
import { strict as assert } from "node:assert";
import { storageLabel, tokenLabel } from "../src/integrityView.ts";

test("distinguishes storage check failure from logical inconsistencies", () => {
  assert.equal(storageLabel(null), "Awaiting check");
  assert.equal(storageLabel({ sqlite_ok: false }), "Storage check failed");
  assert.equal(storageLabel({ sqlite_ok: true, cross_scope_links: 1 }), "Review inconsistencies");
  assert.equal(storageLabel({ sqlite_ok: true, schema_ok: true }), "Check passed");
});

test("model counting labels preserve template and fallback limitations", () => {
  assert.equal(tokenLabel(), "Estimated");
  assert.match(tokenLabel("model_specific"), /estimated formatting/);
  assert.match(tokenLabel("mixed"), /fallback/);
});
