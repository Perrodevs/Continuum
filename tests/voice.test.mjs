import assert from "node:assert/strict";
import test from "node:test";
import { effectiveVoice, recordingBlock } from "../src/voiceView.ts";

const device = { id: "fixture", name: "Synthetic input" };
const available = { recognition: "ready_to_verify", detail: null, permission: "undetermined", devices: [device], voices: [] };
const config = { enabled: true, language: "es", voice: null, input_device: null, personalities: {} };

test("Voice Mode blocks recording before asking for the microphone when the model or device is missing", () => {
  assert.equal(recordingBlock(available, config), null);
  assert.match(recordingBlock({ ...available, recognition: "model_missing" }, config), /Whisper Base/);
  assert.match(recordingBlock({ ...available, devices: [] }, config), /microphone is unavailable/);
  assert.match(recordingBlock(available, { ...config, input_device: "disconnected" }), /microphone is unavailable/);
  assert.match(recordingBlock({ ...available, permission: "denied" }, config), /Privacy & Security/);
  assert.match(recordingBlock({ ...available, permission: "restricted" }, config), /restricts microphone/);
  assert.match(recordingBlock(available, { ...config, enabled: false }), /Enable Voice Engine/);
});

test("Explicit voice wins over personality and recognition language", () => {
  const custom = { ...config, personalities: { mentor: { voice: "english", rate: 1 } } };
  assert.match(effectiveVoice(config, null), /Monica/);
  assert.equal(effectiveVoice(custom, "mentor"), "english");
  assert.equal(effectiveVoice({ ...custom, voice: "explicit" }, "mentor"), "explicit");
});
