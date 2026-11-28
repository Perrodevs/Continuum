import type { ModelConfig, Provider } from "./api";

export const steps = ["Welcome", "Local model", "Optional features", "Finish"] as const;

export function setupStep(step: number) {
  return Number.isInteger(step) ? Math.max(0, Math.min(step, steps.length - 1)) : 0;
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
