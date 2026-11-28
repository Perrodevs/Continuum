import { useState, type FormEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import Lexicon, { LEXICON_MODES, type LexiconMode } from "./Lexicon";

export type Appearance = { mode: LexiconMode; enabled: boolean; motion: boolean; speed: number };

export const defaultAppearance: Appearance = { mode: "infinity", enabled: true, motion: true, speed: 1 };

export const appearanceApi = {
  load: () => invoke<Appearance>("appearance_settings"),
  save: (settings: Appearance) => invoke<void>("save_appearance_settings", { settings }),
};

export default function AppearanceSettings({ settings, apply, report }: {
  settings: Appearance; apply: (settings: Appearance) => void; report: (error: unknown) => void;
}) {
  const [draft, change] = useState(settings);
  const [saving, setSaving] = useState(false);
  const [notice, setNotice] = useState("");
  const dirty = draft.mode !== settings.mode || draft.motion !== settings.motion ||
    draft.speed !== settings.speed || draft.enabled !== settings.enabled;
  async function save(event: FormEvent) {
    event.preventDefault();
    if (!dirty || saving) return;
    setSaving(true);
    setNotice("");
    try {
      await appearanceApi.save(draft);
      apply(draft);
      setNotice("Appearance saved.");
    } catch (error) { report(error); }
    finally { setSaving(false); }
  }
  return <form className="card stack lexicon-settings" onSubmit={(event) => void save(event)} aria-labelledby="appearance-title">
    <h2 id="appearance-title">Lexicon and Presence</h2>
    <div className="lexicon-settings-body">
      <div className="stack">
        <label className="check-label"><input type="checkbox" checked={draft.enabled}
          onChange={(event) => change({ ...draft, enabled: event.target.checked })} /> Show Presence in the title bar</label>
        <div className="field-grid">
          <label>Lexicon shape<select value={draft.mode}
            onChange={(event) => change({ ...draft, mode: event.target.value as LexiconMode })}>
            {LEXICON_MODES.map((mode) => <option key={mode} value={mode}>{mode.charAt(0).toUpperCase() + mode.slice(1)}</option>)}
          </select></label>
          <label>Animation speed<select value={draft.speed} disabled={!draft.motion}
            onChange={(event) => change({ ...draft, speed: Number(event.target.value) })}>
            <option value={0.5}>Slow</option><option value={1}>Standard</option><option value={1.5}>Fast</option>
          </select></label>
        </div>
        <label className="check-label"><input type="checkbox" checked={draft.motion}
          onChange={(event) => change({ ...draft, motion: event.target.checked })} /> Animate when reduced motion is off</label>
      </div>
      <div className="lexicon-settings-preview" aria-hidden="true">
        <Lexicon mode={draft.mode} motion={draft.motion && draft.enabled} speed={draft.speed} />
      </div>
    </div>
    <div className="inline-actions">
      <button className="button" disabled={!dirty || saving}>Save appearance</button>
      {notice && <span className="subtle" role="status">{notice}</span>}
    </div>
  </form>;
}
