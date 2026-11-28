import { useCallback, useEffect, useRef, useState, type CSSProperties } from "react";
import { AudioLines, Mic, Settings, Square, X } from "lucide-react";
import { voiceApi, voiceRequest, type Inventory, type Phase, type Transcript, type VoiceEvent, type VoiceSend, type VoiceSettings } from "./voiceApi";
import { presence, voicePresence, type PresenceLease } from "./presenceState";
import { effectiveVoice, phaseLabels, recordingBlock } from "./voiceView";

type Props = {
  model: string; profile: { id: string; name: string } | null; session: number | null;
  chatBusy: boolean; settings: () => void; close: () => void;
  send: (text: string, hooks: VoiceSend) => Promise<boolean>; insert: (text: string) => void;
};

type Job = { id: number; kind: "capture" | "reply" | "playback"; stop: boolean; abort: AbortController; activity: PresenceLease };

export default function VoicePanel({ model, profile, session, chatBusy, settings: openSettings, close, send, insert }: Props) {
  const [config, setConfig] = useState<VoiceSettings | null>(null);
  const [inventory, setInventory] = useState<Inventory | null>(null);
  const [phase, setPhase] = useState<Phase>("idle");
  const [level, setLevel] = useState(0);
  const [busy, setBusy] = useState(false);
  const [mode, setMode] = useState<"dictation" | "conversation">("dictation");
  const [transcript, setTranscript] = useState<Transcript | null>(null);
  const [error, setError] = useState("");
  const current = useRef<Job | null>(null);
  const activityRef = useRef<PresenceLease | null>(null);
  const keyboardHold = useRef(false);
  const heldPointer = useRef<{ pointer: number; request: number } | null>(null);
  const currentSession = useRef(session);
  const previousSession = useRef(session);
  const heading = useRef<HTMLHeadingElement>(null);
  const transcriptInput = useRef<HTMLTextAreaElement>(null);
  const focusReview = useRef(false);
  const inventoryRequest = useRef(0);
  const sendLatest = useRef(send);
  sendLatest.current = send;
  currentSession.current = session;

  const refreshInventory = useCallback(() => {
    const request = ++inventoryRequest.current;
    void voiceApi.inventory().then((available) => {
      if (request === inventoryRequest.current) setInventory(available);
    }).catch((reason) => { if (request === inventoryRequest.current) setError(String(reason)); });
  }, []);

  useEffect(() => {
    let live = true;
    heading.current?.focus();
    function refreshAfterFocus() {
      if (!current.current) refreshInventory();
    }
    function releaseKeyboardCapture() {
      if (keyboardHold.current && current.current?.kind === "capture") stop(true);
      keyboardHold.current = false;
    }
    void voiceApi.settings().then((saved) => { if (live) setConfig(saved); })
      .catch((reason) => { if (live) setError(String(reason)); });
    refreshInventory();
    window.addEventListener("focus", refreshAfterFocus);
    window.addEventListener("blur", releaseKeyboardCapture);
    return () => {
      live = false;
      inventoryRequest.current++;
      window.removeEventListener("focus", refreshAfterFocus);
      window.removeEventListener("blur", releaseKeyboardCapture);
      activityRef.current?.clear();
      const job = current.current;
      if (!job) return;
      job.abort.abort();
      void voiceApi.stop(job.id, true).catch(() => {});
      current.current = null;
    };
  }, [refreshInventory]);

  useEffect(() => {
    if (previousSession.current === session) return;
    // Voice submission can create its first Chat before the response starts.
    if (previousSession.current !== null || current.current?.kind !== "reply") {
      stop(true);
      setTranscript(null);
    }
    previousSession.current = session;
  }, [session]);

  useEffect(() => {
    if (!transcript || busy || !focusReview.current) return;
    focusReview.current = false;
    if (document.activeElement === heading.current) transcriptInput.current?.focus();
  }, [busy, transcript]);

  const blocker = recordingBlock(inventory, config);
  const matchingVoice = config && inventory?.voices.find((voice) => voice.id === effectiveVoice(config, profile?.id ?? null));

  function stop(cancel: boolean) {
    const job = current.current;
    if (!job) return;
    job.stop = true;
    job.activity.inputLevel(0);
    setLevel(0);
    if (cancel) job.abort.abort();
    void voiceApi.stop(job.id, cancel).catch((reason) => setError(String(reason)));
  }

  function finishPointer(pointer: number, cancel: boolean) {
    const held = heldPointer.current;
    if (held?.pointer !== pointer) return;
    heldPointer.current = null;
    if (current.current?.id === held.request && !current.current.stop) stop(cancel);
  }

  function events(job: Job, event: VoiceEvent) {
    if (current.current !== job) {
      if (event.type === "state" && ["listening", "requesting_permission", "speaking"].includes(event.phase)) {
        void voiceApi.stop(job.id, true).catch(() => {});
      }
      return;
    }
    if (event.type === "input_level" && !job.stop && !job.abort.signal.aborted) {
      setLevel(event.level);
      job.activity.inputLevel(event.level);
    }
    if (event.type === "state") {
      job.activity.update(voicePresence(event.phase));
      setPhase(event.phase);
      if (event.phase !== "listening") setLevel(0);
      if (job.stop && ["listening", "requesting_permission", "speaking"].includes(event.phase)) {
        void voiceApi.stop(job.id, job.abort.signal.aborted).catch(() => {});
      }
    }
  }

  function finish(job: Job) {
    if (current.current === job) { current.current = null; setBusy(false); setLevel(0); }
  }

  function begin(kind: Job["kind"]): Job {
    const activity = presence.begin("voice", currentSession.current);
    activityRef.current = activity;
    return { id: voiceRequest(), kind, stop: false, abort: new AbortController(), activity };
  }

  async function reply(text: string, job: Job, saved: VoiceSettings) {
    job.kind = "reply"; setPhase("idle");
    let response: number | null = null;
    let completed = false;
    const sent = await sendLatest.current(text, {
      signal: job.abort.signal,
      started: () => { if (current.current === job) setPhase("thinking"); },
      completed: (id) => { response = id; completed = true; },
    });
    if (job.abort.signal.aborted || current.current !== job) {
      if (current.current === job) setPhase("interrupted");
      return;
    }
    if (!sent || !completed) {
      setPhase("error"); setError("The Chat response did not complete.");
      return;
    }
    setTranscript(null);
    if (saved.auto_play && response !== null) {
      job.kind = "playback";
      // Chat uses the normal durable stream. The backend checks evidence before speaking.
      await voiceApi.speak(job.id, response, null, (event) => events(job, event));
    }
    if (current.current === job && !job.abort.signal.aborted) setPhase("idle");
  }

  async function record(pointer?: number) {
    if (current.current || blocker || chatBusy || !config) return;
    const target = currentSession.current;
    const job = begin("capture");
    current.current = job;
    if (pointer !== undefined) heldPointer.current = { pointer, request: job.id };
    focusReview.current = false;
    setBusy(true); setPhase("idle"); setError(""); setTranscript(null); setLevel(0);
    try {
      const heard = await voiceApi.record(job.id, (event) => events(job, event));
      if (!heard || current.current !== job || job.abort.signal.aborted || target !== currentSession.current) return;
      setTranscript(heard);
      if (mode === "conversation" && config.auto_submit && model) await reply(heard.text, job, config);
    } catch (reason) {
      if (current.current === job && !job.abort.signal.aborted) {
        job.activity.update("error"); setPhase("error"); setError(String(reason));
      }
    } finally {
      if (current.current === job) refreshInventory();
      finish(job);
    }
  }

  async function sendReviewed() {
    if (!transcript?.text.trim() || current.current || !config || !model || chatBusy) return;
    const job = begin("reply");
    current.current = job;
    setBusy(true); setError("");
    try { await reply(transcript.text.trim(), job, config); }
    catch (reason) {
      if (current.current === job && !job.abort.signal.aborted) {
        job.activity.update("error"); setPhase("error"); setError(String(reason));
      }
    } finally { finish(job); }
  }

  return <section className="voice-console" aria-label="Voice Mode">
    <header className="voice-heading">
      <span className="voice-orb" data-state={phase} style={{ "--voice-level": level } as CSSProperties}><AudioLines size={20} aria-hidden="true" /></span>
      <div><h2 ref={heading} tabIndex={-1}>Voice Mode</h2><small>{model || "Choose a chat model"} · {profile?.name ?? "Default personality"} · {matchingVoice?.name ?? "Voice unavailable"}</small></div>
      <div className="spacer" />
      <button type="button" className="icon" aria-label="Voice Settings" onClick={openSettings}><Settings size={16} /></button>
      <button type="button" className="icon" aria-label="Close Voice Mode" onClick={close}><X size={16} /></button>
    </header>
    <div className="voice-state">
      <strong role="status" data-phase={phase}>{busy && phase === "idle" ? "Preparing…" : !busy && transcript && phase === "idle" ? "Transcript ready to review" : phaseLabels[phase]}</strong>
      <span>Local audio · Half duplex</span>
      {phase === "listening" && <meter aria-label="Microphone level" min={0} max={1} value={level} />}
    </div>
    <div className="voice-actions">
      <label>Mode<select value={mode} disabled={busy} onChange={(event) => setMode(event.target.value === "conversation" ? "conversation" : "dictation")}>
        <option value="dictation">Dictation</option><option value="conversation">Voice conversation</option>
      </select></label>
      {config?.push_to_talk &&
        <button type="button" className="button" aria-disabled={!!blocker || busy || chatBusy}
            onPointerDown={(event) => {
              if (!event.isPrimary || event.button !== 0 || blocker || chatBusy || current.current) return;
              event.currentTarget.setPointerCapture(event.pointerId);
              void record(event.pointerId);
            }}
            onPointerUp={(event) => finishPointer(event.pointerId, false)}
            onPointerCancel={(event) => finishPointer(event.pointerId, true)}
            onLostPointerCapture={(event) => finishPointer(event.pointerId, true)}
            onKeyDown={(event) => {
              if (event.key === " " || event.key === "Enter") {
                event.preventDefault();
                if (!event.repeat && !current.current && !blocker && !chatBusy) {
                  keyboardHold.current = true;
                  void record();
                }
              }
            }}
            onKeyUp={(event) => {
              if (event.key === " " || event.key === "Enter") {
                event.preventDefault();
                if (keyboardHold.current && current.current?.kind === "capture") stop(false);
                keyboardHold.current = false;
              }
            }}
            onBlur={() => {
              if (keyboardHold.current && current.current?.kind === "capture") stop(true);
              keyboardHold.current = false;
            }}>
            <Mic size={16} /> Hold to talk
        </button>}
      <button type="button" className="button" disabled={!!blocker || busy || chatBusy} onClick={() => void record()}><Mic size={16} /> Start recording</button>
      {phase === "listening" && current.current?.kind === "capture" && <button type="button" className="button" onClick={() => {
        focusReview.current = true; heading.current?.focus(); stop(false);
      }}><Square size={13} /> Stop recording</button>}
      {busy && <button type="button" className="button" onClick={() => stop(true)}><X size={14} /> Cancel</button>}
    </div>
    {blocker && <p className="subtle" role="status">{blocker}</p>}
    {error && <p className="voice-error" role="alert">{error}</p>}
    {transcript && <div className="voice-transcript">
      <label>Review transcript<textarea ref={transcriptInput} rows={2} maxLength={16_384} value={transcript.text}
        disabled={busy} onChange={(event) => setTranscript({ ...transcript, text: event.target.value })} /></label>
      <div className="voice-actions">
        <button type="button" className="button" disabled={busy || !transcript.text.trim()} onClick={() => { insert(transcript.text); setTranscript(null); }}>Use in Chat</button>
        {mode === "conversation" && <button type="button" className="button" disabled={busy || !model || !transcript.text.trim()} onClick={() => void sendReviewed()}>Send and continue</button>}
      </div>
      <small className="subtle">{(transcript.audio_ms / 1000).toFixed(1)} s audio · {transcript.recognition_ms} ms recognition · Transcript stays temporary until sent.</small>
    </div>}
  </section>;
}
