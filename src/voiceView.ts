import type { Inventory, Phase, VoiceSettings } from "./voiceApi";

export const phaseLabels: Record<Phase, string> = {
  idle: "Idle", requesting_permission: "Waiting for microphone permission", listening: "Recording",
  transcribing: "Transcribing locally", thinking: "Thinking", speaking: "Speaking",
  interrupted: "Interrupted", error: "Voice operation failed",
};

export const permissionLabels: Record<Inventory["permission"], string> = {
  authorized: "Allowed", undetermined: "Not requested", denied: "Denied", restricted: "Restricted", unavailable: "Unavailable",
};

export function inputDeviceName(inventory: Inventory | null, selected: string | null | undefined) {
  if (!selected) return inventory?.devices.find(device => device.is_default)?.name ?? "System input";
  return inventory?.devices.find(device => device.id === selected)?.name ?? "Selected input unavailable";
}

export function recordingBlock(inventory: Inventory | null, settings: VoiceSettings | null): string | null {
  if (!settings) return "Checking audio availability…";
  if (!settings.enabled) return "Enable Voice Engine in Voice Settings.";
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

export function voiceFeedback(message: string) {
  if (/microphone (permission|access)|restricts microphone/i.test(message)) {
    return { title: "Microphone access", message, settings: false };
  }
  if (/signal was too low|no speech was detected/i.test(message)) {
    return {
      title: "Input level too low",
      message: "Move closer or speak more clearly. Try to reach the speech guide while recording.",
      settings: false,
    };
  }
  if (/recording was too short/i.test(message)) {
    return { title: "Recording too short", message: "Wait for Recording, then speak for a moment before stopping.", settings: false };
  }
  if (/microphone (delivered no audio|disconnected|stopped producing)|selected microphone is unavailable|capture disconnected/i.test(message)) {
    return { title: "Microphone input unavailable", message, settings: true };
  }
  if (/whisper|voice engine in voice settings/i.test(message)) {
    return { title: "Voice setup required", message, settings: true };
  }
  if (/offline recognition|recognition (input|output) pipe|no usable (speech|audio)|transcript encoding/i.test(message)) {
    return { title: "Couldn’t transcribe", message, settings: false };
  }
  return { title: "Voice unavailable", message, settings: false };
}

// Scale relative to the backend's speech guide so quiet but real input is still visible.
export function voiceMeter(level: number, guide: number | undefined) {
  const input = Number.isFinite(level) ? Math.max(0, Math.min(1, level)) : 0;
  if (!guide || !Number.isFinite(guide) || guide < 0 || guide > 1) {
    return { fill: input, guide: null, atGuide: false };
  }
  const position = input === 0 ? 0 : Math.min(1, Math.max(0, (20 * Math.log10(input / guide) + 36) / 60));
  return { fill: position, guide: 0.6, atGuide: input >= guide };
}

export function effectiveVoice(settings: VoiceSettings, profile: string | null) {
  const selected = profile ? settings.personalities[profile] : undefined;
  return settings.voice ?? selected?.voice
    ?? (settings.language === "es" ? "com.apple.voice.compact.es-ES.Monica" : "com.apple.voice.compact.en-US.Samantha");
}
