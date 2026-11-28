import { useEffect, useRef, useState } from "react";
import { AudioLines, Play, RefreshCw, Square } from "lucide-react";
import type { Profile } from "./personalityApi";
import { voiceApi, voiceRequest, type Inventory, type VoiceSettings } from "./voiceApi";
import { presence, voicePresence, type PresenceLease } from "./presenceState";
import { effectiveVoice, phaseLabels } from "./voiceView";

export default function VoiceSettingsPanel({ profiles }: { profiles: Profile[] }) {
  const [draft, setDraft] = useState<VoiceSettings | null>(null);
  const [inventory, setInventory] = useState<Inventory | null>(null);
  const [saved, setSaved] = useState<VoiceSettings | null>(null);
  const [profile, setProfile] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [saving, setSaving] = useState(false);
  const [playing, setPlaying] = useState(false);
  const playingId = useRef<number | null>(null);
  const cancelRequested = useRef(false);
  const activityRef = useRef<PresenceLease | null>(null);

  function refresh() {
    void voiceApi.inventory().then(setInventory).catch((reason) => setError(String(reason)));
  }

  useEffect(() => {
    let live = true;
    void Promise.all([voiceApi.settings(), voiceApi.inventory()]).then(([config, devices]) => {
      if (live) { setDraft(config); setSaved(config); setInventory(devices); }
    }).catch((reason) => { if (live) setError(String(reason)); });
    return () => {
      live = false;
      activityRef.current?.clear();
      if (playingId.current !== null) void voiceApi.stop(playingId.current, true).catch(() => {});
      playingId.current = null;
    };
  }, []);

  function change<K extends keyof VoiceSettings>(key: K, value: VoiceSettings[K]) {
    setDraft((before) => before && { ...before, [key]: value });
  }

  async function play() {
    if (playingId.current !== null) return;
    const id = voiceRequest();
    const activity = presence.begin("voice", null);
    activityRef.current = activity;
    playingId.current = id; cancelRequested.current = false; setPlaying(true); setError(""); setNotice("Starting offline voice…");
    try {
      const done = await voiceApi.speak(id, null, profile || null, (event) => {
        if (event.type !== "state") return;
        if (event.phase === "speaking" && (playingId.current !== id || cancelRequested.current)) {
          void voiceApi.stop(id, true).catch(() => {});
        }
        if (playingId.current === id) {
          activity.update(voicePresence(event.phase));
          setNotice(phaseLabels[event.phase]);
        }
      });
      if (done && playingId.current === id) setNotice("Playback complete");
    } catch (reason) {
      if (playingId.current === id) { activity.update("error"); setError(String(reason)); setNotice(""); }
    }
    finally { if (playingId.current === id) { playingId.current = null; setPlaying(false); } }
  }

  const dirty = JSON.stringify(draft) !== JSON.stringify(saved);
  const state = inventory?.recognition === "ready_to_verify" ? "Model found · verified at recording"
    : inventory?.recognition === "runtime_missing" ? "whisper.cpp CLI required" : "Multilingual Whisper Base model required";
  const resolved = draft && inventory?.voices.find((voice) => voice.id === effectiveVoice(draft, profile || null));
  return <section className="panel voice-settings" aria-labelledby="voice-settings-title">
    <header className="studio-header"><div className="studio-mark"><AudioLines size={24} aria-hidden="true" /></div>
      <div><h1 id="voice-settings-title">Voice Settings</h1><p className="subtle">Local recognition and playback for Chat.</p></div></header>
    {error && <p role="alert" className="voice-error">{error}</p>}
    {notice && <p role="status" className="studio-notice">{notice}</p>}
    {draft && <div className="voice-settings-grid">
      <section className="studio-card">
        <h2>Microphone</h2>
        <label className="voice-check"><input type="checkbox" checked={draft.enabled} onChange={(e) => change("enabled", e.target.checked)} /> Enable Voice Engine</label>
        <p className="subtle">Recognition · whisper.cpp · {state}</p>
        <p className="subtle" role="status">macOS permission · {inventory?.permission ?? "checking"}</p>
        {inventory?.detail && <p className="voice-error">{inventory.detail}</p>}
        <label>Input device<select value={draft.input_device ?? ""} onChange={(event) => change("input_device", event.target.value || null)}>
          <option value="">System default</option>
          {draft.input_device && !inventory?.devices.some((device) => device.id === draft.input_device) && <option value={draft.input_device}>Selected device unavailable</option>}
          {inventory?.devices.map((device) => <option key={device.id} value={device.id}>{device.name}</option>)}
        </select></label>
        <label>Recognition language<select value={draft.language} onChange={(event) => change("language", event.target.value === "es" ? "es" : "en")}>
          <option value="en">English</option><option value="es">Español</option>
        </select></label>
        <label className="voice-check"><input type="checkbox" checked={draft.push_to_talk} onChange={(e) => change("push_to_talk", e.target.checked)} /> Push to talk</label>
        <label className="voice-check"><input type="checkbox" checked={draft.vad} onChange={(e) => change("vad", e.target.checked)} /> Stop after speech and silence</label>
        {draft.vad && <label>Silence threshold ({draft.vad_silence_ms} ms)
          <input type="range" min={400} max={3000} step={100} value={draft.vad_silence_ms} onChange={(e) => change("vad_silence_ms", Number(e.target.value))} />
        </label>}
        <button type="button" className="button" onClick={refresh}><RefreshCw size={14} /> Refresh devices</button>
      </section>
      <section className="studio-card">
        <h2>Playback</h2>
        <p className="subtle">Synthesis · macOS built-in voices · System audio output</p>
        <label>Voice<select value={draft.voice ?? ""} onChange={(event) => change("voice", event.target.value || null)}>
          <option value="">Follow personality or language</option>
          {inventory?.voices.map((voice) => <option key={voice.id} value={voice.id}>{voice.name} · {voice.language}</option>)}
        </select></label>
        <label>Speaking rate<select value={draft.rate ?? ""} onChange={(event) => change("rate", event.target.value ? Number(event.target.value) : null)}>
          <option value="">Follow personality or standard</option>
          {[0.75, 0.85, 1, 1.15, 1.25, 1.35].map((value) => <option key={value} value={value}>{value}×</option>)}
        </select></label>
        <label>Volume ({Math.round(draft.volume * 100)}%)<input type="range" min={0} max={1} step={0.05} value={draft.volume} onChange={(e) => change("volume", Number(e.target.value))} /></label>
        <label>Pitch ({draft.pitch.toFixed(2)}×)<input type="range" min={0.8} max={1.2} step={0.05} value={draft.pitch} onChange={(e) => change("pitch", Number(e.target.value))} /></label>
        <label>Personality preview and preferences<select value={profile} disabled={playing} onChange={(e) => setProfile(e.target.value)}>
          <option value="">Default</option>{profiles.map((item) => <option key={item.id} value={item.id}>{item.definition.name}</option>)}
        </select></label>
        {profile && <>
          <label>Personality voice<select value={draft.personalities[profile]?.voice ?? ""} onChange={(e) => change("personalities", { ...draft.personalities,
            [profile]: { voice: e.target.value || null, rate: draft.personalities[profile]?.rate ?? null } })}>
            <option value="">Follow language</option>{inventory?.voices.map((voice) => <option key={voice.id} value={voice.id}>{voice.name}</option>)}
          </select></label>
          <label>Personality speaking rate<select value={draft.personalities[profile]?.rate ?? ""} onChange={(e) => change("personalities", { ...draft.personalities,
            [profile]: { voice: draft.personalities[profile]?.voice ?? null, rate: e.target.value ? Number(e.target.value) : null } })}>
            <option value="">Standard</option>{[0.75,0.85,1,1.15,1.25,1.35].map((rate) => <option key={rate} value={rate}>{rate}×</option>)}
          </select></label>
        </>}
        <div className="voice-actions">
          <button type="button" className="button" disabled={!draft.enabled || dirty || playing || !resolved} onClick={() => void play()}><Play size={14} /> Preview {resolved?.name ?? "voice"}</button>
          {playing && <button type="button" className="button" onClick={() => {
            cancelRequested.current = true;
            if (playingId.current !== null) void voiceApi.stop(playingId.current, true).catch((reason) => setError(String(reason)));
          }}><Square size={13} /> Stop</button>}
        </div>
      </section>
      <section className="studio-card">
        <h2>Conversation and privacy</h2>
        <label className="voice-check"><input type="checkbox" checked={draft.auto_submit} onChange={(e) => change("auto_submit", e.target.checked)} /> Send completed voice turns automatically</label>
        <label className="voice-check"><input type="checkbox" checked={draft.auto_play} onChange={(e) => change("auto_play", e.target.checked)} /> Play eligible completed replies</label>
        <p className="subtle">Dictation stays editable. Audio is held in memory for up to 30 seconds. Submitted text follows normal Chat retention.</p>
      </section>
      <div className="voice-actions voice-save">
        <button type="button" className="button" disabled={!dirty || saving} onClick={() => {
          setSaving(true); setError(""); setNotice("");
          void voiceApi.save(draft).then(() => { setSaved(draft); setNotice("Voice settings saved."); })
            .catch((reason) => setError(String(reason))).finally(() => setSaving(false));
        }}>Save Voice Settings</button>
        {dirty && <span className="subtle">Unsaved changes</span>}
      </div>
    </div>}
  </section>;
}
