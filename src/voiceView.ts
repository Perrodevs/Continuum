import type { Inventory, Phase, VoiceSettings } from "./voiceApi";

export const phaseLabels: Record<Phase, string> = {
  idle: "Idle", requesting_permission: "Waiting for microphone permission", listening: "Recording",
  transcribing: "Transcribing locally", thinking: "Thinking", speaking: "Speaking",
  interrupted: "Interrupted", error: "Voice operation failed",
};

export function recordingBlock(inventory: Inventory | null, settings: VoiceSettings | null): string | null {
  if (!settings?.enabled) return "Enable Voice Engine in Voice Settings.";
  if (!inventory) return "Checking audio availability…";
  if (inventory.detail) return inventory.detail;
  if (inventory.permission === "denied") return "Microphone access was denied. Review System Settings → Privacy & Security → Microphone.";
  if (inventory.permission === "restricted") return "macOS restricts microphone access on this device.";
  if (inventory.recognition === "runtime_missing") return "The supported whisper.cpp CLI is missing.";
  if (inventory.recognition === "model_missing") return "The multilingual Whisper Base model is missing.";
  if (!inventory.devices.length || (settings.input_device && !inventory.devices.some((device) => device.id === settings.input_device))) {
    return "The selected microphone is unavailable.";
  }
  return null;
}

export function effectiveVoice(settings: VoiceSettings, profile: string | null) {
  const selected = profile ? settings.personalities[profile] : undefined;
  return settings.voice ?? selected?.voice
    ?? (settings.language === "es" ? "com.apple.voice.compact.es-ES.Monica" : "com.apple.voice.compact.en-US.Samantha");
}
