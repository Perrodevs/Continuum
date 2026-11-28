import type { ModelConfig, Provider } from "./api";
import type { SetupProvider } from "./setupApi";

export const steps = ["Welcome", "Local model", "Memory", "Finish"] as const;

export function setupStep(step: number) {
  return Number.isInteger(step) ? Math.max(0, Math.min(step, steps.length - 1)) : 0;
}

export function providerReadiness(found: SetupProvider) {
  if (found.server === "unreachable") {
    if (found.installed === true) return "server-offline";
    return found.installed === false ? "app-not-detected" : "installation-unknown";
  }
  if (found.models.length > 0) return "models-found";
  return found.model_list_complete ? "no-models" : "catalog-incomplete";
}

export function modelSelection(
  current: ModelConfig,
  provider: Provider,
  model: string,
  limit: number | null,
): ModelConfig {
  if (current.provider === provider && current.model === model) return current;
  const defaultContext = 4096;
  return {
    provider,
    model,
    endpoint: null,
    context_limit: limit !== null && Number.isSafeInteger(limit) && limit >= 1024
      ? Math.min(defaultContext, limit)
      : defaultContext,
    output_limit: null,
  };
}
