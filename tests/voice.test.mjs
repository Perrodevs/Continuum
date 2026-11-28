import assert from "node:assert/strict";
import test from "node:test";
import { effectiveVoice, inputDeviceName, recordingBlock, voiceFeedback, voiceMeter } from "../src/voiceView.ts";

const device = { id: "fixture", name: "Synthetic input", is_default: true };
const available = { recognition: "ready_to_verify", detail: null, permission: "undetermined", speech_level: 0.036, devices: [device], voices: [] };
const config = { enabled: true, language: "es", voice: null, input_device: null, personalities: {} };

test("Voice Mode blocks recording before asking for the microphone when the model or device is missing", () => {
  assert.equal(recordingBlock(available, config), null);
  assert.match(recordingBlock({ ...available, recognition: "model_missing" }, config), /Whisper Base/);
  assert.match(recordingBlock({ ...available, devices: [] }, config), /microphone is unavailable/);
  assert.match(recordingBlock(available, { ...config, input_device: "disconnected" }), /microphone is unavailable/);
  assert.match(recordingBlock({ ...available, permission: "denied" }, config), /Privacy & Security/);
  assert.match(recordingBlock({ ...available, permission: "restricted" }, config), /restricts microphone/);
  assert.match(recordingBlock(available, { ...config, enabled: false }), /Enable Voice Engine/);
  assert.match(recordingBlock(available, null), /Checking audio/);
});

test("the meter displays measured signal and uses the backend's guide", () => {
  assert.deepEqual(voiceMeter(0, available.speech_level), { fill: 0, guide: 0.6, atGuide: false });
  const quiet = voiceMeter(0.01, available.speech_level);
  assert.ok(quiet.fill > 0 && quiet.fill < quiet.guide && !quiet.atGuide);
  const atGuide = voiceMeter(available.speech_level, available.speech_level);
  assert.equal(atGuide.fill, atGuide.guide);
  assert.ok(atGuide.atGuide);
  assert.ok(voiceMeter(0.09, available.speech_level).fill > atGuide.fill);
  assert.deepEqual(voiceMeter(Number.NaN, undefined), { fill: 0, guide: null, atGuide: false });
});

test("the active input label preserves explicit device selection and reports missing devices", () => {
  const inventory = { ...available, devices: [device, { id: "alternate", name: "Alternate input", is_default: false }] };
  assert.equal(inputDeviceName(inventory, null), device.name);
  assert.equal(inputDeviceName(inventory, "alternate"), "Alternate input");
  assert.equal(inputDeviceName(inventory, "removed"), "Selected input unavailable");
  assert.equal(inputDeviceName(null, null), "System input");
});

test("Voice gives different guidance for permission, missing samples, low signal and recognition errors", () => {
  assert.equal(voiceFeedback("Microphone access was denied.").title, "Microphone access");
  assert.ok(voiceFeedback("The microphone delivered no audio samples.").settings);
  const low = voiceFeedback("The microphone signal was too low to detect speech.");
  assert.equal(low.title, "Input level too low");
  assert.match(low.message, /speech guide/);
  assert.equal(voiceFeedback("The recording was too short to transcribe.").title, "Recording too short");
  assert.equal(voiceFeedback("Offline recognition timed out.").title, "Couldn’t transcribe");
});

test("Explicit voice wins over personality and recognition language", () => {
  const custom = { ...config, personalities: { mentor: { voice: "english", rate: 1 } } };
  assert.match(effectiveVoice(config, null), /Monica/);
  assert.equal(effectiveVoice(custom, "mentor"), "english");
  assert.equal(effectiveVoice({ ...custom, voice: "explicit" }, "mentor"), "explicit");
});
