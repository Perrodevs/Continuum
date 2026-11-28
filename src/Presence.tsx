import { useSyncExternalStore } from "react";
import Lexicon from "./Lexicon";
import type { LexiconMode } from "./lexiconView";
import type { Definition } from "./personalityApi";
import { presence, presenceLabels } from "./presenceState";
import "./presence.css";

type Props = {
  session?: number | null;
  personality?: Definition;
  mode?: LexiconMode;
  motion?: boolean;
  speed?: number;
};

const sources = {
  chat: "Chat",
  voice: "Voice",
  agent: "Agent",
  runtime: "Runtime",
  approval: "Agent",
};

export default function Presence({ session, personality, mode = "infinity", motion = true, speed }: Props) {
  const snapshot = useSyncExternalStore(presence.subscribe, () => presence.snapshot(session));
  const personalitySpeed = personality ? .85 + Math.min(100, Math.max(0, personality.traits.warmth)) * .003 : 1;
  return <div className="presence-engine" data-state={snapshot.state}>
    <div className="presence-lexicon" aria-hidden="true">
      <Lexicon mode={mode} motion={motion} speed={(speed ?? 1) * personalitySpeed}
        intensity={snapshot.state === "listening" ? snapshot.microphone : 0} />
    </div>
    <span className="presence-description" role="status">
      <span className="presence-label">{presenceLabels[snapshot.state]}</span>
      {snapshot.source && <span className="presence-source">{sources[snapshot.source]}</span>}
    </span>
  </div>;
}
