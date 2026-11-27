import { invoke } from "@tauri-apps/api/core";
import type { ModelConfig, Provider } from "./api";

export const roles = ["architect", "developer", "tester", "reviewer"] as const;
export type Role = typeof roles[number];
export type LocalModel = {
  id: string; provider: Provider; loaded: boolean; runtime_id: string | null;
  advertised_context: number | null; loaded_context: number | null; model_bytes: number | null;
  loaded_bytes: number | null; tools_advertised: boolean | null;
  format?: string | null; quantization?: string | null; architecture?: string | null;
  accepted_contracts: number; last_inference_ms: number | null;
};
export type Resources = { physical_bytes: number | null; swap_used_bytes: number | null; pressure: "normal" | "warning" | "critical" | "unknown"; inference_limit: number };
export type Limits = { tasks: number; steps: number; requests: number; corrections: number; duration_seconds: number; tokens: number };
export type Draft = { objective: string; criteria: string[]; files: string[]; default_model: ModelConfig; requires_agent_verification: boolean; role_models: { role: Role; model: ModelConfig; fallback: boolean }[]; limits: Limits };
export type Step = {
  id: number; role: Role; state: string; receipt: string; error: string | null;
  handoff: { summary: string; plan?: string[]; change_proposals?: string[]; verification_steps?: string[]; findings?: string[]; recommendation?: string } | null;
  details: {
    route: { config: ModelConfig; task: string; reason: string; capacity_verified_by_provider: boolean; capability?: { tier:number; minimum_context:number; independent_verification:boolean; observed_contracts:number } };
    queue_ms: number;
    context_assembly_us?: number;
    inference_ms?: number;
    first_content_ms?: number | null;
    context: { window: number; output_reserved: number; estimated_input: number; count_kind: string };
    input_reported?: number; output_reported?: number;
    resources: Resources;
  } | null;
};
export type Goal = {
  id: number; state: string; checkpoint: number | null; linked_run: number | null; verification_required: boolean; error: string | null;
  requests: number; tokens_reserved: number; created: number; steps: Step[];
  definition: { draft: Draft; sources: { path: string; hash: string }[] };
};

export const goals = {
  inventory: () => invoke<{models:LocalModel[];unavailable:string[]}>("intelligence_models"),
  resources: () => invoke<Resources>("intelligence_resources"),
  latest: (session:number) => invoke<Goal|null>("goal_latest",{session}),
  create: (session:number,draft:Draft) => invoke<number>("goal_create",{session,draft}),
  advance: (id:number) => invoke<void>("goal_advance",{id}),
  control: (id:number,action:"pause"|"resume"|"cancel") => invoke<void>("goal_control",{id,action}),
  link: (id:number,run:number) => invoke<void>("goal_link_run",{id,run}),
  finalize: (id:number,reviewed:boolean) => invoke<void>("goal_finalize",{id,reviewed}),
};
