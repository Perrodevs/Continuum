import { Channel, invoke } from "@tauri-apps/api/core";

export type Language = "en" | "es";
export type VoicePreference = { voice: string | null; rate: number | null };
export type VoiceSettings = {
  enabled: boolean; input_device: string | null; language: Language; voice: string | null;
  rate: number | null; volume: number; pitch: number; push_to_talk: boolean;
  auto_submit: boolean; auto_play: boolean; vad: boolean; vad_silence_ms: number;
  personalities: Record<string, VoicePreference>;
};
export type Inventory = {
  permission: "authorized" | "undetermined" | "denied" | "restricted" | "unavailable";
  recognition: "runtime_missing" | "model_missing" | "ready_to_verify";
  speech_level: number;
  detail: string | null; devices: { id: string; name: string; is_default: boolean }[];
  voices: { id: string; name: string; language: string }[];
};
export type Phase = "idle" | "requesting_permission" | "listening" | "transcribing" | "thinking" | "speaking" | "interrupted" | "error";
export type VoiceEvent = { type: "state"; phase: Exclude<Phase, "thinking"> }
  | { type: "input_level"; level: number } | { type: "output_level"; level: number | null };
export type Transcript = { text: string; audio_ms: number; recognition_ms: number };
export type VoiceSend = { signal: AbortSignal; started: () => void; completed: (id: number | null) => void };

let nextRequest = 0;
export const voiceRequest = () => ++nextRequest;

export const voiceApi = {
  settings: () => invoke<VoiceSettings>("voice_settings"),
  inventory: () => invoke<Inventory>("voice_inventory"),
  save: (config: VoiceSettings) => invoke<void>("voice_save", { config }),
  record: (id: number, receive: (event: VoiceEvent) => void) =>
    invoke<Transcript | null>("voice_record", { id, events: new Channel(receive) }),
  speak: (id: number, response: number | null, profile: string | null, receive: (event: VoiceEvent) => void) =>
    invoke<boolean>("voice_speak", { id, preview: response === null, response, profile, events: new Channel(receive) }),
  stop: (id: number, cancel: boolean) => invoke<void>("voice_stop", { id, cancel }),
};
