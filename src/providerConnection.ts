export type ProviderConnection = {
  state: "unchecked" | "checking" | "online" | "offline";
  checkedAt: number | null;
  models?: readonly string[];
};

export function createProviderProbe(
  discover: () => Promise<string[]>,
  publish: (status: ProviderConnection) => void,
  now: () => number = Date.now,
) {
  let pending: Promise<string[]> | undefined;
  let checkedAt: number | null = null;
  let disposed = false;

  return {
    check(): Promise<string[]> {
      if (pending) return pending;
      publish({ state: "checking", checkedAt });
      pending = Promise.resolve().then(discover).then(
        (models) => {
          checkedAt = now();
          if (!disposed) publish({ state: "online", checkedAt, models });
          return models;
        },
        (error: unknown) => {
          checkedAt = now();
          if (!disposed) publish({ state: "offline", checkedAt });
          throw error;
        },
      ).finally(() => { pending = undefined; });
      return pending;
    },
    dispose() { disposed = true; },
  };
}
