import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import { agentPresence, presence, runtimePresence, type PresenceLease } from "./presenceState";

type Lifecycle = { source: "agent" | "runtime"; operation: string; session: number; phase: string };

export function useNativePresence() {
  useEffect(() => {
    const active = new Map<string, { id: string; lease: PresenceLease }>();
    let disposed = false;
    const subscription = listen<Lifecycle>("continuum-presence", ({ payload }) => {
      if (disposed || !payload || (payload.source !== "agent" && payload.source !== "runtime")) return;
      const { source, operation, session, phase } = payload;
      if (typeof operation !== "string" || !Number.isSafeInteger(session) || typeof phase !== "string") return;
      const previous = active.get(source);
      const started = source === "agent" ? phase === "analyzing" : phase === "preparing";
      if (started) {
        if (previous?.id === operation) return;
        const lease = presence.begin(source, session);
        active.set(source, { id: operation, lease });
        lease.update(source === "agent" ? agentPresence(phase) : runtimePresence(phase));
        return;
      }
      if (previous?.id === operation) {
        previous.lease.update(source === "agent" ? agentPresence(phase) : runtimePresence(phase));
      }
    });
    // App startup or window teardown can reject event registration. Keep the
    // retained lifecycle empty in that case and avoid inventing availability.
    void subscription.catch(() => {});
    return () => {
      disposed = true;
      void subscription.then((dispose) => dispose(), () => {});
      for (const activity of active.values()) activity.lease.clear();
    };
  }, []);
}
