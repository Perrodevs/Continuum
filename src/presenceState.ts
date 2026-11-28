export type PresenceSource = "chat" | "voice" | "agent" | "runtime" | "approval";
export type PresenceState = "idle" | "listening" | "transcribing" | "thinking" | "responding"
  | "speaking" | "executing" | "awaiting_approval" | "interrupted" | "error";

export type PresenceSnapshot = Readonly<{
  state: PresenceState;
  source: PresenceSource | null;
  session: number | null;
  microphone: number;
}>;

export type PresenceLease = {
  update: (state: PresenceState) => void;
  inputLevel: (level: number) => void;
  clear: () => void;
};

const idle: PresenceSnapshot = Object.freeze({
  state: "idle", source: null, session: null, microphone: 0,
});

const order: Record<PresenceState, number> = {
  idle: 0, awaiting_approval: 1, interrupted: 2, error: 3,
  thinking: 4, responding: 5, transcribing: 6, executing: 7,
  speaking: 8, listening: 9,
};

type Entry = {
  token: symbol;
  snapshot: PresenceSnapshot;
  order: number;
  timeout?: ReturnType<typeof setTimeout>;
};

// One lease per lifecycle source. The owner of an older request cannot update
// or clear a replacement lease when its async callbacks finally arrive.
export function createPresenceStore(terminalDurationMs = 0) {
  const entries = new Map<PresenceSource, Entry>();
  const listeners = new Set<() => void>();
  let sequence = 0;

  function notify() {
    for (const listener of listeners) listener();
  }

  function begin(source: PresenceSource, session: number | null): PresenceLease {
    const token = Symbol(source);
    const previous = entries.get(source);
    clearTimeout(previous?.timeout);
    entries.set(source, { token, snapshot: { ...idle, source, session }, order: ++sequence });
    if (previous && previous.snapshot.state !== "idle") notify();

    function current() {
      const entry = entries.get(source);
      return entry?.token === token ? entry : undefined;
    }

    return {
      update(state) {
        const entry = current();
        if (!entry || entry.snapshot.state === state || (state === "listening" && source !== "voice")
          || (source === "approval" && state !== "awaiting_approval" && state !== "idle")) return;
        clearTimeout(entry.timeout);
        entry.snapshot = { state, source, session, microphone: 0 };
        entry.order = ++sequence;
        if (terminalDurationMs > 0 && (state === "error" || state === "interrupted")) {
          entry.timeout = setTimeout(() => {
            if (current() !== entry) return;
            entries.delete(source);
            notify();
          }, terminalDurationMs);
        }
        notify();
      },
      inputLevel(level) {
        const entry = current();
        if (source !== "voice" || entry?.snapshot.state !== "listening" || !Number.isFinite(level)) return;
        const microphone = Math.min(1, Math.max(0, level));
        if (microphone === entry.snapshot.microphone) return;
        entry.snapshot = { ...entry.snapshot, microphone };
        notify();
      },
      clear() {
        const entry = current();
        if (!entry) return;
        clearTimeout(entry.timeout);
        entries.delete(source);
        if (entry.snapshot.state !== "idle") notify();
      },
    };
  }

  return {
    begin,
    snapshot(session?: number | null): PresenceSnapshot {
      let result: Entry | undefined;
      for (const entry of entries.values()) {
        if (entry.snapshot.state === "idle" || (session !== undefined && entry.snapshot.session !== session)) continue;
        if (!result || order[entry.snapshot.state] > order[result.snapshot.state]
          || (order[entry.snapshot.state] === order[result.snapshot.state] && entry.order > result.order)) {
          result = entry;
        }
      }
      return result?.snapshot ?? idle;
    },
    subscribe(listener: () => void) {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
  };
}

export const presence = createPresenceStore(6000);

export const presenceLabels: Record<PresenceState, string> = {
  idle: "Idle",
  listening: "Listening",
  transcribing: "Transcribing",
  thinking: "Thinking",
  responding: "Responding",
  speaking: "Speaking",
  executing: "Executing approved operation",
  awaiting_approval: "Waiting for approval",
  interrupted: "Interrupted",
  error: "Error",
};

export function agentPresence(state?: string, proposals?: readonly { state: string }[]): PresenceState {
  switch (state) {
    case "analyzing": case "planning": case "recovering": return "thinking";
    case "executing": case "verifying": return "executing";
    case "awaiting_approval":
      return !proposals || proposals.some((proposal) => proposal.state === "pending") ? "awaiting_approval" : "idle";
    case "interrupted": case "cancelled": return "interrupted";
    case "failed": return "error";
    default: return "idle";
  }
}

export function runtimePresence(state?: string): PresenceState {
  switch (state) {
    case "preparing": case "starting": case "running": case "stopping": return "executing";
    case "interrupted": case "cancelled": return "interrupted";
    case "timed_out": case "failed": return "error";
    default: return "idle";
  }
}

export function voicePresence(phase: string): PresenceState {
  switch (phase) {
    case "listening": case "transcribing": case "thinking": case "speaking":
    case "interrupted": case "error": return phase;
    default: return "idle";
  }
}
