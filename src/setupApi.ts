import { Channel, invoke } from "@tauri-apps/api/core";
import type { Provider } from "./api";

export type ExperienceMode = "simple" | "advanced";
export type Experience = { mode: ExperienceMode; step: number; completed: boolean; invitation_dismissed: boolean };
export type SetupModel = {
  id: string; loaded: boolean | null; runtime_id: string | null; advertised_context: number | null; loaded_context: number | null;
  model_bytes: number | null; loaded_bytes: number | null; quantization: string | null; architecture: string | null;
  tools_advertised: boolean | null; recommendation: "comfortable" | "constrained" | "not_recommended" | "unknown";
  explanation: string; estimated_bytes: number | null; recommended_context: number | null;
};
export type SetupProvider = {
  id: Provider; installed: boolean | null; server: "reachable" | "unreachable"; models: SetupModel[];
  model_list_complete: boolean; loaded_list_complete: boolean; management_url: string;
};
export type SetupDependency = {
  id: string; name: string; status: string; detail: string; optional: boolean; source: string | null; license: string | null;
  size_bytes: number | null; sha256: string | null;
};
export type SetupInventory = {
  providers: SetupProvider[];
  hardware: { architecture: string; logical_cpus: number | null; apple_silicon: boolean; macos_major: number | null; physical_bytes: number | null; swap_used_bytes: number | null; pressure: string };
  dependencies: SetupDependency[];
};
export type SetupProgress = { received_bytes: number; total_bytes: number };

export const setupApi = {
  preferences: () => invoke<Experience>("setup_preferences"),
  save: (experience: Experience) => invoke<void>("setup_save", { experience }),
  inventory: () => invoke<SetupInventory>("setup_inventory"),
  installVoice: (sha256: string, onProgress: (progress: SetupProgress) => void) =>
    invoke<void>("setup_install_voice", { sha256, events: new Channel<SetupProgress>(onProgress) }),
  cancelVoice: () => invoke<boolean>("setup_cancel_voice"),
  removeVoice: () => invoke<boolean>("setup_remove_voice"),
};
