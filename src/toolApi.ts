import { invoke } from "@tauri-apps/api/core";

export type Tool = {
  id: string;
  provider: string;
  provider_name: string;
  name: string;
  label: string;
  description: string;
  version: string;
  effect: string;
  capability: string;
  permission: string;
  timeout_seconds: number;
  cancellable: boolean;
  schema: Record<string, unknown> | null;
  result: string;
};
export type Integration = {
  id: string; name: string; endpoint: string | null; enabled: boolean; status: string;
  protocol: string | null; tool_count: number; discovery_ms: number | null; error: string | null;
};
export type Choice = { id: string; label: string; reason: string };
export type Selection = { intent: string; tools: Choice[]; unavailable: string[]; registry_size: number; selection_us: number; schema_tokens_estimate: number };
export type Proposal = {
  id: string; digest: string; deadline_seconds: number; tool: Tool;
  endpoint: string | null; arguments: unknown; schema_tokens_estimate: number;
};
export type ToolOutput = { status: string; untrusted_text: string | null; truncated: boolean; duration_ms: number; error: string | null };
export type ToolHistory = {
  selection: { intent: string; selection_us: number; details: { tools: Choice[]; unavailable: string[] } } | null;
  activities: { id: string; provider: string; tool: string; digest: string; state: string; argument_bytes: number;
    duration_ms: number | null; result_bytes: number | null; error: string | null; checkpoint: number | null; created_at: string }[];
};

export const tools = {
  integrations: () => invoke<Integration[]>("tool_integrations"),
  catalog: (session: number | null) => invoke<Tool[]>("tool_catalog", { session }),
  schema: (session: number|null, id: string) => invoke<unknown>("tool_schema", { session, id }),
  add: (name: string, endpoint: string) => invoke<string>("tool_add_integration", { name, endpoint }),
  connect: (id: string, action: string) => invoke<void>("tool_integration_control", { id, action }),
  select: (session: number | null, text: string) => invoke<Selection>("tool_select", { session, text, limit: 4 }),
  propose: (session: number, tool: string, args: unknown) => invoke<Proposal>("tool_propose", { session, tool, arguments: args }),
  approve: (proposal: Proposal) => invoke<ToolOutput>("tool_approve_and_run", { id: proposal.id, digest: proposal.digest, arguments: proposal.arguments }),
  deny: (id: string) => invoke<void>("tool_deny", { id }),
  cancel: (id: string) => invoke<void>("tool_cancel", { id }),
  history: (session: number) => invoke<ToolHistory>("tool_history", { session }),
};
