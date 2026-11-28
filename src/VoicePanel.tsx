import { useCallback, useEffect, useRef, useState, type CSSProperties } from "react";
import { ArrowUpRight, AudioLines, CircleAlert, Headphones, Mic, Settings, Square, X } from "lucide-react";
import { voiceApi, voiceRequest, type Inventory, type Phase, type Transcript, type VoiceEvent, type VoiceSend, type VoiceSettings } from "./voiceApi";
import { presence, voicePresence, type PresenceLease } from "./presenceState";
import { effectiveVoice, inputDeviceName, phaseLabels, recordingBlock, voiceFeedback, voiceMeter } from "./voiceView";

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
  const [level, setLevel] = useState<number | null>(null);
  const [seconds, setSeconds] = useState(0);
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

  useEffect(() => {
    if (phase !== "listening") return;
    const start = performance.now();
    const timer = window.setInterval(() => setSeconds(Math.min(30, Math.floor((performance.now() - start) / 1000))), 1000);
    return () => window.clearInterval(timer);
  }, [phase]);

  const blocker = recordingBlock(inventory, config);
  const matchingVoice = config && inventory?.voices.find((voice) => voice.id === effectiveVoice(config, profile?.id ?? null));
  const recording = phase === "listening" && current.current?.kind === "capture";
  const canRecord = !blocker && !busy && !chatBusy;
  const readyToReview = !busy && transcript && phase === "idle";
  const checking = blocker === "Checking audio availability…";
  const preparing = busy && phase === "idle";
  const stageTitle = checking ? "Checking audio…" : preparing ? "Preparing voice…" : phase === "idle" ? "Ready to record" : phaseLabels[phase];
  const issue = error || (checking || busy ? "" : blocker);
  const feedback = issue ? voiceFeedback(issue) : null;
  const reading = voiceMeter(level ?? 0, inventory?.speech_level);
  const inputName = inputDeviceName(inventory, config?.input_device);
  const canSendReviewed = !busy && !chatBusy && !!model && !!transcript?.text.trim();

  function stop(cancel: boolean) {
    const job = current.current;
    if (!job) return;
    job.stop = true;
    job.activity.inputLevel(0);
    setLevel(null);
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
      if (event.phase !== "listening") setLevel(null);
      if (job.stop && ["listening", "requesting_permission", "speaking"].includes(event.phase)) {
        void voiceApi.stop(job.id, job.abort.signal.aborted).catch(() => {});
      }
    }
  }

  function finish(job: Job) {
    if (current.current === job) { current.current = null; setBusy(false); setLevel(null); }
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
    setBusy(true); setPhase("idle"); setError(""); setTranscript(null); setLevel(null); setSeconds(0);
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

  return <section className="voice-console" aria-labelledby="voice-mode-title">
    <header className="voice-heading">
      <span className="voice-symbol"><AudioLines size={18} aria-hidden="true" /></span>
      <h2 id="voice-mode-title" ref={heading} tabIndex={-1}>Voice Mode</h2>
      <span className="voice-local">Local audio</span>
      <div className="voice-header-actions">
        <button type="button" className="icon" title="Voice Settings" aria-label="Voice Settings" onClick={openSettings}><Settings size={16} /></button>
        <button type="button" className="icon" title="Close Voice Mode" aria-label="Close Voice Mode" onClick={close}><X size={16} /></button>
      </div>
    </header>

    <div className="voice-body">
      <div className="voice-context">
        <div className="voice-modes" role="group" aria-label="Recording mode">
          <button type="button" aria-pressed={mode === "dictation"} disabled={busy} onClick={() => setMode("dictation")}>Dictation</button>
          <button type="button" aria-pressed={mode === "conversation"} disabled={busy} onClick={() => setMode("conversation")}>Voice conversation</button>
        </div>
        <small title={inputName}><Mic size={13} aria-hidden="true" /> <span>{inputName} · {config?.language === "es" ? "Español" : "English"}</span></small>
      </div>

      {(!readyToReview || feedback) && <div className="voice-stage" data-phase={phase}>
        {feedback ? <div className="voice-feedback" role="alert">
          <CircleAlert size={17} aria-hidden="true" />
          <div><strong>{feedback.title}</strong><p>{feedback.message}</p></div>
          {feedback.settings && <button type="button" className="soft-button" onClick={openSettings}>Voice Settings <ArrowUpRight size={13} aria-hidden="true" /></button>}
        </div> : <>
          <div className="voice-stage-heading">
            <strong role="status">
              {recording && <i className="voice-record-dot" aria-hidden="true" />}
              {stageTitle}
            </strong>
            {recording && <span className="voice-timer" aria-label="Recording time">0:{String(seconds).padStart(2, "0")}</span>}
          </div>
          {recording ? <>
            <div className="voice-meter" style={{ "--voice-level": reading.fill, "--voice-guide": reading.guide ?? 0 } as CSSProperties}>
              <meter className="voice-meter-text" aria-label="Microphone level" min={0} max={1} value={reading.fill}
                aria-valuetext={level === null ? "Waiting for audio" : level === 0 ? "No signal" : reading.guide === null ? "Input detected" : reading.atGuide ? "At or above speech guide" : "Below speech guide"} />
              <div className="voice-meter-track" aria-hidden="true"><span className="voice-meter-fill" /></div>
              {reading.guide !== null && <span className="voice-meter-marker" aria-hidden="true" />}
            </div>
            {reading.guide !== null && <p>Speak so the input level reaches the speech guide.</p>}
          </> : phase === "transcribing" || phase === "thinking" || preparing ? (
            <div className="voice-progress" role="progressbar" aria-label={phase === "transcribing" ? "Transcribing locally" : phase === "thinking" ? "Waiting for Chat" : "Preparing voice"}><span /></div>
          ) : phase === "speaking" ? (
            <p className="voice-playback"><Headphones size={14} aria-hidden="true" /> {matchingVoice?.name ?? "System voice"}</p>
          ) : <p>{phase === "requesting_permission" ? "Respond to the microphone prompt in macOS."
            : phase === "interrupted" ? "Start another recording when you’re ready."
            : mode === "dictation" ? "Review the transcript before adding it to Chat."
            : config?.auto_submit && model ? "Completed voice turns are sent automatically." : "Review your words before sending a voice turn."}</p>}
        </>}
      </div>}

      {transcript && <div className="voice-transcript">
        <div className="voice-transcript-head">
          <label htmlFor="voice-transcript-text">Review transcript</label>
          <span role="status">{busy ? "Voice turn in progress" : "Ready to edit"}</span>
        </div>
        <textarea id="voice-transcript-text" ref={transcriptInput} rows={3} maxLength={16_384} value={transcript.text}
          disabled={busy} onChange={(event) => setTranscript({ ...transcript, text: event.target.value })} />
        <div className="voice-transcript-footer">
          <small>{mode === "conversation" && !model ? "Select a Chat model to send a voice turn." : `${(transcript.audio_ms / 1000).toFixed(1)} s recording`}</small>
          <div className="voice-actions">
            <button type="button" className={mode === "dictation" || !model ? "button voice-primary" : "button"} disabled={busy || !transcript.text.trim()}
              onClick={() => { insert(transcript.text); setTranscript(null); }}>Use in Chat {mode === "dictation" && <ArrowUpRight size={14} aria-hidden="true" />}</button>
            {mode === "conversation" && <button type="button" className="button voice-primary" disabled={!canSendReviewed} onClick={() => void sendReviewed()}>Send and continue <ArrowUpRight size={14} aria-hidden="true" /></button>}
          </div>
        </div>
      </div>}
    </div>

    <div className="voice-controls voice-actions">
      <button type="button" className={"button " + (recording ? "voice-stop" : transcript ? "" : "voice-primary")}
        aria-disabled={recording ? current.current?.stop === true : !canRecord}
        onClick={() => {
          if (recording && !current.current?.stop) {
            focusReview.current = true; heading.current?.focus(); stop(false);
          } else if (canRecord) {
            void record();
          }
        }}>
        {recording ? <Square size={13} aria-hidden="true" /> : <Mic size={15} aria-hidden="true" />}
        {recording ? "Stop recording" : transcript ? "Record again" : "Start recording"}
      </button>
      {config?.push_to_talk &&
        <button type="button" className="button" aria-disabled={!canRecord}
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
            Hold to talk
        </button>}
      {busy && <button type="button" className="button voice-cancel" onClick={() => stop(true)}>Cancel</button>}
    </div>
  </section>;
}
