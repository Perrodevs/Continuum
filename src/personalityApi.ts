import { Channel, invoke } from "@tauri-apps/api/core";
import type { ModelConfig } from "./api";

export type Scope = { kind: "global" } | { kind: "project" | "conversation"; id: number };
export type Traits = { technical: number; warmth: number; verbosity: number; formality: number; humor: number; emoji: number; proactivity: number; explanation: number };
export type Definition = {
  version: 1; name: string; description: string; instructions: string; traits: Traits;
  language: string | null; formatting: "adaptive" | "plain" | "bullets" | "step_by_step";
};
export type Profile = { id: string; revision: number; builtin: boolean; icon: string; example: string; definition: Definition };
export type Selection = { profile: Profile; scope: Scope; force_global: boolean };
export type PreviewEvent = { type: "queued" }
  | { type: "started"; personality_tokens: number; estimated_input: number; context: number; composition_us: number }
  | { type: "text"; text: string };
export type PreviewReceipt = { status: "complete" | "cancelled"; duration_ms: number; input_tokens: number | null; output_tokens: number | null };

export const personalityApi = {
  list: () => invoke<Profile[]>("personality_profiles"),
  effective: (scope: Scope) => invoke<Selection>("personality_effective", { scope }),
  select: (scope: Scope, id: string | null) => invoke<void>("personality_select", { scope, id }),
  save: (definition: Definition, existing?: Profile) => invoke<Profile>("personality_save", {
    definition, id: existing?.id ?? null, revision: existing?.revision ?? null,
  }),
  delete: (profile: Profile) => invoke<void>("personality_delete", { id: profile.id, revision: profile.revision }),
  import: (json: string) => invoke<Profile>("personality_import", { json }),
  export: (id: string) => invoke<boolean>("personality_export", { id }),
  preview: (id: number, definition: Definition, prompt: string, config: ModelConfig, receive: (event: PreviewEvent) => void) => {
    const events = new Channel<PreviewEvent>(receive);
    return invoke<PreviewReceipt>("personality_live_preview", { request: { id, definition, prompt, config }, events });
  },
  cancel: (id: number) => invoke<void>("personality_cancel_preview", { id }),
};
