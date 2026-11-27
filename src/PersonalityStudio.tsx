import { useEffect, useRef, useState } from "react";
import { BookOpen, Check, Code2, Download, Heart, Minus, Orbit, Plus, Sparkles, Square, Upload } from "lucide-react";
import type { Conversation, ModelConfig, Workspace } from "./api";
import { personalityApi, type Definition, type PreviewEvent, type PreviewReceipt, type Profile, type Scope, type Selection, type Traits } from "./personalityApi";

const icons = { code: Code2, heart: Heart, minus: Minus, orbit: Orbit, book: BookOpen };
const traitLabels: [keyof Traits, string][] = [
  ["technical", "Technical depth"], ["warmth", "Warmth"], ["verbosity", "Verbosity"], ["formality", "Formality"],
  ["humor", "Humor"], ["emoji", "Emoji frequency"], ["proactivity", "Proactivity"], ["explanation", "Explanation depth"],
];
const languages = { en: "English", es: "Spanish", fr: "French", de: "German", it: "Italian", pt: "Portuguese", ja: "Japanese", ko: "Korean", zh: "Chinese", ar: "Arabic", hi: "Hindi" };
const examplePrompt = "My app cannot find config.json even though it exists. What should I check first?";

function scopeName(scope: Scope) {
  return scope.kind === "global" ? "Global default" : scope.kind === "project" ? "Project preference" : "Conversation override";
}

export function ProfilePicker({ profiles, selection, session, disabled, select, studio }: {
  profiles: Profile[]; selection: Selection | null; session: number | null; disabled: boolean;
  select: (id: string | null) => void; studio: () => void;
}) {
  if (!selection) return null;
  return <div className="personality-picker">
    {session === null
      ? <button className="soft-button" type="button" onClick={studio} title={scopeName(selection.scope)}><Sparkles size={14} />{selection.profile.definition.name}</button>
      : <><select aria-label="Conversation personality" title={scopeName(selection.scope)} disabled={disabled}
          value={selection.force_global ? "@global" : selection.scope.kind === "conversation" ? selection.profile.id : ""}
          onChange={(event) => select(event.target.value || null)}>
          <option value="">Inherit{selection.scope.kind !== "conversation" && ` · ${selection.profile.definition.name}`}</option>
          <option value="@global">Global default{selection.force_global && ` · ${selection.profile.definition.name}`}</option>
          {profiles.map((item) => <option key={item.id} value={item.id}>{item.definition.name}</option>)}
        </select><button className="icon" type="button" title="Open Personality Studio" aria-label="Open Personality Studio" onClick={studio}><Sparkles size={15} /></button></>}
  </div>;
}

type Props = {
  profiles: Profile[]; workspaces: Workspace[]; conversations: Conversation[];
  session: number | null; project: number | null; config: ModelConfig; refresh: () => void;
  onDirty: (dirty: boolean) => void;
};

export default function PersonalityStudio({ profiles, workspaces, conversations, session, project, config, refresh, onDirty }: Props) {
  const initialScope = session !== null ? "conversation" : project !== null ? "project" : "global";
  const [scopeKind, setScopeKind] = useState<Scope["kind"]>(initialScope);
  const [scopeId, setScopeId] = useState<number | null>(session ?? project);
  const [selection, setSelection] = useState<Selection | null>(null);
  const [profile, setProfile] = useState<Profile | null>(null);
  const [draft, setDraft] = useState<Definition | null>(null);
  const [duplicate, setDuplicate] = useState(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [confirmDelete, setConfirmDelete] = useState(false);
  const file = useRef<HTMLInputElement>(null);
  const scope: Scope | null = scopeKind === "global" ? { kind: "global" } : scopeId === null ? null : { kind: scopeKind, id: scopeId };
  const dirty = draft !== null && (duplicate || JSON.stringify(draft) !== JSON.stringify(profile?.definition));

  useEffect(() => { onDirty(dirty); return () => onDirty(false); }, [dirty, onDirty]);

  useEffect(() => {
    if (!profiles.length) return;
    let live = true;
    const target: Scope | null = scopeKind === "global" ? { kind: "global" } : scopeId === null ? null : { kind: scopeKind, id: scopeId };
    if (!target) { setSelection(null); return; }
    void personalityApi.effective(target).then((value) => {
      if (!live) return;
      setSelection(value);
      setProfile((current) => current ?? value.profile);
      setDraft((current) => current ?? value.profile.definition);
    }).catch((reason) => { if (live) setError(String(reason)); });
    return () => { live = false; };
  }, [scopeKind, scopeId, profiles]);

  function edit(next: Profile) {
    setProfile(next); setDraft(next.definition); setDuplicate(false); setConfirmDelete(false); setError(""); setNotice("");
  }
  function change<K extends keyof Definition>(key: K, value: Definition[K]) {
    setDraft((current) => current && { ...current, [key]: value });
  }
  function copy(next: Profile, blank = false) {
    edit(next);
    setDraft({ ...next.definition, name: blank ? "New personality" : `${next.definition.name.slice(0, 28)} copy`,
      ...(blank ? { description: "", instructions: "" } : {}) });
    setDuplicate(true);
  }
  async function perform(work: () => Promise<void>) {
    if (pending) return;
    setPending(true); setError(""); setNotice("");
    try { await work(); } catch (reason) { setError(String(reason)); }
    finally { setPending(false); }
  }
  function assign(id: string | null) {
    if (!scope) return;
    void perform(async () => {
      await personalityApi.select(scope, id);
      setSelection(await personalityApi.effective(scope));
      setNotice(id === null ? "Inherited personality restored." : `Personality applied to ${scopeName(scope).toLowerCase()}.`);
      refresh();
    });
  }

  return <section className="panel personality-studio" aria-labelledby="personality-title">
    <header className="studio-header">
      <div className="studio-mark"><Sparkles size={25} aria-hidden="true" /></div>
      <div><h1 id="personality-title">Personality Studio</h1><p className="subtle">Choose how Continuum communicates.</p></div>
    </header>
    {error && <p className="studio-alert" role="alert">{error}</p>}
    {notice && <p className="studio-notice" role="status">{notice}</p>}
    <div className="studio-presets" aria-label="Available personalities">
      {profiles.map((item) => {
        const Icon = icons[item.icon as keyof typeof icons] ?? Sparkles;
        return <button key={item.id} type="button" className="studio-preset" aria-pressed={profile?.id === item.id}
          disabled={pending || (dirty && profile?.id !== item.id)} onClick={() => { if (profile?.id !== item.id) edit(item); }}>
          <span className="studio-preset-icon"><Icon size={18} />{profile?.id === item.id && <Check size={14} />}</span>
          <strong>{item.definition.name}</strong><small>{item.definition.description || "Custom personality"}</small>
        </button>;
      })}
    </div>
    <div className="studio-actions">
      <button className="button" disabled={!profiles.length || pending || dirty} onClick={() => copy(profiles[0], true)}><Plus size={15} /> New personality</button>
      <button className="button" disabled={!profile || pending || dirty} onClick={() => profile && copy(profile)}>Duplicate</button>
      <button className="button" disabled={pending || dirty} onClick={() => file.current?.click()}><Upload size={15} /> Import JSON</button>
      <input ref={file} type="file" accept=".json,application/json" hidden onChange={(event) => {
        const picked = event.target.files?.[0]; event.target.value = "";
        if (picked) void perform(async () => {
          if (picked.size > 8192) throw new Error("Personality files are limited to 8 KiB.");
          const json = new TextDecoder("utf-8", { fatal: true }).decode(await picked.arrayBuffer());
          edit(await personalityApi.import(json)); refresh(); setNotice("Custom personality imported.");
        });
      }} />
      <button className="button" disabled={!profile || pending || dirty} onClick={() => profile && void perform(async () => {
        if (await personalityApi.export(profile.id)) setNotice("Personality JSON saved.");
      })}><Download size={15} /> Export JSON</button>
    </div>
    {profile && draft && <div className="studio-workbench">
      <section className="studio-card">
        <div className="studio-section-heading"><h2>Profile</h2>{dirty && <span className="studio-unsaved" role="status">Unsaved changes</span>}</div>
        {profile.builtin && !duplicate ? <p className="subtle">Editing this preset saves a custom copy.</p> : <>
          <label>Name<input value={draft.name} maxLength={72} onChange={(e) => change("name", e.target.value)} /></label>
          <label>Description<input value={draft.description} maxLength={240} onChange={(e) => change("description", e.target.value)} /></label>
        </>}
        <div className="studio-traits">
          {traitLabels.map(([key, label]) => <label key={key} className="studio-trait">
            <span>{label}<output>{draft.traits[key]}</output></span>
            <input type="range" min={0} max={100} value={draft.traits[key]} aria-label={label}
              onChange={(event) => change("traits", { ...draft.traits, [key]: Number(event.target.value) })} />
          </label>)}
        </div>
        <label>Communication instructions<textarea rows={3} value={draft.instructions} maxLength={320} onChange={(e) => change("instructions", e.target.value)} /></label>
        <div className="studio-two-fields">
          <label>Preferred language<select value={draft.language ?? ""} onChange={(e) => change("language", e.target.value || null)}>
            <option value="">Match conversation</option>
            {Object.entries(languages).map(([code, name]) => <option key={code} value={code}>{name}</option>)}
          </select></label>
          <label>Response format<select value={draft.formatting} onChange={(e) => change("formatting", e.target.value as Definition["formatting"])}>
            <option value="adaptive">Adaptive</option><option value="plain">Plain paragraphs</option><option value="bullets">Bullet points</option><option value="step_by_step">Numbered steps</option>
          </select></label>
        </div>
        <div className="studio-actions">
          <button className="button primary" disabled={!dirty || pending} onClick={() => void perform(async () => {
            const saved = await personalityApi.save({ ...draft, name: profile.builtin && !duplicate ? `${profile.definition.name} custom` : draft.name.trim() },
              profile.builtin || duplicate ? undefined : profile);
            edit(saved); refresh(); setNotice("Personality saved.");
          })}>Save profile</button>
          <button className="button" disabled={!dirty || pending} onClick={() => edit(profile)}>Cancel changes</button>
          <button className="button" disabled={pending} onClick={() => {
            if (profile.builtin) edit(profile);
            else if (profiles.length) {
              const defaults = profiles[0].definition;
              setDraft({ ...draft, traits: { ...defaults.traits }, language: null, formatting: "adaptive", instructions: "" });
            }
          }}>Reset to defaults</button>
          {!profile.builtin && !duplicate && <button className="button" disabled={pending || dirty} onClick={() => setConfirmDelete(true)}>Delete</button>}
        </div>
        {confirmDelete && <div className="studio-actions">
          <p>Delete this profile? Scopes using it will inherit their next preference.</p>
          <button className="button" onClick={() => void perform(async () => {
            await personalityApi.delete(profile); edit(profiles[0]); refresh(); setNotice("Personality deleted.");
          })}>Delete profile</button>
          <button className="button" onClick={() => setConfirmDelete(false)}>Keep profile</button>
        </div>}
      </section>
      <div className="studio-side">
        <section className="studio-card">
          <h2>Apply to</h2>
          <label>Scope<select disabled={pending} value={scopeKind} onChange={(event) => {
            const next = event.target.value as Scope["kind"]; setScopeKind(next); setSelection(null);
            setScopeId(next === "conversation" ? session ?? conversations[0]?.id ?? null
              : next === "project" ? project ?? workspaces[0]?.id ?? null : null);
          }}><option value="global">Global default</option><option value="project">Project</option><option value="conversation">Conversation</option></select></label>
          {scopeKind !== "global" && <label>{scopeKind === "project" ? "Project" : "Conversation"}<select disabled={pending} value={scopeId ?? ""} onChange={(event) => {
            setSelection(null); setScopeId(event.target.value ? Number(event.target.value) : null);
          }}><option value="">Choose…</option>{(scopeKind === "project" ? workspaces : conversations).map((item) =>
            <option key={item.id} value={item.id}>{"name" in item ? item.name : item.title}</option>)}</select></label>}
          {selection && <p className="subtle">Active · {selection.profile.definition.name} · {scopeName(selection.scope)}</p>}
          <div className="studio-actions">
            <button className="button primary" disabled={!scope || dirty || pending} onClick={() => assign(profile.id)}>Apply {profile.definition.name}</button>
            <button className="button" disabled={!scope || pending} onClick={() => assign(null)}>{scopeKind === "global" ? "Restore Engineer" : "Inherit preference"}</button>
          </div>
        </section>
        <section className="studio-card studio-static">
          <h2>Static example</h2>
          {profile.example ? <><p className="subtle">Illustrative preset response</p><blockquote>{profile.example}</blockquote></>
            : <p className="subtle">Generate a live preview to try this custom personality.</p>}
        </section>
        <LivePreview key={`${profile.id}:${profile.revision}`} definition={draft} config={config} />
      </div>
    </div>}
  </section>;
}

let previewSequence = 0;

function LivePreview({ definition, config }: { definition: Definition; config: ModelConfig }) {
  const [prompt, setPrompt] = useState(examplePrompt);
  const [active, setActive] = useState(false);
  const [text, setText] = useState("");
  const [status, setStatus] = useState("");
  const [error, setError] = useState("");
  const [usage, setUsage] = useState<Extract<PreviewEvent, { type: "started" }> | null>(null);
  const [receipt, setReceipt] = useState<PreviewReceipt | null>(null);
  const running = useRef<number | null>(null);
  const stopRequested = useRef(false);
  useEffect(() => () => {
    if (running.current !== null) void personalityApi.cancel(running.current).catch(() => {});
    running.current = null;
  }, []);
  async function generate() {
    if (running.current !== null) return;
    const id = ++previewSequence;
    running.current = id; stopRequested.current = false; setActive(true); setText(""); setError(""); setReceipt(null); setUsage(null); setStatus("Waiting for the local model…");
    try {
      const result = await personalityApi.preview(id, definition, prompt, config, (event) => {
        if (event.type === "queued" && (running.current !== id || stopRequested.current)) {
          void personalityApi.cancel(id).catch(() => {});
          return;
        }
        if (running.current !== id) return;
        if (event.type === "started") { setUsage(event); setStatus("Generating preview…"); }
        if (event.type === "text") setText((previous) => previous + event.text);
      });
      if (running.current !== id) return;
      setReceipt(result); setStatus(result.status === "cancelled" ? "Preview stopped" : "Preview complete");
    } catch (reason) {
      if (running.current === id) { setError(String(reason)); setStatus(""); }
    } finally {
      if (running.current === id) { running.current = null; setActive(false); }
    }
  }
  return <section className="studio-card studio-live">
    <h2>Live preview</h2>
    <p className="subtle">{config.model || "Choose a model in Models to start."} · Preview stays out of chat history and memory.</p>
    <label>Example prompt<textarea rows={3} value={prompt} disabled={active} maxLength={1200} onChange={(event) => setPrompt(event.target.value)} /></label>
    <div className="studio-actions">
      <button className="button primary" disabled={!config.model || active || !prompt.trim()} onClick={() => void generate()}><Sparkles size={14} /> Generate preview</button>
      {active && <button className="button" onClick={() => {
        stopRequested.current = true;
        if (running.current !== null) void personalityApi.cancel(running.current).catch((reason) => setError(String(reason)));
      }}><Square size={14} /> Stop</button>}
    </div>
    {status && <p className="subtle" role="status">{status}</p>}
    {error && <p className="studio-alert" role="alert">{error}</p>}
    {text && <pre className="studio-output">{text}</pre>}
    {usage && <p className="subtle">{usage.personality_tokens} estimated personality tokens · {usage.estimated_input}/{usage.context} input budget estimate
      {receipt && ` · ${(receipt.duration_ms / 1000).toFixed(2)} s`}
      {receipt?.input_tokens != null && ` · ${receipt.input_tokens} input / ${receipt.output_tokens ?? "unknown"} output reported`}</p>}
  </section>;
}
